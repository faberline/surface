//! Compile a frame after layout, scrolling, editing, and motion settle.

use crate::accessibility;
use crate::frame_paint;
#[cfg(feature = "devtools")]
use crate::paint_export;
#[cfg(feature = "devtools")]
use crate::trace;
use crate::{AppError, Application, DisplayContrast, Runtime};
use surface::{DisplayList, ExtendedDisplayList, TextMeasurer};

impl<A: Application> Runtime<A> {
    pub fn render(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<DisplayList, AppError> {
        self.render_with(width, height, measurer)
    }

    /// Render one frame with extended geometry and shadows. The extended
    /// renderer uses the host's selection palette in forced colors.
    pub fn render_extended(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<ExtendedDisplayList, AppError> {
        self.render_with(width, height, measurer)
    }

    fn render_with<P: frame_paint::FramePaint>(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<P, AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.record_frame(width, height);
        }
        let result = self.render_frame(width, height, measurer);
        self.pointer_geometry_current = result.is_ok();
        if let Err(ref _err) = result {
            #[cfg(feature = "devtools")]
            log::error!(target: "surface_app", "render failed: {_err}");
            // Roll back a live gesture without replacing the render error.
            let _ = self.cancel_pointer();
            self.discard_wheel_burst();
            self.animation_request_next = false;
            self.computed = None;
            self.ime_area = None;
            self.pending_accessibility_scroll = None;
            // A reveal request belongs to this frame. A later one must not run it.
            drop(self.take_reveal_requests());
        }
        self.keyboard_scroll_rendered(result.is_ok());
        self.accessibility_rendered(result.is_ok());
        #[cfg(feature = "devtools")]
        self.trace_error(&result);
        result
    }
    fn render_frame<P: frame_paint::FramePaint>(
        &mut self,
        width: f32,
        height: f32,
        measurer: &mut impl TextMeasurer,
    ) -> Result<P, AppError> {
        self.set_viewport(width, height)?;
        if width.is_finite() && height.is_finite() && width > 0. && height > 0. {
            self.replay_wheel_burst(width, height, measurer)?;
            self.replay_magnify_burst(width, height, measurer)?;
            self.animate_application()?;
            self.advance_touch_motion()?;
        }
        // A frame ends the wait for a commit after an empty preedit.
        let scroll_focus = self.keyboard_scroll_focus();
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        self.end_keyboard_scroll_focus(scroll_focus);
        let text_scale = self.app.text_scale();
        let text_scale = if text_scale.is_finite() && text_scale > 0. {
            text_scale
        } else {
            1.
        };

        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        let (mut display_dom, mut decorations, mut computed) =
            self.layout_editing(width, height, text_scale, measurer)?;
        if self.resolve_pending_roving_focus(&computed)
            && self
                .focused
                .as_ref()
                .is_some_and(|key| self.editors.contains_key(key))
        {
            (display_dom, decorations, computed) =
                self.layout_editing(width, height, text_scale, measurer)?;
        }
        let viewport_changed = self.layout_viewport != Some((width, height));
        if viewport_changed
            && self.layout_viewport.is_some()
            && self
                .bindings
                .values()
                .any(|binding| binding.observe_scroll_geometry)
        {
            // The frame callback ran before the new layout. Let it observe
            // the resized geometry even if the scroll offset did not change.
            self.animation_request_next = true;
        }
        if self.focused != self.layout_focus
            || viewport_changed
            || self.layout_text_scale != text_scale
        {
            if let Some(focused) = self.focused_node() {
                for ancestor in self.scroll_ancestors(focused) {
                    if self.reveal_in(focused, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
            self.layout_focus.clone_from(&self.focused);
            self.layout_viewport = Some((width, height));
            self.layout_text_scale = text_scale;
        }
        if let Some(key) = self.pending_multiline_caret_reveal.take() {
            if let Some(focused) = self
                .focused_node()
                .filter(|id| self.focused() == Some(key.as_str()) && self.in_scope(*id))
            {
                for ancestor in self.scroll_ancestors(focused) {
                    if !self.in_scope(ancestor) {
                        break;
                    }
                    let Some(caret) = self.multiline_caret(&key) else {
                        break;
                    };
                    if self.reveal_rect_in(ancestor, &computed, caret)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
        }
        for reveal in self.take_reveal_requests() {
            let Some(id) = self
                .dom
                .by_id(&reveal.target)
                .filter(|id| self.in_scope(*id))
            else {
                continue;
            };
            for ancestor in self.scroll_ancestors(id) {
                if !self.in_scope(ancestor) {
                    break;
                }
                if reveal.every_ancestor {
                    if self.reveal_in(id, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                } else if self.reveal_moves(id, ancestor, &computed)? {
                    if self.reveal_in(id, ancestor, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                    break;
                }
            }
        }
        if let Some(pending) = self.pending_accessibility_scroll.take() {
            match pending {
                accessibility::PendingScroll::IntoView(target) => {
                    if let Some(target) = self.check_accessibility_reveal(&target, &computed) {
                        for ancestor in self.scroll_ancestors(target) {
                            if !self.in_scope(ancestor) {
                                break;
                            }
                            if self.reveal_in(target, ancestor, &computed)? {
                                (display_dom, decorations, computed) =
                                    self.layout_editing(width, height, text_scale, measurer)?;
                            }
                        }
                    }
                }
                accessibility::PendingScroll::Page(target) => {
                    if self.apply_accessibility_scroll_page(&target, &computed)? {
                        (display_dom, decorations, computed) =
                            self.layout_editing(width, height, text_scale, measurer)?;
                    }
                }
            }
        }
        if self.apply_scroll_control(&computed)? {
            (display_dom, decorations, computed) =
                self.layout_editing(width, height, text_scale, measurer)?;
        }
        self.report_cell_grid_fits(&computed, measurer);
        self.report_layout_geometry(&computed);
        let editor_paint = self.resolve_text_input_paint(&mut computed, measurer);
        let mut paint_groups = Vec::new();
        let viewport = computed.viewport;
        self.dom.apply_modal_layers_with_panel_ranges(
            &mut computed.paint_order,
            &self.modal_layers,
            |panel, range| {
                if !P::PAINT_GROUPS {
                    return;
                }
                let binding = &self.bindings[&panel];
                if binding.visual_overlay || binding.modal_layer.is_none() {
                    return;
                }
                let opacity = binding.modal_panel_opacity.as_ref().map(|paint| paint());
                let transform = binding
                    .modal_panel_transform
                    .as_ref()
                    .and_then(|paint| paint());
                if let Some(effect) = frame_paint::group_effect(viewport, opacity, transform) {
                    paint_groups.push((range, effect));
                }
            },
        );
        if P::PAINT_GROUPS {
            frame_paint::extend_subtree_groups(
                &self.dom,
                &computed,
                &self.paint_bindings.subtree_transforms,
                &mut paint_groups,
            );
        }
        #[cfg(feature = "devtools")]
        self.trace_span(
            start,
            trace::Data::Layout {
                nodes: computed.nodes.len() as u32,
            },
        );
        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        let focused = self.focused.as_ref().and_then(|id| self.dom.by_id(id));
        display_dom.set_keyboard_focus_visible(self.keyboard_focus_visible);
        display_dom.set_mouse_hover_visible(self.pointer_position.is_some());
        if matches!(self.display_contrast, DisplayContrast::Forced(_)) {
            display_dom.clear_edge_fades();
        }
        let interaction = surface::InteractionState {
            hovered: self.hovered.as_ref().and_then(|id| self.dom.by_id(id)),
            pressed: self.pressed.as_ref().and_then(|id| self.dom.by_id(id)),
        };
        self.present_motion(&mut display_dom, &computed, focused, interaction)?;
        self.present_press_ripple(&mut display_dom, &computed)?;
        for (id, paint) in &self.paint_bindings.retained_contours {
            display_dom.set_presented_fill_contour(*id, paint())?;
        }
        for (id, paint) in editor_paint {
            paint.apply(&mut display_dom, id)?;
        }
        if P::PAINT_GROUPS {
            self.extend_overscroll_group(&computed, &mut paint_groups);
        }
        let scrollbars = self.scrollbar_paint(&display_dom, &computed);
        let list = P::compile(
            &display_dom,
            &computed,
            focused,
            &decorations,
            interaction,
            frame_paint::selection_colors(self.display_contrast),
            &paint_groups,
            &scrollbars,
        );
        #[cfg(feature = "devtools")]
        self.trace_paint(start, list.len());
        #[cfg(feature = "devtools")]
        {
            // Moved, not copied: keeping the frame allocates nothing.
            self.paint_frame = Some(paint_export::PaintFrame {
                dom: display_dom,
                decorations,
                focused,
                interaction,
            });
        }
        self.refresh_point_drag_layout(&computed);
        self.computed = Some(computed);
        Ok(list)
    }
}

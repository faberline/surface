use crate::{AppError, Application, Event, Modifiers, Runtime};
use std::rc::Rc;
use surface::{Node, NodeId, Rect, Role};

/// A mouse button in a raw pointer event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Other(u16),
}

/// The stage of a raw pointer event.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
}

/// A raw pointer event delivered to [`crate::View::on_pointer_input`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerInput {
    pub phase: PointerPhase,
    pub button: Option<PointerButton>,
    /// Logical window coordinates.
    pub position: (f32, f32),
    /// The target node's unclipped logical bounds at capture or hit time.
    pub bounds: Rect,
    pub modifiers: Modifiers,
    /// Multi-click count on [`PointerPhase::Down`] (1, 2, 3, ...), 0 otherwise.
    pub click_count: u8,
}

pub(crate) type PointerInputHandler<M> = Rc<dyn Fn(PointerInput) -> Option<M>>;

pub(crate) struct RawPointerCapture<M> {
    id: Option<String>,
    role: Role,
    scope: Option<String>,
    bounds: Rect,
    button: Option<PointerButton>,
    handler: PointerInputHandler<M>,
}

impl<A: Application> Runtime<A> {
    /// Dispatch a raw pointer event in window coordinates.
    ///
    /// First offers the event to an active raw pointer capture or the topmost
    /// [`crate::View::on_pointer_input`] handler under the pointer. If handled
    /// (the handler returned `Some(message)`, or a captured sequence absorbed a
    /// move/release/cancel), returns `Ok(true)` without running `PointDrag`,
    /// `on_press`, or `on_context_menu`.
    ///
    /// If declined, falls back to the ordinary pointer route for primary
    /// down/move/up, secondary down, and cancel.
    pub fn dispatch_pointer_input(&mut self, input: PointerInput) -> Result<bool, AppError> {
        if self.try_pointer_input(input)? {
            return Ok(true);
        }
        let (x, y) = input.position;
        match (input.phase, input.button) {
            (PointerPhase::Down, Some(PointerButton::Primary)) => {
                self.dispatch(Event::PointerDown { x, y })
            }
            (PointerPhase::Down, Some(PointerButton::Secondary)) => {
                self.dispatch(Event::SecondaryDown { x, y })
            }
            (PointerPhase::Up, Some(PointerButton::Primary)) => {
                self.dispatch(Event::PointerUp { x, y })
            }
            (PointerPhase::Move, _) => self.dispatch(Event::PointerMove { x, y }),
            (PointerPhase::Cancel, _) => self.cancel_pointer(),
            _ => Ok(false),
        }
    }

    /// Try to handle a raw pointer event through [`crate::View::on_pointer_input`]
    /// or an active raw pointer capture without falling back to the ordinary
    /// pointer route.
    ///
    /// Returns `Ok(true)` if the event was consumed by a raw pointer handler or
    /// active capture, or `Ok(false)` when the caller should fall back to
    /// ordinary pointer dispatch.
    pub fn try_pointer_input(&mut self, input: PointerInput) -> Result<bool, AppError> {
        let scroll_focus = self.keyboard_scroll_focus();
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        let result = self.try_pointer_input_inner(input);
        self.settle_focus_request(false);
        self.apply_text_selection_requests();
        self.end_keyboard_scroll_focus(scroll_focus);
        self.retain_slider_space_focus();
        if matches!(result, Ok(true)) && input.phase == PointerPhase::Down {
            self.keyboard_focus_visible = false;
        }
        result
    }

    fn try_pointer_input_inner(&mut self, input: PointerInput) -> Result<bool, AppError> {
        let (x, y) = input.position;
        if input.phase != PointerPhase::Cancel && (!x.is_finite() || !y.is_finite()) {
            return Ok(false);
        }
        match input.phase {
            PointerPhase::Down => self.try_pointer_down(input),
            PointerPhase::Move => self.try_pointer_move(input),
            PointerPhase::Up => self.try_pointer_up(input),
            PointerPhase::Cancel => {
                self.cancel_raw_pointer_capture(input.position, input.modifiers)
            }
        }
    }

    fn try_pointer_down(&mut self, input: PointerInput) -> Result<bool, AppError> {
        let (x, y) = input.position;
        if input.button == Some(PointerButton::Primary) {
            self.click_count = input.click_count;
        }
        let hit = self.raw_hit(x, y);
        if self.protects_pointer_composition(hit) {
            return Ok(false);
        }
        let candidates = self.pointer_input_candidates(hit, x, y);
        if candidates.is_empty() {
            return Ok(false);
        }
        for (target, bounds) in candidates {
            let Some(handler) = self
                .bindings
                .get(&target)
                .and_then(|binding| binding.pointer_input.clone())
            else {
                continue;
            };
            let event = PointerInput { bounds, ..input };
            let Some(message) = handler(event) else {
                continue;
            };
            // Accepted! Extract target info before cancelling any prior capture.
            let id = self.stable(target);
            let role = self.dom.get(target)?.role();
            let scope = self.drag_scope().map(str::to_owned);
            let defer_focus = self
                .bindings
                .get(&target)
                .is_some_and(|binding| binding.focus_on_pointer_release);
            let is_focusable = self.dom.get(target).is_ok_and(Node::is_focusable);

            if let Some(previous) = self.raw_pointer_capture.take() {
                self.finish_raw_capture_cancel(previous, input.position, input.modifiers)?;
            }
            self.end_scrollbar_drag();
            if self.has_captured_drag() || self.has_slider_pair_capture() {
                self.cancel_pointer()?;
            }
            self.cancel_composition();
            self.pointer_position = Some((x, y));
            self.pending_roving_focus = None;
            self.slider_space_owner = None;
            self.pressed = None;
            self.modal_outside = false;
            self.text_drag = None;

            if input.button == Some(PointerButton::Primary) && !defer_focus && is_focusable {
                if id.is_some() && id != self.focused {
                    self.focus_before_pointer_press = self.focused.clone();
                }
                self.set_focus(id.clone());
                self.window_focus = None;
            }
            self.raw_pointer_capture = Some(RawPointerCapture {
                id,
                role,
                scope,
                bounds,
                button: input.button,
                handler,
            });
            self.message(Some(message))?;
            return Ok(true);
        }
        Ok(false)
    }

    fn try_pointer_move(&mut self, input: PointerInput) -> Result<bool, AppError> {
        let (x, y) = input.position;
        if let Some(capture) = self.raw_pointer_capture.take() {
            self.pointer_position = Some((x, y));
            let Some((handler, bounds)) = self.resolve_raw_capture(&capture) else {
                return self.finish_raw_capture_cancel(capture, input.position, input.modifiers);
            };
            let event = PointerInput {
                phase: PointerPhase::Move,
                button: capture.button.or(input.button),
                position: input.position,
                bounds,
                modifiers: input.modifiers,
                click_count: 0,
            };
            self.raw_pointer_capture = Some(RawPointerCapture {
                bounds,
                handler: handler.clone(),
                ..capture
            });
            let message = handler(event);
            self.message(message)?;
            return Ok(true);
        }
        // Do not intercept moves while a standard drag, slider, scrollbar, or text selection owns the pointer.
        if self.has_captured_drag()
            || self.scrollbars.is_dragging()
            || self.range_drag.is_some()
            || self.text_drag.is_some()
        {
            return Ok(false);
        }
        let hit = self.raw_hit(x, y);
        let candidates = self.pointer_input_candidates(hit, x, y);
        for (target, bounds) in candidates {
            let Some(handler) = self
                .bindings
                .get(&target)
                .and_then(|binding| binding.pointer_input.clone())
            else {
                continue;
            };
            let event = PointerInput {
                phase: PointerPhase::Move,
                button: input.button,
                position: input.position,
                bounds,
                modifiers: input.modifiers,
                click_count: 0,
            };
            if let Some(message) = handler(event) {
                self.pointer_position = Some((x, y));
                self.hovered = self.hit(x, y).and_then(|id| self.stable(id));
                self.message(Some(message))?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn try_pointer_up(&mut self, input: PointerInput) -> Result<bool, AppError> {
        let (x, y) = input.position;
        if let Some(capture) = self.raw_pointer_capture.as_ref() {
            let matches_button = capture.button.is_none()
                || input.button.is_none()
                || capture.button == input.button;
            if matches_button {
                let capture = self.raw_pointer_capture.take().expect("capture exists");
                self.pointer_position = Some((x, y));
                let Some((handler, bounds)) = self.resolve_raw_capture(&capture) else {
                    return self.finish_raw_capture_cancel(
                        capture,
                        input.position,
                        input.modifiers,
                    );
                };
                let event = PointerInput {
                    phase: PointerPhase::Up,
                    button: input.button.or(capture.button),
                    position: input.position,
                    bounds,
                    modifiers: input.modifiers,
                    click_count: 0,
                };
                let message = handler(event);
                self.message(message)?;
                return Ok(true);
            }
        }
        // Let active standard interactions finish their release cleanly.
        if self.pressed.is_some()
            || self.has_captured_drag()
            || self.scrollbars.is_dragging()
            || self.range_drag.is_some()
            || self.text_drag.is_some()
            || self.modal_outside
        {
            return Ok(false);
        }
        let hit = self.raw_hit(x, y);
        let candidates = self.pointer_input_candidates(hit, x, y);
        for (target, bounds) in candidates {
            let Some(handler) = self
                .bindings
                .get(&target)
                .and_then(|binding| binding.pointer_input.clone())
            else {
                continue;
            };
            let event = PointerInput {
                phase: PointerPhase::Up,
                button: input.button,
                position: input.position,
                bounds,
                modifiers: input.modifiers,
                click_count: 0,
            };
            if let Some(message) = handler(event) {
                self.pointer_position = Some((x, y));
                self.message(Some(message))?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn pointer_input_candidates(&self, hit: Option<NodeId>, x: f32, y: f32) -> Vec<(NodeId, Rect)> {
        if !self.pointer_geometry_current || !x.is_finite() || !y.is_finite() {
            return Vec::new();
        }
        let Some(layout) = self.computed.as_ref() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let check = |id: NodeId| -> Option<Rect> {
            self.bindings
                .get(&id)
                .is_some_and(|binding| binding.pointer_input.is_some())
                .then_some(())?;
            (self.in_scope(id) && self.dom.get(id).is_ok_and(|node| !node.is_disabled()))
                .then_some(())?;
            let geometry = layout.nodes.get(id.index())?;
            let visible = geometry
                .bounds
                .intersect(geometry.clip)
                .intersect(layout.viewport);
            (visible.width > 0. && visible.height > 0. && visible.contains(x, y))
                .then_some(geometry.bounds)
        };
        for id in layout.paint_order.iter().rev().copied() {
            if let Some(bounds) = check(id) {
                out.push((id, bounds));
            }
            if Some(id) == hit {
                let mut parent = self.dom.get(id).ok().and_then(Node::parent);
                while let Some(ancestor) = parent {
                    if let Some(bounds) = check(ancestor) {
                        out.push((ancestor, bounds));
                    }
                    parent = self.dom.get(ancestor).ok().and_then(Node::parent);
                }
                break;
            }
        }
        out
    }

    fn resolve_raw_capture(
        &self,
        capture: &RawPointerCapture<A::Message>,
    ) -> Option<(PointerInputHandler<A::Message>, Rect)> {
        if self.drag_scope() != capture.scope.as_deref() {
            return None;
        }
        let Some(key) = capture.id.as_deref() else {
            return Some((capture.handler.clone(), capture.bounds));
        };
        let id = self.dom.by_id(key)?;
        let node = self.dom.get(id).ok()?;
        if node.role() != capture.role || node.is_disabled() || !self.in_scope(id) {
            return None;
        }
        let handler = self.bindings.get(&id)?.pointer_input.clone()?;
        let bounds = self
            .computed
            .as_ref()
            .and_then(|layout| layout.nodes.get(id.index()))
            .map(|geometry| geometry.bounds)
            .unwrap_or(capture.bounds);
        Some((handler, bounds))
    }

    fn finish_raw_capture_cancel(
        &mut self,
        capture: RawPointerCapture<A::Message>,
        position: (f32, f32),
        modifiers: Modifiers,
    ) -> Result<bool, AppError> {
        let event = PointerInput {
            phase: PointerPhase::Cancel,
            button: capture.button,
            position,
            bounds: capture.bounds,
            modifiers,
            click_count: 0,
        };
        let message = (capture.handler)(event);
        self.message(message)?;
        Ok(true)
    }

    pub(crate) fn cancel_raw_pointer_capture(
        &mut self,
        position: (f32, f32),
        modifiers: Modifiers,
    ) -> Result<bool, AppError> {
        let Some(capture) = self.raw_pointer_capture.take() else {
            return Ok(false);
        };
        let (handler, bounds) = self
            .resolve_raw_capture(&capture)
            .unwrap_or((capture.handler.clone(), capture.bounds));
        let event = PointerInput {
            phase: PointerPhase::Cancel,
            button: capture.button,
            position,
            bounds,
            modifiers,
            click_count: 0,
        };
        let message = handler(event);
        self.message(message)?;
        Ok(true)
    }

    pub(crate) fn discard_raw_pointer_capture(&mut self) {
        self.raw_pointer_capture = None;
    }

    pub(crate) fn reconcile_raw_pointer_capture(&mut self) -> Result<(), AppError> {
        if self
            .raw_pointer_capture
            .as_ref()
            .is_some_and(|capture| self.resolve_raw_capture(capture).is_none())
        {
            let pos = self.pointer_position.unwrap_or((0., 0.));
            self.cancel_raw_pointer_capture(pos, Modifiers::default())?;
        }
        Ok(())
    }
}

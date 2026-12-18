//! Installed application state, message processing and tree replacement.
mod dispatch;
mod render;
use crate::accessibility;
use crate::app_requests;
use crate::captured_drag;
use crate::caret_blink;
use crate::controls;
#[cfg(feature = "devtools")]
use crate::devtools_input;
use crate::dispatch_context;
use crate::editing_runtime;
use crate::editor_paint;
use crate::frame_input;
use crate::frame_paint;
use crate::gesture_input;
use crate::motion;
use crate::nested_touch_route;
#[cfg(feature = "devtools")]
use crate::paint_export;
use crate::pointer_input;
use crate::press_ripple;
#[cfg(feature = "devtools")]
use crate::replay;
use crate::scroll_control;
use crate::scrollbar;
use crate::touch_fling;
#[cfg(feature = "devtools")]
use crate::trace;
use crate::view::binding::PreparedView;
use crate::window_focus;
use crate::{
    AccessibilityPress, AppError, Appearance, Application, Binding, CloseDecision, DisplayContrast,
    HostPreferences, Modifiers, Queue, TextEditor,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use surface::{ComputedDom, LayoutEngine, MicroDom, Node, NodeId, Role};

pub struct Runtime<A: Application> {
    pub(crate) queue: Queue<A::Message>,
    pub(crate) app: A,
    pub(crate) dom: MicroDom,
    pub(crate) bindings: BTreeMap<NodeId, Binding<A::Message>>,
    pub(crate) paint_bindings: editor_paint::PaintBindings,
    pub(crate) layout: LayoutEngine,
    pub(crate) computed: Option<ComputedDom>,
    pub(crate) focused: Option<String>,
    pub(crate) keyboard_focus_visible: bool,
    /// The focus of an inactive window. See `window_deactivated`.
    pub(crate) window_focus: Option<window_focus::WindowFocus>,
    pub(crate) previous_focus: Option<String>,
    pub(crate) focus_before_pointer_press: Option<String>,
    pub(crate) slider_space_owner: Option<String>,
    pub(crate) pending_roving_focus: Option<controls::PendingRovingFocus>,
    /// The focus request that waits for a text composition to end.
    pub(crate) deferred_focus: Option<app_requests::DeferredFocus>,
    /// How many focus requests of the app moved focus or found it in place.
    pub(crate) focus_requests_accepted: u64,
    pub(crate) pressed: Option<String>,
    pub(crate) keyboard_press: Option<press_ripple::KeyboardPress>,
    pub(crate) hovered: Option<String>,
    pub(crate) pointer_position: Option<(f32, f32)>,
    pub(crate) press_observation: frame_input::PressObservation,
    pub(crate) press_ripple: press_ripple::PressRipple,
    pub(crate) touch: Option<frame_input::ActiveTouch>,
    pub(crate) nested_abort: Option<nested_touch_route::Route>,
    pub(crate) touch_fling: Option<touch_fling::Fling>,
    pub(crate) overscroll: Option<touch_fling::Overscroll>,
    pub(crate) touch_cancelled: bool,
    pub(crate) scroll: BTreeMap<String, (f32, f32)>,
    pub(crate) scroll_state: scroll_control::State,
    pub(crate) scrollbars: scrollbar::State,
    pub(crate) has_scroll_input_handler: bool,
    pub(crate) magnify_burst: Option<gesture_input::MagnifyBurst>,
    pub(crate) editors: BTreeMap<String, TextEditor>,
    /// Stable IDs of the enabled text inputs in parked subtrees.
    pub(crate) parked_editors: BTreeSet<String>,
    pub(crate) text_geometry: BTreeMap<String, editing_runtime::EditingGeometry>,
    pub(crate) editor_motion: editor_paint::EditorMotions,
    pub(crate) pending_multiline_caret_reveal: Option<String>,
    pub(crate) ime_area: Option<surface::Rect>,
    pub(crate) text_drag: Option<String>,
    /// The click count and the first word or line of a multi-click drag.
    pub(crate) text_drag_unit: Option<(u8, std::ops::Range<usize>)>,
    /// The click count of the next primary press.
    pub(crate) click_count: u8,
    pub(crate) caret_blink: caret_blink::CaretBlink,
    pub(crate) scopes: Vec<controls::FocusScope>,
    /// Monotonic token updated whenever `scopes` changes (or on `Runtime::new`).
    pub(crate) scope_epoch: u64,
    pub(crate) range_drag: Option<controls::RangeDrag>,
    pub(crate) captured_drag: Option<captured_drag::Tracking<A::Message>>,
    pub(crate) raw_pointer_capture: Option<pointer_input::RawPointerCapture<A::Message>>,
    pub(crate) pointer_geometry_current: bool,
    pub(crate) modal_layers: Vec<(Option<NodeId>, NodeId)>,
    pub(crate) accessibility: Option<accessibility::Revision>,
    /// Published identities of leased presses, by stable ID.
    pub(crate) retained_presses: BTreeMap<String, accessibility::RetainedPress<A::Message>>,
    pub(crate) pending_accessibility_scroll: Option<accessibility::PendingScroll>,
    app_viewport: Option<(f32, f32)>,
    pub(crate) viewport_rebuild_pending: bool,
    /// The last built view read [`crate::view_viewport`].
    view_reads_viewport: std::cell::Cell<bool>,
    appearance: Option<Appearance>,
    appearance_rebuild_pending: bool,
    host_preferences: HostPreferences,
    host_preferences_rebuild_pending: bool,
    display_contrast: DisplayContrast,
    pub(crate) animation_rebuild_pending: bool,
    pub(crate) animation_request_next: bool,
    pub(crate) cell_grid_fits: std::collections::HashMap<String, surface::CellGridFit>,
    layout_text_scale: f32,
    pub(crate) modal_outside: bool,
    pub(crate) layout_focus: Option<String>,
    layout_viewport: Option<(f32, f32)>,
    pub(crate) motion: motion::Motion,
    #[cfg(feature = "devtools")]
    pub(crate) trace: Option<trace::Recorder>,
    #[cfg(feature = "devtools")]
    pub(crate) trace_clock: Option<trace::TraceClockFactory>,
    #[cfg(feature = "devtools")]
    pub(crate) host_methods: &'static [&'static str],
    #[cfg(feature = "devtools")]
    pub(crate) paint_frame: Option<paint_export::PaintFrame>,
    #[cfg(feature = "devtools")]
    pub(crate) replay: Option<replay::ReplayRecorder>,
}
impl<A: Application> Runtime<A> {
    pub fn new(app: A) -> Result<Self, AppError> {
        let mut runtime = Self {
            queue: Queue::new(),
            app,
            dom: MicroDom::new(Node::new(Role::Window, "Surface")),
            bindings: BTreeMap::new(),
            paint_bindings: editor_paint::PaintBindings::default(),
            layout: LayoutEngine::default(),
            computed: None,
            focused: None,
            keyboard_focus_visible: true,
            window_focus: None,
            previous_focus: None,
            focus_before_pointer_press: None,
            slider_space_owner: None,
            pending_roving_focus: None,
            deferred_focus: None,
            focus_requests_accepted: 0,
            pressed: None,
            keyboard_press: None,
            hovered: None,
            pointer_position: None,
            press_observation: frame_input::PressObservation::default(),
            press_ripple: press_ripple::PressRipple::default(),
            touch: None,
            nested_abort: None,
            touch_fling: None,
            overscroll: None,
            touch_cancelled: false,
            scroll: BTreeMap::new(),
            scroll_state: scroll_control::State::default(),
            scrollbars: scrollbar::State::default(),
            has_scroll_input_handler: false,
            magnify_burst: None,
            editors: BTreeMap::new(),
            parked_editors: BTreeSet::new(),
            text_geometry: BTreeMap::new(),
            editor_motion: editor_paint::EditorMotions::default(),
            pending_multiline_caret_reveal: None,
            ime_area: None,
            text_drag: None,
            text_drag_unit: None,
            click_count: 0,
            caret_blink: Default::default(),
            scopes: Vec::new(),
            scope_epoch: dispatch_context::next_scope_epoch(),
            range_drag: None,
            captured_drag: None,
            raw_pointer_capture: None,
            pointer_geometry_current: false,
            modal_layers: Vec::new(),
            accessibility: None,
            retained_presses: BTreeMap::new(),
            pending_accessibility_scroll: None,
            app_viewport: None,
            viewport_rebuild_pending: false,
            view_reads_viewport: std::cell::Cell::new(false),
            appearance: None,
            appearance_rebuild_pending: false,
            host_preferences: HostPreferences::default(),
            host_preferences_rebuild_pending: false,
            display_contrast: DisplayContrast::Normal,
            animation_rebuild_pending: false,
            animation_request_next: false,
            cell_grid_fits: std::collections::HashMap::new(),
            layout_text_scale: 1.,
            modal_outside: false,
            layout_focus: None,
            layout_viewport: None,
            motion: motion::Motion::default(),
            #[cfg(feature = "devtools")]
            trace: None,
            #[cfg(feature = "devtools")]
            trace_clock: None,
            #[cfg(feature = "devtools")]
            host_methods: &[],
            #[cfg(feature = "devtools")]
            paint_frame: None,
            #[cfg(feature = "devtools")]
            replay: None,
        };
        runtime.app.attach_queue(runtime.queue.clone());
        runtime.rebuild()?;
        Ok(runtime)
    }
    pub fn app(&self) -> &A {
        &self.app
    }
    pub fn dom(&self) -> &MicroDom {
        &self.dom
    }
    pub fn computed(&self) -> Option<&ComputedDom> {
        self.computed.as_ref().filter(|_| {
            !self
                .accessibility
                .as_ref()
                .is_some_and(|revision| revision.focus_pending_redraw)
        })
    }
    pub fn focused(&self) -> Option<&str> {
        self.focused.as_deref()
    }

    /// The stable ID that held keyboard focus immediately before the most
    /// recent focus change, if any.
    pub fn previous_focus(&self) -> Option<&str> {
        self.previous_focus.as_deref()
    }

    /// The stable ID that held keyboard focus immediately before the active or
    /// most recent primary pointer press moved focus away from it, if any.
    pub fn focus_before_pointer_press(&self) -> Option<&str> {
        self.focus_before_pointer_press.as_deref()
    }

    pub(crate) fn set_focus(&mut self, next: Option<String>) {
        if self.focused != next {
            let previous = std::mem::replace(&mut self.focused, next);
            self.cancel_keyboard_ripple_on_focus_change();
            self.previous_focus = previous;
            self.app
                .focus_changed(self.previous_focus.as_deref(), self.focused.as_deref());
        }
    }

    /// Record a logical viewport change. This runs before frame layout.
    pub fn set_viewport(&mut self, width: f32, height: f32) -> Result<bool, AppError> {
        if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
            return Ok(false);
        }
        let mut changed = false;
        if self.app_viewport != Some((width, height)) {
            changed = self.pointer_geometry_changed()?;
            self.app.viewport_focus(self.focused.as_deref());
            self.viewport_rebuild_pending |= self.app.viewport_changed(width, height);
            self.viewport_rebuild_pending |= self.view_reads_viewport.get();
            self.app_viewport = Some((width, height));
        }
        if self.viewport_rebuild_pending {
            self.rebuild()?;
            self.viewport_rebuild_pending = false;
            changed = true;
        }
        Ok(changed)
    }

    /// The most recently reported appearance, or `None` until the host has
    /// reported one. A host that cannot determine the appearance leaves it
    /// `None`.
    pub fn appearance(&self) -> Option<Appearance> {
        self.appearance
    }

    /// Report the window's light or dark appearance and rebuild only if the
    /// app asks for it. Return true when the view was rebuilt and a new
    /// frame is needed. Repeating the reported value does no work. A host
    /// must not invent a value when the platform cannot report one.
    ///
    /// If the new view fails validation, the previous view stays and the
    /// rebuild is tried again on the next call, even with the same value.
    pub fn appearance_changed(&mut self, appearance: Appearance) -> Result<bool, AppError> {
        if self.appearance == Some(appearance) && !self.appearance_rebuild_pending {
            return Ok(false);
        }
        if self.appearance != Some(appearance) {
            self.appearance = Some(appearance);
            self.appearance_rebuild_pending |= self.app.appearance_changed(appearance);
        }
        if !self.appearance_rebuild_pending {
            return Ok(false);
        }
        self.rebuild()?;
        self.appearance_rebuild_pending = false;
        Ok(true)
    }

    /// Report the host's preferences. Return true when the view was rebuilt
    /// and a new frame is needed. Repeating the reported value does no work.
    ///
    /// If the new view fails validation, the previous view stays and the
    /// rebuild is tried again on the next call.
    pub fn host_preferences_changed(
        &mut self,
        preferences: HostPreferences,
    ) -> Result<bool, AppError> {
        if self.host_preferences != preferences {
            self.host_preferences = preferences;
            self.host_preferences_rebuild_pending |= self.app.host_preferences_changed(preferences);
        }
        if !self.host_preferences_rebuild_pending {
            return Ok(false);
        }
        self.rebuild()?;
        self.host_preferences_rebuild_pending = false;
        Ok(true)
    }

    /// The last report of the host. Empty until a host reports.
    pub fn host_preferences(&self) -> HostPreferences {
        self.host_preferences
    }

    /// The most recently accepted host preference, even for an app that
    /// chooses to keep its view. Starts at `Normal`.
    pub fn display_contrast(&self) -> DisplayContrast {
        self.display_contrast
    }

    /// Report a changed preference and rebuild only if the app asks for it.
    /// Return true when a new frame is needed, either for a rebuilt view or
    /// for a changed extended selection palette. Repeating an accepted
    /// preference does no work. If the new view fails
    /// validation, keep the previous view and preference so a host may retry.
    pub fn set_display_contrast(&mut self, contrast: DisplayContrast) -> Result<bool, AppError> {
        let previous = self.display_contrast;
        if contrast == previous {
            return Ok(false);
        }
        if !self.app.display_contrast_changed(contrast) {
            let redraw =
                frame_paint::selection_colors(previous) != frame_paint::selection_colors(contrast);
            self.display_contrast = contrast;
            return Ok(redraw);
        }
        let prepared = match self.prepare_view() {
            Ok(prepared) => prepared,
            Err(error) => {
                self.app.display_contrast_changed(previous);
                return Err(error);
            }
        };
        self.display_contrast = contrast;
        self.rebuild_prepared(Some(prepared))?;
        Ok(true)
    }

    /// Cancel a pointer sequence without invoking a destination or dismissal.
    pub fn cancel_pointer(&mut self) -> Result<bool, AppError> {
        self.magnify_burst = None;
        let nested = self.touch.as_mut().and_then(|touch| touch.nested.take());
        let nested_message = match nested {
            Some(route) => self.cancel_nested_route(route)?,
            None => None,
        };
        let rollback = self.cancel_touch_scroll();
        let touch_changed = self.cancel_touch_contact();
        let changed = self.cancel_press_ripple()
            || touch_changed
            || self.pressed.is_some()
            || self.keyboard_press.is_some()
            || self.hovered.is_some()
            || self.range_drag.is_some()
            || self.text_drag.is_some()
            || self.modal_outside;
        self.clear_modal_pointer();
        let drag = self.cancel_drag();
        let raw = self.cancel_raw_pointer_capture(
            self.pointer_position.unwrap_or((0., 0.)),
            Modifiers::default(),
        );
        rollback?;
        let drag = drag?;
        let raw = raw?;
        let nested_changed = self.message(nested_message)?;
        Ok(changed || drag || raw || nested_changed)
    }

    /// Cancel a pending or claimed contact on a paired slider.
    /// Return false when the host has no paired contact to cancel.
    pub fn cancel_slider_pair_capture(&mut self) -> Result<bool, AppError> {
        if self.has_slider_pair_capture() {
            self.cancel_pointer()
        } else {
            Ok(false)
        }
    }

    /// Let the host associate its physical pointer ID with this contact.
    #[doc(hidden)]
    pub fn has_slider_pair_capture(&self) -> bool {
        self.range_drag
            .as_ref()
            .is_some_and(controls::RangeDrag::is_pair)
    }

    /// Invalidate pointer geometry before the next resize or scale redraw.
    pub fn pointer_geometry_changed(&mut self) -> Result<bool, AppError> {
        self.pointer_geometry_current = false;
        self.discard_wheel_burst();
        self.magnify_burst = None;
        let ripple_changed = self.cancel_press_ripple();
        let pointer_changed = self.pointer_position.take().is_some();
        let cancelled = if self.touch.is_some()
            || self
                .range_drag
                .as_ref()
                .is_some_and(controls::RangeDrag::has_input_policy)
        {
            self.cancel_pointer()?
        } else {
            let drag = self.cancel_drag()?;
            let raw = self.cancel_raw_pointer_capture((0., 0.), Modifiers::default())?;
            drag || raw
        };
        Ok(cancelled || ripple_changed || (pointer_changed && self.app.observes_frame_input()))
    }

    /// Whether the current touch moves content or a control of the app. A web
    /// host then keeps the browser from scrolling the page with it.
    #[doc(hidden)]
    pub fn owns_touch(&self) -> bool {
        self.has_captured_drag() || self.range_drag.is_some()
    }

    pub(crate) fn has_captured_drag(&self) -> bool {
        self.captured_drag.is_some() || self.has_touch_scroll_capture()
    }

    fn cancel_drag_for_editing(&mut self) -> Result<bool, AppError> {
        if self.has_touch_scroll_capture() {
            self.cancel_pointer()
        } else {
            self.cancel_drag()
        }
    }

    pub(crate) fn drag_scope(&self) -> Option<&str> {
        self.active_scope_root()
            .and_then(|id| self.dom.get(id).ok()?.stable_id())
    }

    fn protects_composition(&self, id: NodeId) -> bool {
        self.bindings
            .get(&id)
            .is_some_and(|b| b.protect_composition_on_press)
            && self.has_pending_composition()
    }
    pub(crate) fn has_pending_composition(&self) -> bool {
        self.editors
            .values()
            .any(TextEditor::has_pending_composition)
    }
    /// Whether a press at these logical coordinates is guarded while an
    /// IME replacement is pending. Hosts can consult this before a native
    /// focus transfer would end composition. This does not dispatch the press.
    pub fn pointer_preserves_composition(&self, x: f32, y: f32) -> bool {
        let hit = self.raw_hit(x, y);
        let hit = self
            .horizontal_pair_at(hit, x, y)
            .map(|pair| pair.thumb)
            .or(hit);
        self.protects_pointer_composition(hit)
            || (self.has_pending_composition() && self.drag_candidate(hit, x, y).is_some())
    }
    pub(crate) fn protects_pointer_composition(&self, hit: Option<NodeId>) -> bool {
        if let Some(id) = hit {
            return self.protects_composition(id);
        }
        // IME events invalidate the old text layout and hit geometry. A
        // press arriving before redraw might be on a protected control.
        self.computed.is_none()
            && self.has_pending_composition()
            && self.bindings.iter().any(|(id, binding)| {
                (binding.protect_composition_on_press
                    && self.in_scope(*id)
                    && self.dom.get(*id).is_ok_and(|n| n.is_focusable()))
                    || (!binding.drag_bindings.is_empty() && self.in_drag_scope(*id))
            })
    }
    /// A handle for posting messages that run after the current update.
    pub fn queue(&self) -> Queue<A::Message> {
        self.queue.clone()
    }
    /// Apply a message outside input dispatch, then run queued messages and
    /// rebuild once. Used for timers, async results and tests.
    pub fn apply(&mut self, message: A::Message) -> Result<(), AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.mark_incomplete();
        }
        self.queue.post(message);
        self.flush()
    }
    /// Run the app's `wake` hook, then queued messages, then rebuild once.
    /// The platform host calls this once per coalesced wake.
    pub fn wake(&mut self) -> Result<(), AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.mark_incomplete();
        }
        self.app.wake();
        self.flush()
    }
    /// The host calls this when the user asks to close the window. Runs the
    /// app's `close_requested` hook once, then queued messages, then
    /// rebuilds. Returns `true` when the window should close now.
    pub fn request_close(&mut self) -> Result<bool, AppError> {
        let decision = self.app.close_requested();
        // Run what the hook posted and rebuild, also after a veto.
        self.flush()?;
        let closed_by_app = self.take_close();
        Ok(decision == CloseDecision::Allow || closed_by_app)
    }
    /// True once, after the app called `Queue::close`. The host checks it
    /// after each input, wake or flush.
    pub fn take_close(&mut self) -> bool {
        self.queue.take_close()
    }
    #[cfg(feature = "devtools")]
    pub fn queue_len(&self) -> usize {
        self.queue.len()
    }
    /// Run queued messages in order, including ones posted by `update`
    /// while this runs, then rebuild once.
    pub fn flush(&mut self) -> Result<(), AppError> {
        let result = self.run_queue();
        #[cfg(feature = "devtools")]
        self.trace_error(&result);
        result
    }
    fn run_queue(&mut self) -> Result<(), AppError> {
        loop {
            let next = self.queue.pop();
            let Some(message) = next else { break };
            #[cfg(feature = "devtools")]
            devtools_input::record_message();
            #[cfg(feature = "devtools")]
            let start = self.trace_message(&message);
            self.app.update(message);
            #[cfg(feature = "devtools")]
            self.trace_update(start);
        }
        self.rebuild()
    }
    pub(crate) fn rebuild(&mut self) -> Result<(), AppError> {
        self.rebuild_prepared(None)
    }

    fn rebuild_prepared(
        &mut self,
        prepared: Option<PreparedView<A::Message>>,
    ) -> Result<(), AppError> {
        self.discard_wheel_burst();
        self.magnify_burst = None;
        if !self.app.observes_frame_input() {
            self.press_observation.clear_application();
        }
        let keyboard_scroll = self.take_keyboard_scroll_rebuild();
        #[cfg(feature = "devtools")]
        let start = self.trace_now();
        self.accessibility = None;
        let result = prepared
            .map_or_else(|| self.prepare_view(), Ok)
            .map(|view| self.install_view(view));
        if result.is_ok() {
            self.retain_accessibility_presses(false);
            self.accessibility = Some(accessibility::Revision::default());
            self.animation_rebuild_pending = false;
            self.reconcile_press_ripple();
            self.restore_keyboard_scroll_after_rebuild(keyboard_scroll);
        } else {
            self.discard_keyboard_scroll_steps();
            self.discard_app_requests();
            self.retained_presses.clear();
            self.cancel_press_ripple();
            self.discard_drag();
            self.discard_raw_pointer_capture();
            if let Some(route) = self.touch.as_mut().and_then(|touch| touch.nested.take()) {
                self.nested_abort = Some(route);
            }
            let _ = self.cancel_touch_scroll();
            if self.cancel_touch_contact()
                || self.active_scope_root().is_some()
                || self.has_slider_pair_capture()
            {
                self.clear_modal_pointer();
            }
        }
        #[cfg(feature = "devtools")]
        self.trace_span(
            start,
            trace::Data::Rebuild {
                nodes: self.dom.len() as u32,
            },
        );
        result?;
        if let Some(route) = self.nested_abort.take() {
            let message = self.cancel_nested_route(route)?;
            self.message(message)?;
        }
        self.reconcile_nested_touch()?;
        self.reconcile_touch_scroll()?;
        self.reconcile_raw_pointer_capture()?;
        self.reconcile_drag_binding()
    }
    fn prepare_view(&self) -> Result<PreparedView<A::Message>, AppError> {
        let (view, reads_viewport) =
            dispatch_context::build_with_viewport(self.app_viewport, || self.app.view());
        self.view_reads_viewport.set(reads_viewport);
        view.prepare(&self.scroll)
    }

    fn install_view(&mut self, prepared: PreparedView<A::Message>) {
        let focus_after_removal = self
            .focused_node()
            .filter(|id| self.in_scope(*id))
            .and_then(|id| self.bindings.get(&id))
            .map(|binding| binding.focus_after_removal.clone())
            .unwrap_or_default();
        let retained_roving_focus = self.capture_retained_roving_focus();
        let pressed_role = self
            .pressed
            .as_deref()
            .and_then(|key| self.dom.by_id(key))
            .and_then(|id| self.dom.get(id).ok())
            .map(Node::role);
        let pressed_lease = self.pressed_lease();
        if self.layout_focus.is_some() && self.focused_reveal_inset_grew(&prepared.dom) {
            self.layout_focus = None;
        }
        self.dom = prepared.dom;
        self.has_scroll_input_handler = prepared
            .bindings
            .values()
            .any(|binding| binding.gestures.scroll.is_some());
        self.bindings = prepared.bindings;
        self.paint_bindings = prepared.paint_bindings;
        self.parked_editors = prepared.parked_editors;
        // Only a request that waits for a composition needs the old focus.
        let focus_before = self.deferred_focus.is_some().then(|| self.focused.clone());
        self.reconcile_editors();
        self.computed = None;
        self.reconcile_controls(focus_after_removal, retained_roving_focus);
        self.reconcile_scrollbars();
        if self.focused.as_ref().is_some_and(|key| {
            self.dom
                .by_id(key)
                .is_none_or(|id| !self.focus_eligible(id))
        }) {
            self.set_focus(None);
        }
        if let Some(before) = focus_before {
            self.follow_rebuild_focus(&before);
        }
        self.settle_focus_request(false);
        self.apply_text_selection_requests();
        self.retain_slider_space_focus();
        self.hovered = self.hovered.take().filter(|key| {
            self.dom
                .by_id(key)
                .is_some_and(|id| self.has_interaction_binding(id))
        });
        self.pressed = self.pressed.take().filter(|key| {
            self.dom.by_id(key).is_some_and(|id| {
                self.in_scope(id)
                    && self
                        .dom
                        .get(id)
                        .is_ok_and(|node| node.is_focusable() && Some(node.role()) == pressed_role)
            })
        });
        // A held press belongs to the operation that was bound when it began.
        if !AccessibilityPress::same(pressed_lease.as_ref(), self.pressed_lease().as_ref()) {
            self.pressed = None;
        }
        if self
            .keyboard_press
            .as_ref()
            .is_some_and(|kp| self.pressed.as_deref() != Some(kp.owner.as_str()))
        {
            self.keyboard_press = None;
        }
    }
}

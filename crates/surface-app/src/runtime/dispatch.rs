//! Translate focused input and host events into messages.

use crate::controls;
use crate::dispatch_context;
use crate::frame_input;
use crate::keys;
use crate::press_ripple;
#[cfg(feature = "devtools")]
use crate::trace;
use crate::{
    AnimationFrame, AppError, Application, Binding, EditKey, Event, FocusNavigation, Key,
    KeyFocusInput, KeyFocusNavigationHandler, KeyPress, Modifiers, Runtime, ScrollInput,
    TextAction,
};
use surface::{NodeId, Role};

impl<A: Application> Runtime<A> {
    pub(crate) fn hit(&self, x: f32, y: f32) -> Option<NodeId> {
        let id = self.raw_hit(x, y)?;
        if self.bindings.get(&id)?.slider_limits.is_some() {
            Some(
                self.horizontal_pair_at(Some(id), x, y)
                    .map_or(id, |pair| pair.thumb),
            )
        } else {
            Some(id)
        }
    }
    pub(crate) fn raw_hit(&self, x: f32, y: f32) -> Option<NodeId> {
        self.computed
            .as_ref()?
            .hit_test_where(&self.dom, x, y, |id| self.in_scope(id))
    }
    pub(crate) fn stable(&self, id: NodeId) -> Option<String> {
        self.dom.get(id).ok()?.stable_id().map(str::to_owned)
    }
    pub(crate) fn focused_node(&self) -> Option<NodeId> {
        self.dom.by_id(self.focused.as_deref()?)
    }
    fn cancel_within_focus(&self) -> Option<A::Message> {
        if self.active_scope_root().is_some() {
            return None;
        }
        let mut id = self.focused_node().filter(|id| self.in_scope(*id))?;
        loop {
            if let Some(message) = self.bindings.get(&id)?.cancel_within.clone() {
                return Some(message);
            }
            id = self.dom.get(id).ok()?.parent()?;
        }
    }
    pub(crate) fn message(&mut self, message: Option<A::Message>) -> Result<bool, AppError> {
        if let Some(message) = message {
            self.queue.post(message);
            self.flush()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }
    /// The host calls this for each key press before the field handles it.
    /// Returns `true` when a focused handler, scoped shortcut or repeat guard
    /// consumes the press. During IME composition, the field keeps its keys.
    pub fn key(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        {
            let private = self.focused_is_password();
            if let Some(recorder) = self.replay.as_mut() {
                recorder.record_key(press, private);
            }
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_input("Key", None, None, None);
        let scroll_focus = self.keyboard_scroll_focus();
        // A focus request that waits moves focus first. Then the handler of
        // the old focus does not run, and the key goes to the target.
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        let result = self.key_press(press);
        self.end_keyboard_scroll_focus(scroll_focus);
        self.retain_slider_space_focus();
        if matches!(result, Ok(true)) {
            self.keyboard_focus_visible = true;
        }
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }

    /// Notify the runtime of a logical key release. A held Space activates
    /// its control here. A host also sends `Event::Blur` when it loses input
    /// focus and may miss a release.
    pub fn key_released(&mut self, key: &Key) {
        let _ = self.release_key(key);
    }

    /// Notify the runtime of a logical key release and report whether it
    /// released a held keyboard press or ripple that needs a redraw.
    /// Use [`Runtime::try_release_key`] to see an activation error.
    pub fn release_key(&mut self, key: &Key) -> bool {
        match self.try_release_key(key) {
            Ok(released) => released,
            Err(_error) => {
                #[cfg(feature = "devtools")]
                log::error!(target: "surface_app", "activation on key release failed: {_error}");
                true
            }
        }
    }

    /// Like [`Runtime::release_key`]. A held Space activates its control
    /// here, unless focus, the focus scope or the control changed since the
    /// press.
    pub fn try_release_key(&mut self, key: &Key) -> Result<bool, AppError> {
        if *key == Key::Space {
            self.slider_space_owner = None;
        }
        let pending = self
            .keyboard_press
            .as_ref()
            .filter(|press| {
                *key == Key::Space
                    && press.activate_on_release
                    && press.scope_epoch == self.scope_epoch
            })
            .map(|press| press.owner.clone());
        let released = self.release_keyboard_press(key);
        if let Some(owner) = pending {
            let current = self.focused.as_deref() == Some(owner.as_str())
                && !self.has_pending_composition()
                && self
                    .dom
                    .by_id(&owner)
                    .is_some_and(|id| self.in_scope(id) && self.focus_eligible(id));
            if current {
                self.keyboard_focus_visible = true;
                self.activate(&owner)?;
            }
        }
        Ok(released)
    }

    pub(crate) fn retain_slider_space_focus(&mut self) {
        if self.slider_space_owner.is_some() && self.slider_space_owner != self.focused {
            self.slider_space_owner = None;
        }
    }

    fn key_press(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        let _input_time =
            dispatch_context::enter_input_time(self.input_time_ms(), self.scope_epoch);
        // The composition owns the keys. Enter commits the candidate.
        if self.editors.values().any(|editor| editor.is_composing()) {
            return Ok(false);
        }
        let Some(id) = self.focused_node() else {
            return Ok(false);
        };
        let disabled_menu_item = self
            .bindings
            .get(&id)
            .is_some_and(Binding::disabled_menu_focus);
        let modifiers = press.modifiers;
        let activation_key = matches!(press.key, Key::Enter | Key::Space)
            && !modifiers.control
            && !modifiers.alt
            && !modifiers.meta;
        if disabled_menu_item && activation_key {
            return Ok(true);
        }
        if let Some(message) = self
            .bindings
            .get(&id)
            .filter(|binding| !binding.disabled_menu_focus())
            .and_then(|binding| binding.key.clone())
            .and_then(|handler| handler(press))
        {
            #[cfg(feature = "devtools")]
            if let (Some(recorder), Some(focused)) = (&mut self.trace, &self.focused) {
                recorder.set_source(focused, trace::Handler::Key);
            }
            return self.message(Some(message));
        }
        if self.navigate_key_focus(id, press)? || self.focus_shortcut(id, press) {
            return Ok(true);
        }
        if !self.has_pending_composition() {
            let handled = match &press.key {
                Key::ArrowUp | Key::ArrowDown if modifiers.is_empty() => {
                    self.open_menu_by_arrow(id, press.repeat)?
                }
                Key::Character(letter)
                    if !modifiers.control && !modifiers.alt && !modifiers.meta =>
                {
                    self.focus_menu_letter(id, letter)
                }
                _ => false,
            };
            if handled {
                return Ok(true);
            }
        }
        if press.key == Key::Space
            && press.modifiers.is_empty()
            && self.in_scope(id)
            && self.focus_eligible(id)
            && self
                .dom
                .get(id)
                .is_ok_and(|node| node.role() == Role::Slider)
            && self
                .bindings
                .get(&id)
                .is_some_and(|binding| binding.value.is_some())
        {
            if !press.repeat {
                self.slider_space_owner.clone_from(&self.focused);
            }
            return Ok(true);
        }
        if press.repeat {
            return Ok(activation_key
                && !self.has_pending_composition()
                && self.in_scope(id)
                && self.bindings.get(&id).is_some_and(|binding| {
                    // Space acts on release, so its repeats never act.
                    (binding.suppress_repeated_activation || press.key == Key::Space)
                        && binding.activate.is_some()
                })
                && self
                    .dom
                    .get(id)
                    .is_ok_and(|node| node.is_focusable() && node.role() != Role::TextInput));
        }
        if activation_key
            && !self.has_pending_composition()
            && self.in_scope(id)
            && self.focus_eligible(id)
        {
            if let Some(kb_key) = press_ripple::KeyboardPressKey::from_key(&press.key) {
                self.begin_keyboard_press(id, kb_key);
            }
        }
        Ok(false)
    }

    fn navigate_key_focus(&mut self, id: NodeId, press: &KeyPress) -> Result<bool, AppError> {
        let Some(binding) = self.bindings.get(&id) else {
            return Ok(false);
        };
        let Some(handler) = binding.key_focus_navigation.clone() else {
            return Ok(false);
        };
        let from_editor = binding.key_focus_input != KeyFocusInput::Control;
        let editor_arrow =
            matches!(press.key, Key::ArrowUp | Key::ArrowDown) && press.modifiers.is_empty();
        let editor_submit = binding.key_focus_input == KeyFocusInput::Editor
            && !binding.text_options.multiline
            && press.text_action() == Some(TextAction::Submit);
        if self.has_pending_composition()
            || !self.in_scope(id)
            || !self.dom.get(id).is_ok_and(|node| {
                node.is_focusable() && (node.role() == Role::TextInput) == from_editor
            })
            || (from_editor && !editor_arrow && !editor_submit)
        {
            return Ok(false);
        }
        let navigation = match handler {
            KeyFocusNavigationHandler::Navigation(handler) => match handler(press) {
                Some(navigation) => Ok(navigation),
                None => return Ok(false),
            },
            KeyFocusNavigationHandler::FocusOnly(handler) => match handler(press) {
                Some(target) => Err(target),
                None => return Ok(false),
            },
        };
        if press.repeat {
            return Ok(true);
        }
        #[cfg(feature = "devtools")]
        if let (Some(recorder), Some(focused)) = (&mut self.trace, &self.focused) {
            recorder.set_source(focused, trace::Handler::Key);
        }
        match navigation {
            Ok(navigation) => self.apply_focus_navigation(navigation),
            Err(target) => {
                if self
                    .dom
                    .by_id(&target)
                    .is_some_and(|node| self.in_scope(node) && self.focus_eligible(node))
                    && self.focused.as_deref() != Some(target.as_str())
                {
                    self.set_focus(Some(target));
                    self.computed = None;
                    self.layout_focus = None;
                    self.ime_area = None;
                    self.text_drag = None;
                }
                Ok(true)
            }
        }
    }

    fn focus_shortcut(&mut self, source: NodeId, press: &KeyPress) -> bool {
        let Some(target) = self.focus_shortcut_target(source, press) else {
            return false;
        };
        if !press.repeat && self.focused.as_deref() != Some(target) {
            let target = target.to_owned();
            self.set_focus(Some(target));
            self.computed = None;
            self.layout_focus = None;
            self.ime_area = None;
            self.text_drag = None;
        }
        true
    }

    fn focus_shortcut_target(&self, source: NodeId, press: &KeyPress) -> Option<&str> {
        let focused = self.dom.get(source).ok()?;
        if !self.focus_eligible(source)
            || focused.role() == Role::TextInput
            || self.has_pending_composition()
        {
            return None;
        }
        let mut owner = Some(source);
        while let Some(id) = owner.filter(|id| self.in_scope(*id)) {
            let binding = self.bindings.get(&id)?;
            if let Some(shortcut) = binding
                .focus_shortcuts
                .iter()
                .find(|chord| chord.matches(press))
            {
                let target = self.dom.by_id(&shortcut.message)?;
                return (self.in_scope(target)
                    && self.descendant(target, id)
                    && self.focus_eligible(target)
                    && self.has_tab_extent(target))
                .then_some(shortcut.message.as_str());
            }
            owner = self.dom.get(id).ok()?.parent();
        }
        None
    }
    /// The host calls this after `key` returns `false`. Sends the message
    /// of the first matching `Application::shortcuts` entry and returns
    /// `true`. Returns `false` during an IME composition, with no match,
    /// and for a chord a focused text field owns: any chord without Control
    /// or Command, and Cmd/Ctrl with A, C, X, V, Z or Y. A repeated press
    /// that matches is consumed and sends nothing.
    pub fn shortcut(&mut self, press: &KeyPress) -> Result<bool, AppError> {
        let scroll_focus = self.keyboard_scroll_focus();
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        self.end_keyboard_scroll_focus(scroll_focus);
        if self.editors.values().any(|editor| editor.is_composing()) {
            return Ok(false);
        }
        if self.input_snapshot().is_some() && keys::field_owns(press) {
            return Ok(false);
        }
        let Some(shortcut) = self.app.shortcuts().into_iter().find(|s| s.matches(press)) else {
            return Ok(false);
        };
        if press.repeat || self.scopes_block_application_shortcuts() {
            return Ok(true);
        }
        self.message(Some(shortcut.message))
    }
    /// Semantic drivers and platform input use the same activation path.
    pub fn activate(&mut self, stable_id: &str) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        if let Some(recorder) = self.replay.as_mut() {
            recorder.record_activate(stable_id);
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_input("ActivateId", Some(stable_id), None, None);
        let scroll_focus = self.keyboard_scroll_focus();
        // A focus request that waits is older than this activation. Apply
        // it first, so a later rebuild cannot pull focus back to it.
        self.settle_focus_request(true);
        self.apply_text_selection_requests();
        // This press replaces one that waits for the release of Space.
        if self
            .keyboard_press
            .as_ref()
            .is_some_and(|press| press.activate_on_release && press.owner == stable_id)
        {
            self.release_keyboard_press(&Key::Space);
        }
        let result = self.activate_id(stable_id);
        self.end_keyboard_scroll_focus(scroll_focus);
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }
    pub(crate) fn activate_id(&mut self, stable_id: &str) -> Result<bool, AppError> {
        let id = self
            .dom
            .by_id(stable_id)
            .filter(|id| self.in_scope(*id) && self.dom.get(*id).is_ok_and(|n| n.is_focusable()))
            .ok_or_else(|| {
                #[cfg(feature = "devtools")]
                log::warn!(target: "surface_app", "activate: missing or out-of-scope control {stable_id}");
                AppError::MissingControl(stable_id.to_owned())
            })?;
        if self.protects_composition(id) {
            return Ok(false);
        }
        self.pending_roving_focus = None;
        let focus_changed = self.focused.as_deref() != Some(stable_id);
        if focus_changed {
            self.slider_space_owner = None;
            self.cancel_composition();
        }
        self.set_focus(Some(stable_id.to_owned()));
        let (message, focus_target) = self.bindings.get(&id).map_or((None, None), |binding| {
            (
                binding.activate.clone(),
                binding.focus_after_activation.clone(),
            )
        });
        #[cfg(feature = "devtools")]
        self.trace_source(stable_id, trace::Handler::Press);
        match (message, focus_target) {
            (Some(message), Some(target)) => {
                self.apply_focus_navigation(FocusNavigation { target, message })
            }
            (message, _) => self
                .message(message)
                .map(|changed| changed || focus_changed),
        }
    }
    pub fn dispatch(&mut self, event: Event) -> Result<bool, AppError> {
        #[cfg(feature = "devtools")]
        {
            let private = self.focused_is_password();
            if let Some(recorder) = self.replay.as_mut() {
                recorder.record_event(&event, private);
            }
        }
        self.dispatch_with(event, Self::dispatch_observed_event)
    }
    pub(crate) fn dispatch_with(
        &mut self,
        event: Event,
        dispatch: impl FnOnce(&mut Self, Event) -> Result<bool, AppError>,
    ) -> Result<bool, AppError> {
        if matches!(
            event,
            Event::PointerDown { .. } | Event::FocusNext { .. } | Event::Blur
        ) {
            self.pending_roving_focus = None;
        }
        if matches!(event, Event::FocusNext { .. } | Event::Blur) {
            self.focus_before_pointer_press = None;
        }
        if matches!(
            event,
            Event::PointerDown { .. } | Event::SecondaryDown { .. } | Event::Cancel | Event::Blur
        ) {
            self.slider_space_owner = None;
        }
        #[cfg(feature = "devtools")]
        let span = self.trace_event(&event);
        let keyboard = match event {
            Event::PointerDown { .. } | Event::SecondaryDown { .. } => Some(false),
            Event::FocusNext { .. } | Event::Activate | Event::Edit { .. } => Some(true),
            _ => None,
        };
        let scroll_focus = self.keyboard_scroll_focus();
        // An input that is not an IME event ends the wait for a commit after
        // an empty preedit. Move focus first, so the input goes to the target.
        let text_input = matches!(
            event,
            Event::Ime(_) | Event::ImeFor { .. } | Event::InputValue { .. }
        );
        let settled = !text_input && self.settle_focus_request(true);
        let selection_changed = !text_input && self.apply_text_selection_requests();
        let result = dispatch(self, event);
        // No short circuit: the request is settled whatever the event did.
        let settled = self.settle_focus_request(false) | settled;
        let selection_changed = self.apply_text_selection_requests() | selection_changed;
        self.end_keyboard_scroll_focus(scroll_focus);
        let result = result.map(|changed| changed | settled | selection_changed);
        self.retain_slider_space_focus();
        if let (Some(visible), Ok(true)) = (keyboard, &result) {
            self.keyboard_focus_visible = visible;
        }
        #[cfg(feature = "devtools")]
        self.trace_input_end(span, &result);
        result
    }
    pub(crate) fn dispatch_event(
        &mut self,
        event: Event,
        policy: frame_input::PointerPolicy,
    ) -> Result<bool, AppError> {
        let suppress_touch_activation = policy == frame_input::PointerPolicy::SuppressActivation;
        match event {
            Event::PointerDown { x, y } => {
                let clicks = std::mem::take(&mut self.click_count);
                if self.has_captured_drag() || self.has_slider_pair_capture() {
                    self.cancel_pointer()?;
                }
                if self.scrollbar_pointer_down(x, y)? {
                    return Ok(true);
                }
                let hit = self.raw_hit(x, y);
                let pair = self.horizontal_pair_at(hit, x, y);
                let hit = pair.as_ref().map(|pair| pair.thumb).or(hit);
                if self.protects_pointer_composition(hit) {
                    return Ok(false);
                }
                if x.is_finite()
                    && y.is_finite()
                    && self.active_scope_root().is_none()
                    && self.computed.is_some()
                    && !(self.has_pending_composition() && self.drag_candidate(hit, x, y).is_some())
                {
                    let frame = AnimationFrame {
                        now_ms: self.input_time_ms(),
                        reduced_motion: self.reduced_motion(),
                        dom: &self.dom,
                        layout: self.computed.as_ref(),
                    };
                    self.animation_rebuild_pending |=
                        self.app.nonmodal_primary_press(frame, (x, y));
                }
                if let Some(pair) = pair {
                    return self.start_pair_drag(pair, x, y);
                }
                let observes_application = self.app.observes_frame_input();
                let ripple = hit.and_then(|id| self.press_ripple_contact(id));
                let press_bounds = if observes_application || ripple.is_some() {
                    hit.and_then(|id| {
                        self.computed
                            .as_ref()?
                            .nodes
                            .get(id.index())
                            .map(|node| node.bounds)
                    })
                } else {
                    None
                };
                let drag = self.drag_candidate(hit, x, y);
                if let Some(id) = drag {
                    if self.has_pending_composition() {
                        return Ok(false);
                    }
                    self.begin_drag(id, x, y);
                } else {
                    self.cancel_composition();
                }
                self.keyboard_press = None;
                self.cancel_press_ripple();
                if !observes_application {
                    self.press_observation.clear_application();
                }
                self.modal_outside = self.outside_scope(x, y, hit);
                if self.modal_outside {
                    self.pressed = None;
                    return Ok(true);
                }
                self.pressed = hit.and_then(|id| self.stable(id));
                if let Some((id, bounds)) = self.pressed.as_deref().zip(press_bounds) {
                    let time = self.input_time_ms();
                    self.press_observation.accept(
                        id,
                        (x, y),
                        bounds,
                        time,
                        observes_application,
                        ripple,
                    );
                }
                self.hovered = self.pressed.clone();
                let defer_focus = hit
                    .and_then(|id| self.bindings.get(&id))
                    .is_some_and(|binding| binding.focus_on_pointer_release);
                if drag.is_none()
                    && !defer_focus
                    && policy != frame_input::PointerPolicy::DeferFocus
                {
                    // Blank clicks within a modal must not release its focus scope.
                    if self.pressed.is_some() || self.active_scope_root().is_none() {
                        if self.pressed.is_some() && self.pressed != self.focused {
                            self.focus_before_pointer_press = self.focused.clone();
                        } else if self.pressed.is_none() {
                            self.focus_before_pointer_press = None;
                        }
                        let next = self.pressed.clone();
                        self.set_focus(next);
                        // Also a press on empty space is a choice of focus.
                        self.window_focus = None;
                    }
                    if self.start_range_drag() {
                        return self.range_pointer(x, y, false);
                    }
                    self.place_text_cursor(x, y, false, clicks);
                }
                Ok(true)
            }
            Event::SecondaryDown { x, y } => {
                if self.protects_pointer_composition(self.hit(x, y)) {
                    return Ok(false);
                }
                self.secondary_down(x, y)
            }
            Event::PointerUp { x, y } => {
                if self.end_scrollbar_drag() {
                    return Ok(true);
                }
                let drag_tap = self.captured_drag.is_some();
                if self.update_drag(x, y, true, suppress_touch_activation)? {
                    return Ok(true);
                }
                if let Some(drag) = &self.range_drag {
                    let paired = drag.is_pair();
                    if paired && suppress_touch_activation {
                        return self.cancel_pointer();
                    }
                    if !paired {
                        self.press_observation.release();
                    }
                    let result = self.range_pointer(x, y, true);
                    if self.has_slider_pair_capture() {
                        self.press_observation.release();
                    }
                    self.range_drag = None;
                    self.pressed = None;
                    return result;
                }
                if std::mem::take(&mut self.modal_outside) {
                    return if !suppress_touch_activation && self.outside_scope(x, y, self.hit(x, y))
                    {
                        self.dismiss_scope(controls::ModalDismissInput::Outside)
                    } else {
                        Ok(true)
                    };
                }
                self.text_drag = None;
                if suppress_touch_activation {
                    self.pressed = None;
                    return Ok(true);
                }
                let hit = self.hit(x, y).and_then(|id| self.stable(id));
                if let Some(pressed) = self
                    .pressed
                    .take()
                    .filter(|pressed| hit.as_ref() == Some(pressed))
                {
                    self.press_observation.release();
                    // An unclaimed gesture still acts as the original tap.
                    if drag_tap {
                        self.cancel_composition();
                    }
                    if self.focused.as_deref() != Some(pressed.as_str()) {
                        self.focus_before_pointer_press = self.focused.clone();
                    }
                    self.activate_id(&pressed).map(|_| true)
                } else {
                    Ok(true)
                }
            }
            Event::FocusNext { reverse } => {
                if self.has_captured_drag() {
                    self.cancel_pointer()?;
                }
                let collapsed = match self.dismiss_tab_scope()? {
                    controls::TabDismissal::Standard => None,
                    controls::TabDismissal::Resume { collapsed } => Some(collapsed),
                    controls::TabDismissal::Consumed => return Ok(true),
                };
                let controls = self.tab_controls(collapsed.as_ref(), reverse);
                if controls.is_empty() {
                    self.cancel_composition();
                    let next = match &collapsed {
                        None => self.scope_entry(),
                        Some(ids) => self
                            .focused
                            .as_ref()
                            .filter(|key| !ids.contains(*key))
                            .cloned(),
                    };
                    self.set_focus(next);
                    return Ok(true);
                }
                let current = self.focused_node();
                let relative = || {
                    // A programmatically focused opener still anchors Tab
                    // on dismissal even when it is not itself a Tab stop.
                    let anchor = collapsed.as_ref().and(current)?;
                    if reverse {
                        controls.iter().rposition(|id| *id < anchor)
                    } else {
                        controls.iter().position(|id| *id > anchor)
                    }
                };
                let current = current.and_then(|id| controls.iter().position(|key| *key == id));
                let next = match (current, reverse) {
                    (Some(i), true) => (i + controls.len() - 1) % controls.len(),
                    (Some(i), false) => (i + 1) % controls.len(),
                    (None, true) => relative().unwrap_or(controls.len() - 1),
                    (None, false) => relative().unwrap_or(0),
                };
                let next = controls[next];
                if self.protects_composition(next) {
                    return Ok(false);
                }
                self.cancel_composition();
                let next = self.stable(next);
                self.set_focus(next);
                Ok(true)
            }
            Event::Activate => {
                if self
                    .focused_node()
                    .and_then(|id| self.bindings.get(&id))
                    .is_some_and(Binding::disabled_menu_focus)
                {
                    return Ok(false);
                }
                // A held Space activates on release (`try_release_key`).
                if let Some(press) = self.keyboard_press.as_mut().filter(|press| {
                    press.key == press_ripple::KeyboardPressKey::Space
                        && self.focused.as_deref() == Some(press.owner.as_str())
                }) {
                    press.activate_on_release = true;
                    return Ok(true);
                }
                if let Some(id) = self.focused.clone() {
                    let activated = self.activate_id(&id)?;
                    let held = self
                        .keyboard_press
                        .as_ref()
                        .is_some_and(|kp| kp.owner == id);
                    Ok(activated || held)
                } else {
                    Ok(false)
                }
            }
            Event::Text(text) => self.editing_event(Event::Text(text)),
            Event::Backspace => self.editing_event(Event::Edit {
                key: EditKey::Backspace,
                extend: false,
                by_word: false,
            }),
            Event::PointerMove { x, y } => {
                if let Some(handled) = self.scrollbar_drag_move(x, y)? {
                    return Ok(handled);
                }
                if self.update_drag(x, y, false, false)? {
                    return Ok(true);
                }
                let scrollbar_hover_changed = self.update_scrollbar_hover(x, y);
                let hover = self.hit(x, y).and_then(|id| self.stable(id));
                let changed = self.hovered != hover;
                self.hovered = hover;
                if self.range_drag.is_some() {
                    return self.range_pointer(x, y, false);
                }
                self.place_text_cursor(x, y, true, 1);
                Ok(changed || scrollbar_hover_changed || self.text_drag.is_some())
            }
            Event::PointerLeave => {
                let hover_changed = self.hovered.take().is_some();
                let bar_changed = self.scrollbar_pointer_leave();
                Ok(hover_changed || bar_changed)
            }
            Event::ImeFor { id, event } => {
                if self.focused.as_ref() != Some(&id) {
                    return Ok(false);
                }
                let cancelled = self.cancel_drag_for_editing()?;
                self.editing_event(Event::Ime(event))
                    .map(|handled| handled || cancelled)
            }
            Event::Edit {
                key,
                extend,
                by_word,
            } => {
                if !extend && !by_word && self.keyboard_scroll(key)? {
                    return Ok(true);
                }
                if self
                    .focused_node()
                    .and_then(|id| self.dom.get(id).ok())
                    .is_some_and(|n| n.role() != Role::TextInput)
                {
                    self.navigate_control(key, extend, by_word)
                } else {
                    self.editing_event(Event::Edit {
                        key,
                        extend,
                        by_word,
                    })
                }
            }
            Event::SetValue { id, value } => self.set_value(&id, value),
            event @ Event::Ime(_) => {
                let cancelled = self.cancel_drag_for_editing()?;
                self.editing_event(event)
                    .map(|handled| handled || cancelled)
            }
            event @ (Event::InputValue { .. } | Event::Select { .. }) => self.editing_event(event),
            Event::Blur => {
                let bar = self.end_scrollbar_drag();
                let pointer = self.cancel_pointer()?;
                self.editing_event(Event::Blur)
                    .map(|changed| bar || pointer || changed)
            }
            Event::Cancel => {
                if self.end_scrollbar_drag() {
                    return Ok(true);
                }
                let dragging = self.has_captured_drag()
                    || self.has_slider_pair_capture()
                    || self.raw_pointer_capture.is_some();
                let pointer = self.cancel_pointer()?;
                if dragging {
                    return Ok(true);
                }
                let composing = self.has_pending_composition();
                self.cancel_composition();
                if composing {
                    return Ok(true);
                }
                if let Some(message) = self.cancel_within_focus() {
                    return self.message(Some(message));
                }
                if self.active_scope_root().is_none() && self.app.cancel_transient() {
                    self.flush()?;
                    return Ok(true);
                }
                self.dismiss_scope(controls::ModalDismissInput::Escape)
                    .map(|handled| handled || pointer)
            }
            Event::Scroll {
                x,
                y,
                delta_x,
                delta_y,
            } => self.dispatch_wheel(ScrollInput {
                position: (x, y),
                delta: (delta_x, delta_y),
                modifiers: Modifiers::default(),
            }),
        }
    }
}

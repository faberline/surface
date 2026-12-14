//! Keyboard focus across a window that is not active.
//!
//! `Event::Blur` drops the focus, because the host can miss any release
//! while its window is inactive. The host calls these two methods instead,
//! so that the focus comes back with the window.
use crate::{AppError, Application, Event, Runtime};

/// The focus to give back when the window is active again.
pub(crate) struct WindowFocus {
    target: String,
    keyboard_focus_visible: bool,
    /// A frame had already scrolled the target into view.
    revealed: bool,
}

impl WindowFocus {
    pub(crate) fn target(&self) -> &str {
        &self.target
    }
}

impl<A: Application> Runtime<A> {
    /// The window of the host became inactive. This remembers the focused
    /// node and then dispatches [`Event::Blur`].
    ///
    /// A focus request that waits for a text composition applies first,
    /// because the composition ends here.
    pub fn window_deactivated(&mut self) -> Result<bool, AppError> {
        let scroll_focus = self.keyboard_scroll_focus();
        self.cancel_composition();
        self.settle_focus_request(true);
        self.end_keyboard_scroll_focus(scroll_focus);
        // A repeated call finds no focus and keeps the remembered one.
        if let Some(target) = self.focused.clone() {
            self.window_focus = Some(WindowFocus {
                target,
                keyboard_focus_visible: self.keyboard_focus_visible,
                revealed: self.layout_focus == self.focused,
            });
        }
        self.dispatch(Event::Blur)
    }

    /// The window of the host is active again. The node that had the focus
    /// gets it back if it can still take focus inside the active modal
    /// scope, and if nothing else was chosen in the meantime. A focus
    /// request and a press on another place are such choices. Returns `true`
    /// if the focus moved.
    ///
    /// This sends no message, and keeps the text selection, the scroll
    /// positions and the visibility of the focus ring. An IME composition
    /// stays cancelled. After this call, the host must update its text input
    /// area from [`Self::input_snapshot`] and request a frame.
    pub fn window_activated(&mut self) -> Result<bool, AppError> {
        let scroll_focus = self.keyboard_scroll_focus();
        let requested = self.settle_focus_request(true);
        self.end_keyboard_scroll_focus(scroll_focus);
        let Some(memory) = self.window_focus.take() else {
            return Ok(requested);
        };
        if self.focused.is_some() || !self.focusable_in_scope(&memory.target) {
            return Ok(requested);
        }
        if let Some(geometry) = self.text_geometry.get_mut(&memory.target) {
            geometry.resume_focus();
        }
        self.keyboard_focus_visible = memory.keyboard_focus_visible;
        self.set_focus(Some(memory.target));
        // No new reveal: the user's scroll position stays.
        self.layout_focus = memory.revealed.then(|| self.focused.clone()).flatten();
        Ok(true)
    }
}

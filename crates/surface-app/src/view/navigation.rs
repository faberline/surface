//! Roving focus, shortcut routing, and keyboard navigation.

use super::{KeyFocusInput, KeyFocusNavigationHandler, View};
use crate::{controls, EditKey, FocusNavigation, Key, KeyPress, Modifiers, Roving, Shortcut};
use std::rc::Rc;

impl<M> View<M> {
    pub fn roving(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: false,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Give each enabled member of a roving group its own Tab stop.
    /// Call this after configuring the group's arrow navigation.
    pub fn tab_through_roving_members(mut self) -> Self {
        if let Some(group) = &mut self.roving {
            group.tab_through = true;
        }
        self
    }

    /// Enter this group at its first enabled tab stop in logical order.
    /// Either Tab direction enters at the same stop. The current member
    /// keeps the group's tab stop until focus moves out of the group.
    pub fn roving_first(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: false,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Keep focus in this named roving group during a rebuild. If a focused
    /// member is removed or disabled, try its explicit fallback, then the
    /// selected or first enabled member of this group. A previously visible
    /// member that moves in the group's order is revealed again.
    pub fn roving_retained(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: false,
        });
        self
    }

    /// Retain focus as with [`Self::roving_retained`] and keep a fully visible
    /// focused item in view when rows resize in flow. Once the user scrolls the
    /// item out of view, a layout rebuild alone leaves it there.
    pub fn roving_retained_layout(mut self, options: Roving) -> Self {
        self.roving = Some(controls::RovingGroup {
            options,
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Axis,
            reveal_after_rebuild: true,
        });
        self
    }

    /// Give this named group one Tab stop at its first enabled member.
    /// Right and Down advance in authored order. Left and Up go back.
    /// Arrows wrap and move focus without activating a control. The order
    /// applies in either layout direction. Focus survives rebuilds as with
    /// [`Self::roving_retained`].
    pub fn roving_all_arrows(mut self) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::vertical(false),
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: true,
            arrows: controls::RovingArrows::All,
            reveal_after_rebuild: false,
        });
        self
    }
    /// Use Right and Down to advance in an existing roving group. Left and
    /// Up go back. Preserve the group's Tab entry, focus retention and
    /// activation policy.
    pub fn with_all_roving_arrows(mut self) -> Self {
        if let Some(group) = &mut self.roving {
            group.arrows = controls::RovingArrows::All;
        }
        self
    }
    /// Give this named layout grid one Tab stop and manual arrow navigation.
    ///
    /// Either Tab direction enters at the first enabled member. Left and Right
    /// move physically within the measured row. Up and Down go to the nearest
    /// horizontal center in the neighboring row that has an eligible action.
    /// Home and End follow the row's authored order. Navigation does not wrap
    /// or invoke the action. Keep stable IDs on the actions. Use grid, row and
    /// cell accessibility roles for the authored structure.
    ///
    /// When an action is removed, an explicit focus fallback still comes
    /// first. Otherwise keep focus near the old measured position in this grid.
    pub fn roving_grid(mut self) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::horizontal(false),
            tab_through: false,
            first_enabled_on_entry: true,
            retain_focus: true,
            arrows: controls::RovingArrows::Grid,
            reveal_after_rebuild: true,
        });
        self
    }
    /// Give a named standalone radio group one Tab stop. Either direction
    /// enters at the checked enabled member when one exists. Otherwise Tab
    /// enters at the first enabled member and Shift+Tab at the last.
    ///
    /// All four arrows wrap and activate the next eligible radio's press
    /// binding. Right and Down advance in authored order by default. Set
    /// `reverse_horizontal` to swap Left and Right. When the focused member is
    /// removed or disabled, focus falls back to the checked or first eligible
    /// member without invoking its press binding.
    pub fn roving_radio_group(mut self, reverse_horizontal: bool) -> Self {
        self.roving = Some(controls::RovingGroup {
            options: Roving::vertical(true),
            tab_through: false,
            first_enabled_on_entry: false,
            retain_focus: true,
            arrows: controls::RovingArrows::Radio { reverse_horizontal },
            reveal_after_rebuild: true,
        });
        self
    }

    /// Handle key presses while this node has focus. The handler runs
    /// before the field's own key handling. Return `Some(message)` to
    /// consume the press: the field does not see it, and `message` runs.
    /// Return `None` to pass it to the field unchanged. The handler is not
    /// called during an IME composition. See `KeyPress`.
    pub fn on_key(mut self, handler: impl Fn(&KeyPress) -> Option<M> + 'static) -> Self {
        self.key = Some(Rc::new(handler));
        self
    }

    /// Let this node's key handler use the host's ASCII-capable layout for
    /// Command chords with a non-ASCII or unidentified key. For example, a
    /// terminal can handle Command-C on its own selection while its hidden
    /// text field has focus. Other nodes keep their logical keys.
    ///
    /// Does not affect typed text, IME composition or application shortcuts.
    pub fn translate_command_keys(mut self) -> Self {
        self.rare_mut().translate_command_keys = true;
        self
    }

    /// Move focus to a stable ID in this subtree when the chord is pressed.
    /// The focused node must be inside the subtree and the active modal.
    /// Text inputs and pending IME compositions keep their own keys. A
    /// focused `on_key` handler can consume the press first. An eligible
    /// repeated press is consumed without moving focus.
    pub fn focus_shortcut_within(
        mut self,
        key: Key,
        modifiers: Modifiers,
        target: impl Into<String>,
    ) -> Self {
        self.focus_shortcuts
            .push(Shortcut::new(key, modifiers, target.into()));
        self
    }

    /// Handle a key press from this focused non-editor control. The message
    /// may mount the named target. The runtime then focuses that target
    /// within the active scope without activating it.
    ///
    /// A focused `on_key` handler runs first. IME composition keeps its keys.
    /// If a repeated press matches, consume it without running the message.
    pub fn on_key_focus_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Control;
        self
    }

    /// Move focus from this focused non-editor control to the stable ID
    /// that `handler` returns, without running a message. The target must
    /// be focusable in the active scope. Use it for keys that only move
    /// focus, such as a menu typeahead.
    ///
    /// A focused `on_key` handler runs first. IME composition keeps its keys.
    /// A repeated press that matches is consumed without moving focus.
    pub fn on_key_focus(mut self, handler: impl Fn(&KeyPress) -> Option<String> + 'static) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::FocusOnly(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Control;
        self
    }

    /// Move focus from this text input on an unmodified Up or Down arrow.
    /// The message may mount the target in the active scope. Other keys
    /// keep their editing behavior, and an active composition keeps its
    /// arrows. A focused `on_key` handler runs first.
    pub fn on_text_input_arrow_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::EditorArrows;
        self
    }

    /// Move focus from a text input on unmodified Up or Down, or on Submit
    /// in a single-line editor. The message runs before the focus moves.
    /// Other editing keys and active IME composition keep their behavior.
    pub fn on_text_input_key_navigation(
        mut self,
        handler: impl Fn(&KeyPress) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.key_focus_navigation = Some(KeyFocusNavigationHandler::Navigation(Rc::new(handler)));
        self.key_focus_input = KeyFocusInput::Editor;
        self
    }

    /// Handle navigation from this focused control. The message may mount
    /// the named target. The runtime moves focus after the resulting rebuild.
    /// A disabled menu item that accepts focus can still handle navigation.
    pub fn on_focus_navigation(
        self,
        handler: impl Fn(EditKey) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.on_focus_navigation_with_extend(move |key, _| handler(key))
    }
    /// Handle a navigation key and its Shift modifier. The target can
    /// appear in the view after the message runs.
    pub fn on_focus_navigation_with_extend(
        mut self,
        handler: impl Fn(EditKey, bool) -> Option<FocusNavigation<M>> + 'static,
    ) -> Self {
        self.focus_navigation = Some(Rc::new(handler));
        self
    }
    /// Handle Escape when focus is in this subtree without opening a modal.
    /// A captured drag, IME composition or active modal takes precedence.
    pub fn on_cancel_within(mut self, message: M) -> Self {
        self.cancel_within = Some(message);
        self
    }
}

//! The order of one key press, the same with and without a window (#103).
//!
//! The native host and a test without a window both call
//! [`Runtime::key_stroke`], so there is one order.
use crate::{
    AppError, Application, EditKey, Event, InputSnapshot, Key, KeyPress, Modifiers, Runtime,
};

/// What a host knows about one key press. Surface's own types.
///
/// More fields can be added, so build it with [`KeyStroke::new`] or from a
/// [`KeyPress`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyStroke {
    /// The logical key. `None` for a key with no Surface name, for example
    /// one that an input method leaves unidentified.
    pub key: Option<Key>,
    /// The text that the press types, as the platform reports it. A field
    /// inserts this, not the key, so a press without it types nothing.
    pub text: Option<String>,
    pub modifiers: Modifiers,
    /// True for an auto-repeat of a held key.
    pub repeat: bool,
    /// The host treats Option as Meta. `key` then already is the one without
    /// Option, and Option types nothing.
    pub option_as_meta: bool,
}

impl KeyStroke {
    pub fn new(key: Option<Key>, modifiers: Modifiers) -> Self {
        Self {
            key,
            text: None,
            modifiers,
            repeat: false,
            option_as_meta: false,
        }
    }
    /// This stroke with the text that it types.
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
    /// This stroke with its auto-repeat flag set.
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }
    /// This stroke from a host that treats Option as Meta.
    pub fn with_option_as_meta(mut self, option_as_meta: bool) -> Self {
        self.option_as_meta = option_as_meta;
        self
    }
}

impl From<KeyPress> for KeyStroke {
    fn from(press: KeyPress) -> Self {
        Self::new(Some(press.key), press.modifiers).with_repeat(press.repeat)
    }
}

/// What [`Runtime::key_stroke`] did with a press, and what is left for the
/// host to do.
#[derive(Clone, Debug)]
pub enum KeyOutcome {
    /// The focused field is composing. The input method owns the key and
    /// nothing ran.
    Composing,
    /// The app took the press: its key handler, a scoped or app shortcut, or
    /// a repeat guard. Nothing is left to do but to draw.
    Consumed,
    /// The default action of the key. Give it to [`Runtime::dispatch`].
    Dispatch(Event),
    /// Put [`Runtime::selected_text`], if it is not empty, on the clipboard.
    Copy,
    /// Like `Copy`, then call [`Runtime::cut_selection`].
    Cut,
    /// Dispatch the clipboard text as [`Event::Text`].
    Paste,
    /// The press does nothing.
    Unused,
}

impl<A: Application> Runtime<A> {
    /// Route one key press in the order of the native host:
    ///
    /// 1. A composition in the focused field owns the key.
    /// 2. [`Runtime::key`]: the handler of the focused node.
    /// 3. [`Runtime::shortcut`]: the app shortcuts.
    /// 4. The default action of the field or the focused control.
    ///
    /// Steps 1 to 3 run here. Step 4 is returned, because the clipboard
    /// belongs to the host and a host does more around a dispatch. On
    /// `wasm32` step 3 does not run and no clipboard outcome is returned: the
    /// browser owns those chords, as in the web host.
    ///
    /// `ascii` gives the key of the same physical press on an ASCII-capable
    /// layout, or `None`. It is called at most once, and only when a Control,
    /// Command or Option-as-Meta chord has a logical key that is not ASCII or
    /// has no name. The key handler gets it in place of the logical key for
    /// Control and Option-as-Meta chords and, on nodes that opt in via
    /// [`View::translate_command_keys`](crate::View::translate_command_keys),
    /// Command chords. Only one printable ASCII character replaces the key.
    /// A shortcut that does not match the logical key is matched with the
    /// translation. Native Command editing defaults also use that translation.
    ///
    /// Call [`Runtime::key_released`] when a key goes up.
    pub fn key_stroke(
        &mut self,
        stroke: &KeyStroke,
        ascii: impl FnOnce() -> Option<Key>,
    ) -> Result<KeyOutcome, AppError> {
        let input = self.input_snapshot();
        if input.as_ref().is_some_and(|i| i.composing) {
            return Ok(KeyOutcome::Composing);
        }
        let mods = stroke.modifiers;
        let with_key = |key| KeyPress::new(key, mods).with_repeat(stroke.repeat);
        let press = stroke.key.clone().map(with_key);
        // Keep the logical key for focused controls and text. An input method
        // can replace a chord's ASCII character or leave it unidentified.
        let needs_translation = match &stroke.key {
            None => true,
            Some(Key::Character(text)) => !text.is_ascii(),
            Some(_) => false,
        };
        let meta_chord = stroke.option_as_meta && mods.alt && !mods.control && !mods.meta;
        // Control with Alt is AltGr on some platforms, so it types.
        let control_chord = mods.control && !mods.alt && !mods.meta;
        // A field owns editing chords such as Command-C. A custom handler
        // needs the layout key before the field falls back to its editor.
        let command_chord =
            !cfg!(target_arch = "wasm32") && mods.meta && !mods.control && !mods.alt;
        let translate_for_handler = if needs_translation && command_chord {
            // Resolve queued focus just as Runtime::key does before dispatch.
            self.settle_focus_request(true);
            self.focused_node()
                .and_then(|id| self.bindings.get(&id))
                .is_some_and(|binding| binding.translate_command_keys)
        } else {
            needs_translation && (control_chord || meta_chord)
        };
        let mut lookup = Some(ascii);
        let translated = if translate_for_handler {
            lookup.take().and_then(|lookup| lookup())
        } else {
            None
        };
        // In place of the logical key, the app handler gets only one printable
        // ASCII character: a terminal also uses Control+[ and Meta+digit.
        let replacement = translated.clone().filter(|key| {
            matches!(key, Key::Character(c)
                if c.len() == 1 && c.bytes().all(|b| b.is_ascii_graphic()))
        });
        let handler = replacement.map(with_key).or_else(|| press.clone());
        if let Some(handler) = handler {
            if self.key(&handler)? {
                return Ok(KeyOutcome::Consumed);
            }
        }
        // Global shortcuts run on native targets only (decision 0001, D-B;
        // browsers reserve many chords).
        let mut cmd_translated = None;
        if !cfg!(target_arch = "wasm32") {
            if let Some(press) = &press {
                if self.shortcut(press)? {
                    self.cancel_keyboard_press();
                    return Ok(KeyOutcome::Consumed);
                }
            }
            let command = (mods.control || mods.meta) && !mods.alt;
            if needs_translation && (command || meta_chord) {
                let alternate = match lookup {
                    Some(lookup) => lookup(),
                    None => translated,
                };
                if let Some(key) = alternate {
                    if self.shortcut(&with_key(key.clone()))? {
                        self.cancel_keyboard_press();
                        return Ok(KeyOutcome::Consumed);
                    }
                    if command_chord {
                        cmd_translated = Some(key);
                    }
                }
            }
        }
        let default_key = cmd_translated.as_ref().or(stroke.key.as_ref());
        let action = default_action(default_key, stroke.text.as_deref(), mods, input.as_ref());
        Ok(match action {
            // Meta chords do not type. Enter keeps its newline.
            KeyOutcome::Dispatch(Event::Text(_))
                if meta_chord && stroke.key != Some(Key::Enter) =>
            {
                KeyOutcome::Unused
            }
            action => action,
        })
    }
}

/// The default action of a press that the app left.
fn default_action(
    key: Option<&Key>,
    text: Option<&str>,
    mods: Modifiers,
    input: Option<&InputSnapshot>,
) -> KeyOutcome {
    let shift = mods.shift;
    // Control or Command, the shortcut modifier.
    let command = mods.control || mods.meta;
    if command {
        if let Some(Key::Character(key)) = key {
            let key = key.to_lowercase();
            let edit = match key.as_str() {
                "a" => Some(EditKey::SelectAll),
                "z" => Some(if shift { EditKey::Redo } else { EditKey::Undo }),
                "y" => Some(EditKey::Redo),
                _ => None,
            };
            if let Some(key) = edit {
                return KeyOutcome::Dispatch(Event::Edit {
                    key,
                    extend: false,
                    by_word: false,
                });
            }
            // The browser owns the clipboard chords.
            if !cfg!(target_arch = "wasm32") {
                match key.as_str() {
                    "c" => return KeyOutcome::Copy,
                    "x" => return KeyOutcome::Cut,
                    "v" => return KeyOutcome::Paste,
                    _ => {}
                }
            }
        }
    }
    let edit = match key {
        Some(Key::ArrowLeft) => Some(EditKey::Left),
        Some(Key::ArrowRight) => Some(EditKey::Right),
        Some(Key::ArrowUp) => Some(EditKey::Up),
        Some(Key::ArrowDown) => Some(EditKey::Down),
        Some(Key::Home) => Some(EditKey::Home),
        Some(Key::End) => Some(EditKey::End),
        Some(Key::PageUp) => Some(EditKey::PageUp),
        Some(Key::PageDown) => Some(EditKey::PageDown),
        Some(Key::Backspace) => Some(EditKey::Backspace),
        Some(Key::Delete) => Some(EditKey::Delete),
        _ => None,
    };
    if let Some(key) = edit {
        return KeyOutcome::Dispatch(Event::Edit {
            key,
            extend: shift,
            by_word: command,
        });
    }
    let event = match key {
        Some(Key::Tab) => Some(Event::FocusNext { reverse: shift }),
        Some(Key::Enter) if input.is_some_and(|i| i.multiline) => {
            Some(Event::Text("\n".to_owned()))
        }
        Some(Key::Enter) => Some(Event::Activate),
        Some(Key::Escape) => Some(Event::Cancel),
        Some(Key::Space) if input.is_none() => Some(Event::Activate),
        _ if !command => text.map(|text| Event::Text(text.to_owned())),
        _ => None,
    };
    event.map_or(KeyOutcome::Unused, KeyOutcome::Dispatch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_actions_match_the_pre_103_key_table() {
        const NONE: Modifiers = Modifiers {
            shift: false,
            control: false,
            alt: false,
            meta: false,
        };
        const SHIFT: Modifiers = Modifiers {
            shift: true,
            ..NONE
        };
        let multi = InputSnapshot {
            id: "chat".into(),
            label: "Message".into(),
            value: String::new(),
            selection: crate::TextSelection {
                anchor: 0,
                cursor: 0,
            },
            composing: false,
            caret: None,
            multiline: true,
            read_only: false,
        };
        let cmd = Modifiers { meta: true, ..NONE };
        let ctrl = Modifiers {
            control: true,
            ..NONE
        };
        let show = |key: Key, text: Option<&str>, mods, input: Option<&InputSnapshot>| {
            format!("{:?}", default_action(Some(&key), text, mods, input))
        };
        let ch = |s: &str| Key::Character(s.into());
        let cases = [
            (
                show(Key::Enter, None, NONE, Some(&multi)),
                r#"Dispatch(Text("\n"))"#,
            ),
            (
                show(Key::Enter, None, SHIFT, Some(&multi)),
                r#"Dispatch(Text("\n"))"#,
            ),
            (show(Key::Enter, None, NONE, None), "Dispatch(Activate)"),
            (
                show(Key::Escape, None, NONE, Some(&multi)),
                "Dispatch(Cancel)",
            ),
            (
                show(Key::Tab, None, SHIFT, None),
                "Dispatch(FocusNext { reverse: true })",
            ),
            (
                show(Key::ArrowUp, None, SHIFT, Some(&multi)),
                "Dispatch(Edit { key: Up, extend: true, by_word: false })",
            ),
            (
                show(Key::ArrowLeft, None, cmd, Some(&multi)),
                "Dispatch(Edit { key: Left, extend: false, by_word: true })",
            ),
            (
                show(Key::Space, Some(" "), NONE, None),
                "Dispatch(Activate)",
            ),
            (
                show(Key::Space, Some(" "), NONE, Some(&multi)),
                r#"Dispatch(Text(" "))"#,
            ),
            (
                show(ch("z"), Some("z"), Modifiers { shift: true, ..cmd }, None),
                "Dispatch(Edit { key: Redo, extend: false, by_word: false })",
            ),
            (
                show(ch("a"), Some("a"), ctrl, None),
                "Dispatch(Edit { key: SelectAll, extend: false, by_word: false })",
            ),
            (show(ch("b"), Some("b"), cmd, Some(&multi)), "Unused"),
            (
                show(
                    ch("é"),
                    Some("é"),
                    Modifiers { alt: true, ..NONE },
                    Some(&multi),
                ),
                r#"Dispatch(Text("é"))"#,
            ),
            #[cfg(not(target_arch = "wasm32"))]
            (show(ch("c"), Some("c"), cmd, None), "Copy"),
            #[cfg(not(target_arch = "wasm32"))]
            (show(ch("X"), Some("X"), ctrl, None), "Cut"),
            #[cfg(not(target_arch = "wasm32"))]
            (show(ch("v"), Some("v"), cmd, None), "Paste"),
        ];
        for (got, want) in cases {
            assert_eq!(got, want);
        }
    }
}

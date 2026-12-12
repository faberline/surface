//! Host decisions for the app key handler (issue #103). Pure, so they run
//! without a window. Both hosts map their platform key to a `KeyPress`
//! here, ask `route_key`, and run the field's own key handling only on
//! `KeyStep::Pass`.
use surface_app::{Application, EditKey, Event, InputSnapshot, Key, KeyPress, Modifiers, Runtime};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey};

/// What the host does with a key press after asking the app.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum KeyStep {
    /// The app's handler consumed the press. Skip the field.
    Consumed,
    /// Give the press to the field, as without a handler.
    Pass,
    Fail(String),
}

/// Ask the focused node's handler first. `composing` is the host's own
/// composition state (the platform IME session or the DOM composition
/// flags). During a composition the handler is not called; the IME owns
/// the key, and Enter commits the candidate.
pub(crate) fn route_key<A: Application>(
    runtime: &mut Runtime<A>,
    press: Option<KeyPress>,
    composing: bool,
    shortcuts: bool,
    alternate_shortcut: impl FnOnce() -> Option<KeyPress>,
) -> KeyStep {
    let handler = press.clone();
    route_presses(
        runtime,
        handler,
        press,
        composing,
        shortcuts,
        alternate_shortcut,
    )
}

/// `route_key` when the app handler and the shortcuts see different keys.
fn route_presses<A: Application>(
    runtime: &mut Runtime<A>,
    handler: Option<KeyPress>,
    press: Option<KeyPress>,
    composing: bool,
    shortcuts: bool,
    alternate_shortcut: impl FnOnce() -> Option<KeyPress>,
) -> KeyStep {
    if composing {
        return KeyStep::Pass;
    }
    let handled = handler
        .as_ref()
        .map_or(Ok(false), |press| runtime.key(press));
    let result = handled.and_then(|handled| {
        if handled || !shortcuts {
            return Ok(handled);
        }
        if press
            .as_ref()
            .map_or(Ok(false), |press| runtime.shortcut(press))?
        {
            return Ok(true);
        }
        alternate_shortcut().map_or(Ok(false), |press| runtime.shortcut(&press))
    });
    match result {
        Ok(true) => KeyStep::Consumed,
        Ok(false) => KeyStep::Pass,
        Err(error) => KeyStep::Fail(error.to_string()),
    }
}

/// Global shortcuts run on the native host only. The web host evaluates
/// none (decision 0001, D-B; browsers reserve many chords).
const NATIVE_SHORTCUTS: bool = cfg!(not(target_arch = "wasm32"));

/// Map winit modifiers. Command is `meta`, Option is `alt`.
pub(crate) fn from_winit_mods(state: ModifiersState) -> Modifiers {
    Modifiers {
        shift: state.shift_key(),
        control: state.control_key(),
        alt: state.alt_key(),
        meta: state.super_key(),
    }
}

/// Map a winit logical key. Keys with no Surface name return `None` and
/// skip the handler.
pub(crate) fn from_winit(key: &WinitKey) -> Option<Key> {
    match key {
        WinitKey::Named(named) => from_named(*named),
        WinitKey::Character(text) => Some(Key::Character(text.to_string())),
        _ => None,
    }
}

fn from_named(key: NamedKey) -> Option<Key> {
    Some(match key {
        NamedKey::Enter => Key::Enter,
        NamedKey::Escape => Key::Escape,
        NamedKey::Tab => Key::Tab,
        NamedKey::Backspace => Key::Backspace,
        NamedKey::Delete => Key::Delete,
        NamedKey::ArrowUp => Key::ArrowUp,
        NamedKey::ArrowDown => Key::ArrowDown,
        NamedKey::ArrowLeft => Key::ArrowLeft,
        NamedKey::ArrowRight => Key::ArrowRight,
        NamedKey::Home => Key::Home,
        NamedKey::End => Key::End,
        NamedKey::PageUp => Key::PageUp,
        NamedKey::PageDown => Key::PageDown,
        NamedKey::Space => Key::Space,
        NamedKey::Insert => Key::Insert,
        NamedKey::F1 => Key::F1,
        NamedKey::F2 => Key::F2,
        NamedKey::F3 => Key::F3,
        NamedKey::F4 => Key::F4,
        NamedKey::F5 => Key::F5,
        NamedKey::F6 => Key::F6,
        NamedKey::F7 => Key::F7,
        NamedKey::F8 => Key::F8,
        NamedKey::F9 => Key::F9,
        NamedKey::F10 => Key::F10,
        NamedKey::F11 => Key::F11,
        NamedKey::F12 => Key::F12,
        _ => return None,
    })
}

/// Map a DOM `KeyboardEvent.key`.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn from_dom(key: &str) -> Option<Key> {
    Some(match key {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Tab" => Key::Tab,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "ArrowUp" => Key::ArrowUp,
        "ArrowDown" => Key::ArrowDown,
        "ArrowLeft" => Key::ArrowLeft,
        "ArrowRight" => Key::ArrowRight,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        " " => Key::Space,
        "Insert" => Key::Insert,
        "F1" => Key::F1,
        "F2" => Key::F2,
        "F3" => Key::F3,
        "F4" => Key::F4,
        "F5" => Key::F5,
        "F6" => Key::F6,
        "F7" => Key::F7,
        "F8" => Key::F8,
        "F9" => Key::F9,
        "F10" => Key::F10,
        "F11" => Key::F11,
        "F12" => Key::F12,
        // Named keys are longer than one character: "Shift", "Process".
        text if text.chars().count() == 1 => Key::Character(text.to_owned()),
        _ => return None,
    })
}

/// F1 to F12. A browser has its own action for some of them.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn is_function_key(key: &Key) -> bool {
    matches!(
        key,
        Key::F1
            | Key::F2
            | Key::F3
            | Key::F4
            | Key::F5
            | Key::F6
            | Key::F7
            | Key::F8
            | Key::F9
            | Key::F10
            | Key::F11
            | Key::F12
    )
}

/// What the web host does with a function key, during the DOM keydown.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct FunctionKeyStep {
    /// The app's handler took the key.
    pub consumed: bool,
    /// Cancel the browser's own action.
    pub prevent_default: bool,
    /// Keep the event from later listeners. winit blocks every default of
    /// a canvas that fills its page, so it must not see a function key there.
    /// In a page that other code owns, a key the app did not take still
    /// reaches the page.
    pub stop: bool,
    pub error: Option<String>,
}

/// `None` when `key` is not a function key. The listener then does nothing.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn web_function_key<A: Application>(
    runtime: &mut Runtime<A>,
    key: &str,
    composing: bool,
    mods: Modifiers,
    repeat: bool,
    embedded: bool,
) -> Option<FunctionKeyStep> {
    let key = from_dom(key).filter(is_function_key)?;
    let press = KeyPress::new(key, mods).with_repeat(repeat);
    let step = route_key(runtime, Some(press), composing, false, || None);
    let consumed = step == KeyStep::Consumed;
    Some(FunctionKeyStep {
        consumed,
        prevent_default: consumed,
        stop: consumed || !embedded,
        error: match step {
            KeyStep::Fail(error) => Some(error),
            _ => None,
        },
    })
}

/// True when a DOM keydown belongs to an IME composition. Safari sends the
/// Enter that commits a candidate after `compositionend`, with
/// `isComposing` false and `keyCode` 229, so the code is checked too.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn dom_composing(is_composing: bool, key_code: u32, host_composing: bool) -> bool {
    is_composing || key_code == 229 || host_composing
}

/// The native field's own handling of a key press: what the host did
/// before #103, unchanged.
#[derive(Debug)]
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) enum FieldAction {
    Dispatch(Event),
    /// Copy, cut or paste: `"c"`, `"x"` or `"v"`.
    Clipboard(String),
    Nothing,
}

/// `command` is Control or Command, the shortcut modifier.
pub(crate) fn field_action(
    key: &WinitKey,
    text: Option<&str>,
    mods: Modifiers,
    input: Option<&InputSnapshot>,
) -> FieldAction {
    let shift = mods.shift;
    let command = mods.control || mods.meta;
    if command {
        if let WinitKey::Character(key) = key {
            let edit = match key.to_lowercase().as_str() {
                "a" => Some(EditKey::SelectAll),
                "z" => Some(if shift { EditKey::Redo } else { EditKey::Undo }),
                "y" => Some(EditKey::Redo),
                _ => None,
            };
            if let Some(key) = edit {
                return FieldAction::Dispatch(Event::Edit {
                    key,
                    extend: false,
                    by_word: false,
                });
            }
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(key.to_lowercase().as_str(), "c" | "x" | "v") {
                return FieldAction::Clipboard(key.to_lowercase());
            }
        }
    }
    let edit = match key {
        WinitKey::Named(NamedKey::ArrowLeft) => Some(EditKey::Left),
        WinitKey::Named(NamedKey::ArrowRight) => Some(EditKey::Right),
        WinitKey::Named(NamedKey::ArrowUp) => Some(EditKey::Up),
        WinitKey::Named(NamedKey::ArrowDown) => Some(EditKey::Down),
        WinitKey::Named(NamedKey::Home) => Some(EditKey::Home),
        WinitKey::Named(NamedKey::End) => Some(EditKey::End),
        WinitKey::Named(NamedKey::PageUp) => Some(EditKey::PageUp),
        WinitKey::Named(NamedKey::PageDown) => Some(EditKey::PageDown),
        WinitKey::Named(NamedKey::Backspace) => Some(EditKey::Backspace),
        WinitKey::Named(NamedKey::Delete) => Some(EditKey::Delete),
        _ => None,
    };
    if let Some(key) = edit {
        return FieldAction::Dispatch(Event::Edit {
            key,
            extend: shift,
            by_word: command,
        });
    }
    let event = match key {
        WinitKey::Named(NamedKey::Tab) => Some(Event::FocusNext { reverse: shift }),
        WinitKey::Named(NamedKey::Enter) if input.is_some_and(|i| i.multiline) => {
            Some(Event::Text("\n".to_owned()))
        }
        WinitKey::Named(NamedKey::Enter) => Some(Event::Activate),
        WinitKey::Named(NamedKey::Escape) => Some(Event::Cancel),
        WinitKey::Named(NamedKey::Space) if input.is_none() => Some(Event::Activate),
        _ if !command => text.map(|text| Event::Text(text.to_owned())),
        _ => None,
    };
    event.map_or(FieldAction::Nothing, FieldAction::Dispatch)
}

/// What the native host does with one key press. `key_input` only applies it.
#[derive(Debug)]
pub(crate) enum NativeStep {
    /// The focused field is composing. The IME owns the key.
    Ignore,
    /// The app's handler consumed the press: redraw and sync the IME area.
    Consumed,
    /// The field's own handling, as without a handler.
    Field(FieldAction),
    Fail(String),
}

/// The native host's whole key decision (#103): the composition check, the
/// app's handler, then the field.
///
/// `option_meta` is true when the host treats macOS Option as Meta. The key
/// then already is the one without Option, and Option types nothing.
pub(crate) fn native_key<A: Application>(
    runtime: &mut Runtime<A>,
    key: &WinitKey,
    text: Option<&str>,
    mods: Modifiers,
    repeat: bool,
    option_meta: bool,
    shortcut_character: impl FnOnce() -> Option<Key>,
) -> NativeStep {
    let input = runtime.input_snapshot();
    if input.as_ref().is_some_and(|i| i.composing) {
        return NativeStep::Ignore;
    }
    let press = from_winit(key).map(|k| KeyPress::new(k, mods).with_repeat(repeat));
    // Keep the logical key for focused controls and text. An input method
    // can replace a chord's ASCII character or leave it unidentified.
    let needs_translation = matches!(key, WinitKey::Unidentified(_))
        || matches!(key, WinitKey::Character(text) if !text.is_ascii());
    let meta_chord = option_meta && mods.alt && !mods.control && !mods.meta;
    // Control with Alt is AltGr on some platforms, so it types.
    let control_chord = mods.control && !mods.alt && !mods.meta;
    let mut lookup = Some(shortcut_character);
    let translated = if needs_translation && (control_chord || meta_chord) {
        lookup.take().and_then(|lookup| lookup())
    } else {
        None
    };
    // In place of the logical key, the app handler gets only one printable
    // ASCII character: a terminal also uses Control+[ and Meta+digit.
    let ascii = translated.clone().filter(|key| {
        matches!(key, Key::Character(c)
            if c.len() == 1 && c.bytes().all(|b| b.is_ascii_graphic()))
    });
    let handler = match ascii {
        Some(key) => Some(KeyPress::new(key, mods).with_repeat(repeat)),
        None => press.clone(),
    };
    let alternate_shortcut = || {
        let command = (mods.control || mods.meta) && !mods.alt;
        if needs_translation && (command || meta_chord) {
            match lookup {
                Some(lookup) => lookup(),
                None => translated,
            }
            .map(|key| KeyPress::new(key, mods).with_repeat(repeat))
        } else {
            None
        }
    };
    match route_presses(
        runtime,
        handler,
        press,
        false,
        NATIVE_SHORTCUTS,
        alternate_shortcut,
    ) {
        KeyStep::Consumed => return NativeStep::Consumed,
        KeyStep::Fail(error) => return NativeStep::Fail(error),
        KeyStep::Pass => {}
    }
    NativeStep::Field(match field_action(key, text, mods, input.as_ref()) {
        // Meta chords do not type. Enter keeps its newline.
        FieldAction::Dispatch(Event::Text(_))
            if meta_chord && !matches!(key, WinitKey::Named(NamedKey::Enter)) =>
        {
            FieldAction::Nothing
        }
        action => action,
    })
}

/// What the web textarea's `keydown` listener does. The listener only
/// applies it, in this order: `preventDefault`, dispatch, value sync.
#[derive(Debug, Default)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) struct WebStep {
    pub prevent_default: bool,
    pub dispatch: Option<Event>,
    /// Write the runtime value and selection back to the textarea.
    pub sync: bool,
    pub error: Option<String>,
}

/// The web host's whole keydown decision (#103). `key` is
/// `KeyboardEvent.key`. `bridge_composing` is the bridge's own composition
/// flag. A passed key keeps the browser default unless the field maps it,
/// so Shift+Enter in a multiline field inserts the newline in the browser.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn web_key<A: Application>(
    runtime: &mut Runtime<A>,
    key: &str,
    key_code: u32,
    is_composing: bool,
    bridge_composing: bool,
    mods: Modifiers,
    repeat: bool,
) -> WebStep {
    if is_composing || bridge_composing {
        return WebStep::default();
    }
    let press = from_dom(key).map(|k| KeyPress::new(k, mods).with_repeat(repeat));
    let ime = dom_composing(is_composing, key_code, bridge_composing);
    match route_key(runtime, press, ime, false, || None) {
        KeyStep::Consumed => {
            return WebStep {
                prevent_default: true,
                sync: true,
                ..WebStep::default()
            }
        }
        KeyStep::Fail(error) => {
            return WebStep {
                error: Some(error),
                ..WebStep::default()
            }
        }
        KeyStep::Pass => {}
    }
    if (mods.meta || mods.control) && matches!(key.to_lowercase().as_str(), "z" | "y") {
        let redo = mods.shift || key.eq_ignore_ascii_case("y");
        return WebStep {
            prevent_default: true,
            dispatch: Some(Event::Edit {
                key: if redo { EditKey::Redo } else { EditKey::Undo },
                extend: false,
                by_word: false,
            }),
            sync: true,
            error: None,
        };
    }
    if !ime && !mods.meta && !mods.control && !mods.alt && runtime.focused_uses_multiline_viewport()
    {
        let edit = match key {
            "ArrowUp" => Some(EditKey::Up),
            "ArrowDown" => Some(EditKey::Down),
            "Home" => Some(EditKey::Home),
            "End" => Some(EditKey::End),
            "PageUp" => Some(EditKey::PageUp),
            "PageDown" => Some(EditKey::PageDown),
            _ => None,
        };
        if let Some(edit) = edit {
            return WebStep {
                prevent_default: true,
                dispatch: Some(Event::Edit {
                    key: edit,
                    extend: mods.shift,
                    by_word: false,
                }),
                sync: true,
                error: None,
            };
        }
    }
    let dispatch = match key {
        "Tab" => Some(Event::FocusNext {
            reverse: mods.shift,
        }),
        "Escape" => Some(Event::Cancel),
        "Enter" if runtime.input_snapshot().is_some_and(|s| !s.multiline) => Some(Event::Activate),
        _ => None,
    };
    WebStep {
        prevent_default: dispatch.is_some(),
        dispatch,
        sync: false,
        error: None,
    }
}

/// What an embedded web host does with Tab. The app's key handler runs first.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Debug, PartialEq)]
pub(crate) enum TabStep {
    Consumed,
    /// Move to the next control of the app.
    Move,
    /// Give the focus back to the page.
    Leave,
    Fail(String),
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn embedded_tab<A: Application>(
    runtime: &mut Runtime<A>,
    reverse: bool,
    repeat: bool,
) -> TabStep {
    let mods = Modifiers {
        shift: reverse,
        ..Modifiers::default()
    };
    let press = KeyPress::new(Key::Tab, mods).with_repeat(repeat);
    match route_key(runtime, Some(press), false, false, || None) {
        KeyStep::Consumed => TabStep::Consumed,
        KeyStep::Fail(error) => TabStep::Fail(error),
        KeyStep::Pass if runtime.tab_leaves(reverse) => TabStep::Leave,
        KeyStep::Pass => TabStep::Move,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ime_session::ImeSession;
    use std::{cell::Cell, rc::Rc};
    use surface::{Node, Role};
    use surface_app::{ImeEvent, TextAction, TextOptions, View};
    use winit::event::Ime;
    use winit::keyboard::NativeKey;

    #[derive(Clone)]
    enum Msg {
        Text(String),
        Send,
    }
    #[derive(Default)]
    struct App {
        draft: String,
        multiline: bool,
        visual_viewport: bool,
        handler: bool,
        edits: u32,
        sent: u32,
        calls: Rc<Cell<u32>>,
    }
    impl Application for App {
        type Message = Msg;
        fn update(&mut self, message: Msg) {
            match message {
                Msg::Text(text) => {
                    self.draft = text;
                    self.edits += 1;
                }
                Msg::Send => self.sent += 1,
            }
        }
        fn view(&self) -> View<Msg> {
            let field = View::new(
                Node::new(Role::TextInput, "Message")
                    .id("chat")
                    .text(&self.draft),
            )
            .text_options(TextOptions {
                multiline: self.multiline,
                ..TextOptions::default()
            })
            .on_input(Msg::Text);
            let field = if self.visual_viewport {
                field.multiline_text_viewport_from("viewport", surface::TextAlignment::Left)
            } else {
                field
            };
            if !self.handler {
                return field;
            }
            let calls = self.calls.clone();
            field.on_key(move |press| {
                calls.set(calls.get() + 1);
                (press.text_action() == Some(TextAction::Submit)).then_some(Msg::Send)
            })
        }
    }
    fn runtime(multiline: bool, handler: bool) -> Runtime<App> {
        let mut rt = Runtime::new(App {
            multiline,
            handler,
            ..App::default()
        })
        .unwrap();
        rt.activate("chat").unwrap();
        rt.dispatch(Event::Text("hi".into())).unwrap();
        rt
    }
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
    const ENTER: WinitKey = WinitKey::Named(NamedKey::Enter);

    #[test]
    fn web_visual_line_keys_opt_in_and_sync_the_editor_selection() {
        let mut rt = Runtime::new(App {
            multiline: true,
            visual_viewport: true,
            ..App::default()
        })
        .unwrap();
        rt.activate("chat").unwrap();
        for (key, expected) in [
            ("ArrowUp", EditKey::Up),
            ("ArrowDown", EditKey::Down),
            ("Home", EditKey::Home),
            ("End", EditKey::End),
            ("PageUp", EditKey::PageUp),
            ("PageDown", EditKey::PageDown),
        ] {
            let step = web_key(&mut rt, key, 0, false, false, SHIFT, false);
            assert!(step.prevent_default && step.sync && step.error.is_none());
            assert!(matches!(
                step.dispatch,
                Some(Event::Edit { key, extend: true, by_word: false }) if key == expected
            ));
        }
        let enter = web_key(&mut rt, "Enter", 0, false, false, NONE, false);
        assert!(!enter.prevent_default && enter.dispatch.is_none());
        let pending = web_key(&mut rt, "ArrowUp", 229, false, false, NONE, false);
        assert!(!pending.prevent_default && pending.dispatch.is_none());
        let legacy = web_key(
            &mut runtime(true, false),
            "ArrowUp",
            0,
            false,
            false,
            NONE,
            false,
        );
        assert!(!legacy.prevent_default && legacy.dispatch.is_none());
    }

    /// Run `native_key` and apply its step, as `key_input` does.
    fn native_press(
        rt: &mut Runtime<App>,
        key: &WinitKey,
        text: Option<&str>,
        mods: Modifiers,
    ) -> String {
        let step = native_key(rt, key, text, mods, false, false, || None);
        let shown = format!("{step:?}");
        match step {
            NativeStep::Field(FieldAction::Dispatch(event)) => {
                rt.dispatch(event).unwrap();
            }
            NativeStep::Fail(error) => panic!("{error}"),
            _ => {}
        }
        shown
    }
    /// Run `web_key` and apply its step, as the keydown listener does. The
    /// browser default for a passed key is not simulated.
    fn web_press(
        rt: &mut Runtime<App>,
        key: &str,
        key_code: u32,
        ime: bool,
        mods: Modifiers,
    ) -> WebStep {
        let step = web_key(rt, key, key_code, ime, false, mods, false);
        if let Some(event) = step.dispatch.clone() {
            rt.dispatch(event).unwrap();
        }
        assert!(step.error.is_none(), "{:?}", step.error);
        step
    }

    #[test]
    fn native_enter_is_consumed_by_the_handler_and_inserts_no_newline() {
        let mut rt = runtime(true, true);
        assert_eq!(native_press(&mut rt, &ENTER, Some("\r"), NONE), "Consumed");
        assert_eq!(rt.app().sent, 1);
        assert_eq!(rt.app().draft, "hi");
    }

    #[test]
    fn native_shift_enter_passes_and_the_field_inserts_a_newline() {
        let mut rt = runtime(true, true);
        native_press(&mut rt, &ENTER, Some("\r"), SHIFT);
        assert_eq!(rt.app().sent, 0);
        assert_eq!(rt.app().draft, "hi\n");
        assert_eq!(rt.app().calls.get(), 1);
    }

    #[test]
    fn native_enter_during_composition_skips_the_handler() {
        let mut rt = runtime(true, true);
        rt.dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
        assert_eq!(native_press(&mut rt, &ENTER, Some("\r"), NONE), "Ignore");
        assert_eq!(rt.app().calls.get(), 0);
        assert_eq!(rt.app().sent, 0);
        assert_eq!(rt.app().draft, "hi", "no newline during composition");
    }

    #[test]
    fn native_ime_session_commits_before_a_separate_enter_and_cancels_without_editing() {
        let mut rt = Runtime::new(App {
            draft: "台灣".into(),
            handler: true,
            ..App::default()
        })
        .unwrap();
        rt.activate("chat").unwrap();
        rt.dispatch(Event::Select {
            anchor: "台".len(),
            cursor: 0,
        })
        .unwrap();

        let mut session = ImeSession::default();
        assert_eq!(
            session.focus(rt.input_snapshot().map(|input| input.id)),
            [true]
        );
        // Match the WindowEvent::Ime branch without creating a native window.
        let mut deliver = |rt: &mut Runtime<App>, event| {
            if let Some(event) = session.event(event) {
                rt.dispatch(event).unwrap();
            }
        };
        let calls = |rt: &Runtime<App>| (rt.app().edits, rt.app().sent, rt.app().calls.get());

        deliver(&mut rt, Ime::Enabled);
        deliver(&mut rt, Ime::Preedit("ㄓㄨㄥ".into(), Some((3, 6))));
        let editor = rt.editor("chat").unwrap();
        assert_eq!(editor.display_value(), "ㄓㄨㄥ灣");
        assert_eq!(editor.display_selection().unwrap().range(), 3..6);
        assert_eq!(rt.app().draft, "台灣");
        assert_eq!(calls(&rt), (0, 0, 0));
        assert_eq!(native_press(&mut rt, &ENTER, Some("\r"), NONE), "Ignore");
        assert_eq!(calls(&rt), (0, 0, 0));
        assert!(rt.input_snapshot().unwrap().composing);

        // Winit's macOS insertText queues an empty preedit before the commit.
        deliver(&mut rt, Ime::Preedit(String::new(), None));
        assert_eq!(calls(&rt), (0, 0, 0));
        deliver(&mut rt, Ime::Commit("中".into()));
        assert_eq!(rt.app().draft, "中灣");
        assert_eq!(calls(&rt), (1, 0, 0));
        assert!(!rt.input_snapshot().unwrap().composing);
        assert_eq!(native_press(&mut rt, &ENTER, Some("\r"), NONE), "Consumed");
        assert_eq!(calls(&rt), (1, 1, 1));

        let selected = rt.input_snapshot().unwrap().selection;
        deliver(&mut rt, Ime::Preedit("ㄅ".into(), None));
        assert!(rt.input_snapshot().unwrap().composing);
        deliver(&mut rt, Ime::Disabled);
        deliver(&mut rt, Ime::Commit("誤".into()));
        let input = rt.input_snapshot().unwrap();
        assert!(!input.composing);
        assert_eq!(input.value, "中灣");
        assert_eq!(input.selection, selected);
        assert_eq!(rt.editor("chat").unwrap().display_value(), "中灣");
        assert_eq!(rt.app().draft, "中灣");
        assert_eq!(calls(&rt), (1, 1, 1));
    }

    #[test]
    fn the_host_composition_flag_alone_skips_the_handler() {
        // The DOM can report a composition that the runtime has not seen
        // yet (Safari's Enter after compositionend). The host flag wins.
        let mut rt = runtime(true, true);
        assert!(!rt.input_snapshot().unwrap().composing);
        assert_eq!(
            route_key(
                &mut rt,
                Some(KeyPress::new(Key::Enter, NONE)),
                true,
                true,
                || None
            ),
            KeyStep::Pass
        );
        assert_eq!(rt.app().calls.get(), 0);
    }

    #[test]
    fn an_unmapped_key_skips_the_handler() {
        let mut rt = runtime(true, true);
        assert_eq!(
            route_key(&mut rt, None, false, true, || None),
            KeyStep::Pass
        );
        assert_eq!(rt.app().calls.get(), 0);
    }

    #[test]
    fn native_with_no_handler_keeps_the_old_field_behavior() {
        let mut rt = runtime(true, false);
        native_press(&mut rt, &ENTER, Some("\r"), NONE);
        assert_eq!(rt.app().draft, "hi\n");
        let mut rt = runtime(false, false);
        native_press(&mut rt, &ENTER, Some("\r"), NONE);
        assert_eq!(rt.app().draft, "hi", "single-line Enter activates");
    }

    #[test]
    fn web_enter_is_consumed_prevents_the_default_and_syncs_the_value() {
        let mut rt = runtime(true, true);
        let step = web_press(&mut rt, "Enter", 13, false, NONE);
        assert!(
            step.prevent_default,
            "the browser must not insert a newline"
        );
        assert!(step.sync);
        assert!(step.dispatch.is_none());
        assert_eq!(rt.app().sent, 1);
        assert_eq!(rt.app().draft, "hi");
    }

    #[test]
    fn web_shift_enter_passes_and_keeps_the_browser_newline() {
        let mut rt = runtime(true, true);
        let step = web_press(&mut rt, "Enter", 13, false, SHIFT);
        assert!(!step.prevent_default, "the browser inserts the newline");
        assert!(step.dispatch.is_none());
        assert_eq!(rt.app().calls.get(), 1, "the handler saw Shift+Enter");
        assert_eq!(rt.app().sent, 0);
    }

    #[test]
    fn web_safari_late_enter_with_key_code_229_skips_the_handler() {
        let mut rt = runtime(true, true);
        let step = web_press(&mut rt, "Enter", 229, false, NONE);
        assert_eq!(rt.app().calls.get(), 0);
        assert_eq!(rt.app().sent, 0);
        assert!(
            !step.prevent_default,
            "the old multiline path: browser default"
        );
        // Single line: the old path activates, as before #103.
        let mut rt = runtime(false, true);
        let step = web_press(&mut rt, "Enter", 229, false, NONE);
        assert_eq!(rt.app().calls.get(), 0);
        assert_eq!(format!("{:?}", step.dispatch), "Some(Activate)");
    }

    #[test]
    fn web_composition_flags_skip_the_handler_and_the_field() {
        let mut rt = runtime(true, true);
        let step = web_press(&mut rt, "Enter", 13, true, NONE);
        assert!(!step.prevent_default && step.dispatch.is_none() && !step.sync);
        let step = web_key(&mut rt, "Enter", 13, false, true, NONE, false);
        assert!(!step.prevent_default && step.dispatch.is_none() && !step.sync);
        assert_eq!(rt.app().calls.get(), 0);
    }

    #[test]
    fn web_with_no_handler_keeps_the_old_keydown_table() {
        let cmd = Modifiers { meta: true, ..NONE };
        let show = |multiline: bool, key: &str, mods: Modifiers| {
            let mut rt = runtime(multiline, false);
            let s = web_key(&mut rt, key, 0, false, false, mods, false);
            format!("{} {:?} {}", s.prevent_default, s.dispatch, s.sync)
        };
        let cases = [
            (show(true, "Enter", NONE), "false None false"),
            (show(true, "Enter", SHIFT), "false None false"),
            (show(false, "Enter", NONE), "true Some(Activate) false"),
            (show(true, "Escape", NONE), "true Some(Cancel) false"),
            (
                show(true, "Tab", SHIFT),
                "true Some(FocusNext { reverse: true }) false",
            ),
            (
                show(true, "z", cmd),
                "true Some(Edit { key: Undo, extend: false, by_word: false }) true",
            ),
            (
                show(true, "Z", Modifiers { shift: true, ..cmd }),
                "true Some(Edit { key: Redo, extend: false, by_word: false }) true",
            ),
            (
                show(
                    true,
                    "y",
                    Modifiers {
                        control: true,
                        ..NONE
                    },
                ),
                "true Some(Edit { key: Redo, extend: false, by_word: false }) true",
            ),
            (show(true, "ArrowUp", NONE), "false None false"),
            (show(true, "a", NONE), "false None false"),
        ];
        for (got, want) in cases {
            assert_eq!(got, want);
        }
    }

    #[test]
    fn field_actions_match_the_pre_103_key_table() {
        let multi = InputSnapshot {
            id: "chat".into(),
            label: "Message".into(),
            value: String::new(),
            selection: surface_app::TextSelection {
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
        let show = |key: WinitKey, text: Option<&str>, mods, input: Option<&InputSnapshot>| {
            format!("{:?}", field_action(&key, text, mods, input))
        };
        let ch = |s: &str| WinitKey::Character(s.into());
        let named = WinitKey::Named;
        let cases = [
            (
                show(ENTER, None, NONE, Some(&multi)),
                r#"Dispatch(Text("\n"))"#,
            ),
            (
                show(ENTER, None, SHIFT, Some(&multi)),
                r#"Dispatch(Text("\n"))"#,
            ),
            (show(ENTER, None, NONE, None), "Dispatch(Activate)"),
            (
                show(named(NamedKey::Escape), None, NONE, Some(&multi)),
                "Dispatch(Cancel)",
            ),
            (
                show(named(NamedKey::Tab), None, SHIFT, None),
                "Dispatch(FocusNext { reverse: true })",
            ),
            (
                show(named(NamedKey::ArrowUp), None, SHIFT, Some(&multi)),
                "Dispatch(Edit { key: Up, extend: true, by_word: false })",
            ),
            (
                show(named(NamedKey::ArrowLeft), None, cmd, Some(&multi)),
                "Dispatch(Edit { key: Left, extend: false, by_word: true })",
            ),
            (
                show(named(NamedKey::Space), Some(" "), NONE, None),
                "Dispatch(Activate)",
            ),
            (
                show(named(NamedKey::Space), Some(" "), NONE, Some(&multi)),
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
            (show(ch("b"), Some("b"), cmd, Some(&multi)), "Nothing"),
            (
                show(
                    ch("é"),
                    Some("é"),
                    Modifiers { alt: true, ..NONE },
                    Some(&multi),
                ),
                r#"Dispatch(Text("é"))"#,
            ),
        ];
        for (got, want) in cases {
            assert_eq!(got, want);
        }
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(show(ch("v"), Some("v"), cmd, None), r#"Clipboard("v")"#);
    }

    #[test]
    fn winit_keys_map_to_surface_keys() {
        assert_eq!(from_winit(&ENTER), Some(Key::Enter));
        assert_eq!(
            from_winit(&WinitKey::Named(NamedKey::Escape)),
            Some(Key::Escape)
        );
        assert_eq!(
            from_winit(&WinitKey::Named(NamedKey::ArrowUp)),
            Some(Key::ArrowUp)
        );
        assert_eq!(
            from_winit(&WinitKey::Named(NamedKey::ArrowDown)),
            Some(Key::ArrowDown)
        );
        assert_eq!(
            from_winit(&WinitKey::Named(NamedKey::Space)),
            Some(Key::Space)
        );
        assert_eq!(
            from_winit(&WinitKey::Character("/".into())),
            Some(Key::Character("/".into()))
        );
        assert_eq!(from_winit(&WinitKey::Named(NamedKey::F13)), None);
        assert_eq!(from_winit(&WinitKey::Named(NamedKey::Shift)), None);
    }

    #[test]
    fn dom_keys_map_to_surface_keys() {
        assert_eq!(from_dom("Enter"), Some(Key::Enter));
        assert_eq!(from_dom("Escape"), Some(Key::Escape));
        assert_eq!(from_dom("ArrowUp"), Some(Key::ArrowUp));
        assert_eq!(from_dom("ArrowDown"), Some(Key::ArrowDown));
        assert_eq!(from_dom(" "), Some(Key::Space));
        assert_eq!(from_dom("a"), Some(Key::Character("a".into())));
        assert_eq!(from_dom("中"), Some(Key::Character("中".into())));
        for other in ["Shift", "Meta", "Process", "Unidentified", "Dead", "F13"] {
            assert_eq!(from_dom(other), None, "{other}");
        }
    }

    #[test]
    fn dom_composition_includes_safaris_late_enter() {
        assert!(!dom_composing(false, 13, false));
        assert!(dom_composing(true, 13, false));
        assert!(dom_composing(false, 13, true));
        assert!(dom_composing(false, 229, false), "Safari: keyCode 229");
    }

    // Shortcuts (#119).
    #[derive(Clone, Debug, PartialEq)]
    enum SMsg {
        Palette,
        PlainK,
        Handled,
    }
    struct SApp {
        log: Vec<SMsg>,
        field: bool,
        /// The text field's `on_key` consumes Cmd+K.
        handler: bool,
    }
    impl Application for SApp {
        type Message = SMsg;
        fn update(&mut self, message: SMsg) {
            self.log.push(message);
        }
        fn shortcuts(&self) -> Vec<surface_app::Shortcut<SMsg>> {
            let k = Key::Character("k".into());
            vec![
                surface_app::Shortcut::new(k.clone(), CMD, SMsg::Palette),
                surface_app::Shortcut::new(k.clone(), CTRL, SMsg::Palette),
                surface_app::Shortcut::new(k, NONE, SMsg::PlainK),
                surface_app::Shortcut::new(Key::Character("ㄋ".into()), CMD, SMsg::Handled),
                surface_app::Shortcut::new(Key::Character("a".into()), CMD, SMsg::Handled),
            ]
        }
        fn view(&self) -> View<SMsg> {
            if self.field {
                let field =
                    View::new(Node::new(Role::TextInput, "F").id("f")).on_input(|_| SMsg::PlainK);
                if self.handler {
                    field.on_key(|p| {
                        (p.modifiers == CMD && matches!(&p.key, Key::Character(k) if k == "k"))
                            .then_some(SMsg::Handled)
                    })
                } else {
                    field
                }
            } else {
                View::new(Node::new(Role::Button, "B").id("f"))
            }
        }
    }
    const CMD: Modifiers = Modifiers { meta: true, ..NONE };
    const CTRL: Modifiers = Modifiers {
        control: true,
        ..NONE
    };
    const K: WinitKey = WinitKey::Character(winit::keyboard::SmolStr::new_inline("k"));
    const ZHUYIN_K: WinitKey = WinitKey::Character(winit::keyboard::SmolStr::new_inline("ㄜ"));
    fn sruntime(field: bool, focus: bool) -> Runtime<SApp> {
        let mut rt = Runtime::new(SApp {
            log: Vec::new(),
            field,
            handler: false,
        })
        .unwrap();
        if focus {
            rt.activate("f").unwrap();
        }
        rt
    }

    #[test]
    fn native_a_consumed_on_key_wins_over_the_shortcut() {
        let mut rt = Runtime::new(SApp {
            log: Vec::new(),
            field: true,
            handler: true,
        })
        .unwrap();
        rt.activate("f").unwrap();
        let step = native_key(&mut rt, &K, Some("k"), CMD, false, false, || None);
        assert!(matches!(step, NativeStep::Consumed), "{step:?}");
        assert_eq!(rt.app().log, [SMsg::Handled]);
    }

    #[test]
    fn native_cmd_k_is_consumed_on_a_button_a_field_and_nothing() {
        for (field, focus) in [(false, true), (true, true), (false, false)] {
            let mut rt = sruntime(field, focus);
            let step = native_key(&mut rt, &K, Some("k"), CMD, false, false, || None);
            assert!(matches!(step, NativeStep::Consumed), "{field} {focus}");
            assert_eq!(rt.app().log, [SMsg::Palette]);
        }
    }

    #[test]
    fn native_plain_k_in_a_field_types_and_sends_no_shortcut() {
        let mut rt = sruntime(true, true);
        let step = native_key(&mut rt, &K, Some("k"), NONE, false, false, || None);
        assert!(
            matches!(step, NativeStep::Field(FieldAction::Dispatch(Event::Text(ref t))) if t == "k"),
            "{step:?}"
        );
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn native_cmd_shift_k_does_not_match_cmd_k() {
        let mut rt = sruntime(false, false);
        let mods = Modifiers { shift: true, ..CMD };
        let step = native_key(&mut rt, &K, Some("K"), mods, false, false, || None);
        assert!(matches!(step, NativeStep::Field(_)), "{step:?}");
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn native_composition_ignores_a_shortcut() {
        let mut rt = sruntime(true, true);
        rt.dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
        let step = native_key(&mut rt, &ZHUYIN_K, Some("ㄜ"), CMD, false, false, || {
            panic!("composition owns the key")
        });
        assert!(matches!(step, NativeStep::Ignore), "{step:?}");
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn native_repeat_is_consumed_without_a_message() {
        let mut rt = sruntime(false, false);
        let step = native_key(&mut rt, &K, Some("k"), CMD, true, false, || None);
        assert!(matches!(step, NativeStep::Consumed), "{step:?}");
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn non_latin_command_and_control_try_the_layout_only_for_shortcuts() {
        for mods in [CMD, CTRL] {
            let mut rt = Runtime::new(SApp {
                log: Vec::new(),
                field: true,
                handler: true,
            })
            .unwrap();
            rt.activate("f").unwrap();
            let step = native_key(&mut rt, &ZHUYIN_K, Some("ㄜ"), mods, false, false, || {
                Some(Key::Character("k".into()))
            });
            assert!(matches!(step, NativeStep::Consumed), "{step:?}");
            assert_eq!(rt.app().log, [SMsg::Palette]);
        }
    }

    #[test]
    fn matching_logical_shortcut_wins_before_the_layout_lookup() {
        let mut rt = sruntime(false, false);
        let logical = WinitKey::Character("ㄋ".into());
        let step = native_key(&mut rt, &logical, Some("ㄋ"), CMD, false, false, || {
            panic!("the logical key already matches")
        });
        assert!(matches!(step, NativeStep::Consumed), "{step:?}");
        assert_eq!(rt.app().log, [SMsg::Handled]);
    }

    #[test]
    fn alternate_shortcuts_keep_exact_modifiers_repeat_and_editor_guards() {
        let mut rt = sruntime(true, true);
        let owned = native_key(&mut rt, &ZHUYIN_K, Some("ㄜ"), CMD, false, false, || {
            Some(Key::Character("a".into()))
        });
        assert!(matches!(owned, NativeStep::Field(_)), "{owned:?}");
        let shifted = Modifiers { shift: true, ..CMD };
        let wrong_shift = native_key(
            &mut rt,
            &ZHUYIN_K,
            Some("ㄜ"),
            shifted,
            false,
            false,
            || Some(Key::Character("K".into())),
        );
        assert!(
            matches!(wrong_shift, NativeStep::Field(_)),
            "{wrong_shift:?}"
        );
        let repeat = native_key(&mut rt, &ZHUYIN_K, Some("ㄜ"), CMD, true, false, || {
            Some(Key::Character("k".into()))
        });
        assert!(matches!(repeat, NativeStep::Consumed), "{repeat:?}");
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn unmodified_non_latin_text_reaches_the_editor_without_a_layout_lookup() {
        let mut rt = sruntime(true, true);
        let step = native_key(&mut rt, &ZHUYIN_K, Some("ㄜ"), NONE, false, false, || {
            panic!("ordinary input uses the logical key")
        });
        assert!(
            matches!(step, NativeStep::Field(FieldAction::Dispatch(Event::Text(ref t))) if t == "ㄜ"),
            "{step:?}"
        );
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn web_cmd_k_sends_nothing_and_keeps_the_browser_default() {
        let mut rt = sruntime(true, true);
        let step = web_key(&mut rt, "k", 75, false, false, CMD, false);
        assert!(!step.prevent_default && step.dispatch.is_none() && step.error.is_none());
        assert!(rt.app().log.is_empty());
    }

    #[test]
    fn web_composition_flags_and_key_code_229_skip_everything() {
        for (is, code, bridge) in [(true, 75, false), (false, 75, true), (false, 229, false)] {
            let mut rt = sruntime(true, true);
            let step = web_key(&mut rt, "k", code, is, bridge, CMD, false);
            assert!(!step.prevent_default && step.dispatch.is_none());
            assert!(rt.app().log.is_empty());
        }
    }

    const FUNCTION_AND_INSERT: [(NamedKey, &str, Key); 13] = [
        (NamedKey::Insert, "Insert", Key::Insert),
        (NamedKey::F1, "F1", Key::F1),
        (NamedKey::F2, "F2", Key::F2),
        (NamedKey::F3, "F3", Key::F3),
        (NamedKey::F4, "F4", Key::F4),
        (NamedKey::F5, "F5", Key::F5),
        (NamedKey::F6, "F6", Key::F6),
        (NamedKey::F7, "F7", Key::F7),
        (NamedKey::F8, "F8", Key::F8),
        (NamedKey::F9, "F9", Key::F9),
        (NamedKey::F10, "F10", Key::F10),
        (NamedKey::F11, "F11", Key::F11),
        (NamedKey::F12, "F12", Key::F12),
    ];

    #[test]
    fn function_keys_and_insert_map_on_both_hosts() {
        for (named, dom, key) in FUNCTION_AND_INSERT {
            assert_eq!(from_winit(&WinitKey::Named(named)), Some(key.clone()));
            assert_eq!(from_dom(dom), Some(key.clone()), "{dom}");
            assert_eq!(is_function_key(&key), key != Key::Insert);
        }
    }

    /// Records every press. Takes F5 only.
    #[derive(Default)]
    struct Recorder {
        seen: Rc<std::cell::RefCell<Vec<KeyPress>>>,
        take_all: bool,
        text: String,
    }
    impl Application for Recorder {
        type Message = Option<String>;
        fn update(&mut self, message: Option<String>) {
            if let Some(text) = message {
                self.text = text;
            }
        }
        fn view(&self) -> View<Option<String>> {
            let seen = self.seen.clone();
            let take_all = self.take_all;
            View::new(Node::new(Role::TextInput, "T").id("t").text(&self.text))
                .on_input(Some)
                .on_key(move |press| {
                    seen.borrow_mut().push(press.clone());
                    (take_all || press.key == Key::F5).then_some(None)
                })
        }
    }
    fn recorder(take_all: bool) -> Runtime<Recorder> {
        let mut rt = Runtime::new(Recorder {
            take_all,
            ..Recorder::default()
        })
        .unwrap();
        rt.activate("t").unwrap();
        rt
    }
    fn seen(rt: &Runtime<Recorder>) -> Vec<KeyPress> {
        rt.app().seen.take()
    }

    #[test]
    fn function_keys_and_insert_reach_the_handler_with_modifiers_and_repeat() {
        let mods = Modifiers {
            shift: true,
            alt: true,
            ..CTRL
        };
        for (named, dom, key) in FUNCTION_AND_INSERT {
            let mut rt = recorder(true);
            let winit = WinitKey::Named(named);
            let step = native_key(&mut rt, &winit, None, mods, true, false, || None);
            assert!(matches!(step, NativeStep::Consumed), "{dom} {step:?}");
            let expected = KeyPress::new(key, mods).with_repeat(true);
            assert_eq!(seen(&rt), std::slice::from_ref(&expected), "{dom}");
            let step = web_key(&mut rt, dom, 0, false, false, mods, true);
            assert!(step.prevent_default, "{dom}");
            assert_eq!(seen(&rt), [expected], "{dom}");
        }
    }

    #[test]
    fn an_untaken_function_key_or_insert_changes_nothing() {
        for (named, dom, key) in FUNCTION_AND_INSERT {
            if key == Key::F5 {
                continue;
            }
            let mut rt = recorder(false);
            let winit = WinitKey::Named(named);
            let step = native_key(&mut rt, &winit, None, NONE, false, false, || None);
            assert!(
                matches!(step, NativeStep::Field(FieldAction::Nothing)),
                "{dom} {step:?}"
            );
            let step = web_key(&mut rt, dom, 0, false, false, NONE, false);
            assert!(!step.prevent_default && step.dispatch.is_none() && !step.sync);
            assert_eq!(seen(&rt).len(), 2, "{dom}");
        }
    }

    #[test]
    fn a_web_function_key_keeps_the_browser_default_unless_taken() {
        for embedded in [false, true] {
            let mut rt = recorder(false);
            let mut step =
                |key: &str| web_function_key(&mut rt, key, false, NONE, false, embedded).unwrap();
            let taken = step("F5");
            assert!(taken.consumed && taken.prevent_default && taken.stop);
            let left = step("F12");
            assert!(!left.consumed && !left.prevent_default);
            assert_eq!(left.stop, !embedded, "winit blocks a full page canvas");
            assert_eq!(seen(&rt).len(), 2);
        }
        let mut rt = recorder(true);
        for other in ["Insert", "a", "Tab", "F13", "Process"] {
            assert_eq!(
                web_function_key(&mut rt, other, false, NONE, false, false),
                None
            );
        }
        let composing = web_function_key(&mut rt, "F7", true, NONE, false, false).unwrap();
        assert!(!composing.consumed && !composing.prevent_default);
        assert!(seen(&rt).is_empty());
    }

    const ALT: Modifiers = Modifiers { alt: true, ..NONE };
    fn latin(c: &str) -> impl FnOnce() -> Option<Key> {
        let key = Key::Character(c.into());
        move || Some(key)
    }

    #[test]
    fn option_as_meta_reaches_the_handler_and_types_nothing() {
        // winit reports Option+b as "b" when the window treats Option as Alt.
        let b = WinitKey::Character("b".into());
        let mut rt = recorder(false);
        let step = native_key(&mut rt, &b, Some("b"), ALT, false, true, || None);
        assert!(
            matches!(step, NativeStep::Field(FieldAction::Nothing)),
            "{step:?}"
        );
        assert_eq!(seen(&rt), [KeyPress::new(Key::Character("b".into()), ALT)]);
        let space = WinitKey::Named(NamedKey::Space);
        let step = native_key(&mut rt, &space, Some(" "), ALT, false, true, || None);
        assert!(matches!(step, NativeStep::Field(FieldAction::Nothing)));
        // Enter keeps the field behavior.
        let step = native_key(&mut rt, &ENTER, Some("\r"), ALT, false, true, || None);
        assert!(matches!(step, NativeStep::Field(FieldAction::Dispatch(_))));
    }

    #[test]
    fn without_option_as_meta_option_types_as_before() {
        let integral = WinitKey::Character("∫".into());
        let mut rt = recorder(false);
        let step = native_key(&mut rt, &integral, Some("∫"), ALT, false, false, || {
            panic!("Option text needs no layout lookup")
        });
        assert!(
            matches!(step, NativeStep::Field(FieldAction::Dispatch(Event::Text(ref t))) if t == "∫"),
            "{step:?}"
        );
        assert_eq!(seen(&rt), [KeyPress::new(Key::Character("∫".into()), ALT)]);
    }

    #[test]
    fn control_letter_under_a_non_latin_source_reaches_the_handler_once_as_latin() {
        for mods in [
            CTRL,
            Modifiers {
                shift: true,
                ..CTRL
            },
        ] {
            for logical in [ZHUYIN_K, WinitKey::Unidentified(NativeKey::Unidentified)] {
                let mut rt = recorder(false);
                let step = native_key(&mut rt, &logical, None, mods, true, false, latin("c"));
                assert!(matches!(step, NativeStep::Field(FieldAction::Nothing)));
                let expected = KeyPress::new(Key::Character("c".into()), mods).with_repeat(true);
                assert_eq!(seen(&rt), [expected], "{mods:?} {logical:?}");
            }
        }
        let mut rt = recorder(false);
        native_key(&mut rt, &ZHUYIN_K, None, ALT, false, true, latin("b"));
        assert_eq!(seen(&rt), [KeyPress::new(Key::Character("b".into()), ALT)]);
    }

    #[test]
    fn punctuation_and_digit_chords_under_a_non_latin_source_reach_the_handler_as_ascii() {
        for (mods, option_meta, characters) in [
            (CTRL, false, ["[", "\\", "]", "/"].as_slice()),
            (ALT, true, ["1", "."].as_slice()),
        ] {
            for character in characters {
                let mut rt = recorder(false);
                let lookup = latin(character);
                let step = native_key(&mut rt, &ZHUYIN_K, None, mods, false, option_meta, lookup);
                assert!(matches!(step, NativeStep::Field(FieldAction::Nothing)));
                let key = Key::Character((*character).into());
                assert_eq!(seen(&rt), [KeyPress::new(key, mods)], "{character}");
            }
        }
    }

    #[test]
    fn other_chords_keep_the_logical_key() {
        let logical = |rt: &Runtime<Recorder>| {
            let presses = seen(rt);
            assert_eq!(presses.len(), 1);
            presses[0].key.clone()
        };
        let zhuyin = Key::Character("ㄜ".into());
        let altgr = Modifiers { alt: true, ..CTRL };
        for mods in [
            NONE,
            SHIFT,
            ALT,
            CMD,
            altgr,
            Modifiers { meta: true, ..CTRL },
        ] {
            let mut rt = recorder(false);
            native_key(&mut rt, &ZHUYIN_K, None, mods, false, false, latin("c"));
            assert_eq!(logical(&rt), zhuyin, "{mods:?}");
        }
        // AltGr with Option as Meta on, as far as the decision goes.
        let mut rt = recorder(false);
        native_key(&mut rt, &ZHUYIN_K, None, altgr, false, true, latin("c"));
        assert_eq!(logical(&rt), zhuyin);
        // A Latin layout keeps its own letters, such as "a" on AZERTY.
        let mut rt = recorder(false);
        let a = WinitKey::Character("a".into());
        native_key(&mut rt, &a, Some("a"), CTRL, false, false, || {
            panic!("an ASCII key needs no layout lookup")
        });
        assert_eq!(logical(&rt), Key::Character("a".into()));
        let bracket = WinitKey::Character("[".into());
        native_key(&mut rt, &bracket, Some("["), CTRL, false, false, || {
            panic!("an ASCII key needs no layout lookup")
        });
        assert_eq!(logical(&rt), Key::Character("[".into()));
        // Only one printable ASCII character replaces the key.
        for translated in ["ş", "ab", " "] {
            let mut rt = recorder(false);
            native_key(
                &mut rt,
                &ZHUYIN_K,
                None,
                CTRL,
                false,
                false,
                latin(translated),
            );
            assert_eq!(logical(&rt), zhuyin, "{translated}");
        }
        // A composition owns the key.
        let mut rt = recorder(true);
        rt.dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
        let step = native_key(&mut rt, &ZHUYIN_K, None, CTRL, false, false, || {
            panic!("composition owns the key")
        });
        assert!(matches!(step, NativeStep::Ignore));
        assert!(seen(&rt).is_empty());
    }

    #[test]
    fn a_control_shortcut_matches_as_before_when_the_handler_leaves_the_key() {
        let mut rt = sruntime(false, false);
        let step = native_key(&mut rt, &ZHUYIN_K, None, CTRL, false, false, latin("k"));
        assert!(matches!(step, NativeStep::Consumed), "{step:?}");
        assert_eq!(rt.app().log, [SMsg::Palette]);
    }
}

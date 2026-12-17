//! The public key order, as a caller without a window uses it (#103).
use std::{cell::RefCell, rc::Rc};
use surface::{Node, Role};
use surface_app::{
    Application, Event, ImeEvent, Key, KeyOutcome, KeyPress, KeyStroke, Modifiers, Runtime,
    Shortcut, TextOptions, View,
};

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Text(String),
    Handled,
    Palette,
    Zhuyin,
    Close,
    Disable,
}

#[derive(Default)]
struct App {
    text: String,
    /// The focused node's handler takes this key.
    takes: Option<Key>,
    translate_command_keys: bool,
    seen: Rc<RefCell<Vec<KeyPress>>>,
    log: Vec<Msg>,
    read_only: bool,
    disabled: bool,
    modal: bool,
}

const NONE: Modifiers = Modifiers {
    shift: false,
    control: false,
    alt: false,
    meta: false,
};
const CMD: Modifiers = Modifiers { meta: true, ..NONE };
const CTRL: Modifiers = Modifiers {
    control: true,
    ..NONE
};
const ALT: Modifiers = Modifiers { alt: true, ..NONE };

fn character(text: &str) -> Key {
    Key::Character(text.into())
}

impl Application for App {
    type Message = Msg;
    fn update(&mut self, message: Msg) {
        match &message {
            Msg::Text(text) => self.text = text.clone(),
            Msg::Disable => self.disabled = true,
            Msg::Close => self.modal = false,
            _ => {}
        }
        self.log.push(message);
    }
    fn shortcuts(&self) -> Vec<Shortcut<Msg>> {
        vec![
            Shortcut::new(character("k"), CMD, Msg::Palette),
            Shortcut::new(character("k"), CTRL, Msg::Palette),
            Shortcut::new(character("k"), NONE, Msg::Palette),
            Shortcut::new(character("ㄋ"), CMD, Msg::Zhuyin),
        ]
    }
    fn view(&self) -> View<Msg> {
        let seen = self.seen.clone();
        let takes = self.takes.clone();
        let field = View::new(
            Node::new(Role::TextInput, "Field")
                .id("field")
                .text(&self.text)
                .disabled(self.disabled),
        )
        .text_options(TextOptions {
            read_only: self.read_only,
            ..TextOptions::default()
        })
        .on_input(Msg::Text)
        .on_key(move |press| {
            seen.borrow_mut().push(press.clone());
            (takes.as_ref() == Some(&press.key)).then_some(Msg::Handled)
        });
        let field = if self.translate_command_keys {
            field.translate_command_keys()
        } else {
            field
        };
        let root = View::new(Node::new(Role::Window, "Keys"));
        if !self.modal {
            return root.children([field]);
        }
        root.children([View::new(Node::new(Role::Dialog, "Dialog").id("dialog"))
            .modal(Msg::Close)
            .block_application_shortcuts()
            .children([field])])
    }
}

fn focused(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    runtime.activate("field").unwrap();
    runtime
}

fn typed(key: &str) -> KeyStroke {
    KeyStroke::new(Some(character(key)), NONE).with_text(key)
}

fn chord(key: &str, modifiers: Modifiers) -> KeyStroke {
    KeyStroke::new(Some(character(key)), modifiers).with_text(key)
}

/// Route one stroke and apply what is left, as a host without a clipboard.
fn press(runtime: &mut Runtime<App>, stroke: &KeyStroke) -> String {
    press_with(runtime, stroke, None)
}

fn press_with(runtime: &mut Runtime<App>, stroke: &KeyStroke, ascii: Option<&str>) -> String {
    let outcome = runtime.key_stroke(stroke, || ascii.map(character)).unwrap();
    let shown = format!("{outcome:?}");
    if let KeyOutcome::Dispatch(event) = outcome {
        runtime.dispatch(event).unwrap();
    }
    shown
}

fn seen(runtime: &Runtime<App>) -> Vec<KeyPress> {
    runtime.app().seen.take()
}

#[test]
fn a_composition_owns_the_key_before_anything_else() {
    let mut runtime = focused(App {
        takes: Some(Key::Enter),
        ..App::default()
    });
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
    for stroke in [
        KeyStroke::new(Some(Key::Enter), NONE).with_text("\r"),
        chord("k", CMD),
        chord("ㄜ", CTRL),
    ] {
        let outcome = runtime
            .key_stroke(&stroke, || panic!("the composition owns the key"))
            .unwrap();
        assert!(matches!(outcome, KeyOutcome::Composing), "{outcome:?}");
    }
    assert!(seen(&runtime).is_empty());
    assert!(runtime.app().log.is_empty());
}

#[test]
fn the_handler_runs_before_the_shortcut_and_the_field() {
    let mut runtime = focused(App {
        takes: Some(character("k")),
        ..App::default()
    });
    assert_eq!(press(&mut runtime, &chord("k", CMD)), "Consumed");
    assert_eq!(press(&mut runtime, &typed("k")), "Consumed");
    assert_eq!(runtime.app().log, [Msg::Handled, Msg::Handled]);
}

#[test]
fn a_declined_press_goes_on_to_the_shortcut_and_then_the_field() {
    let mut runtime = focused(App::default());
    assert_eq!(press(&mut runtime, &chord("k", CMD)), "Consumed");
    assert_eq!(runtime.app().log, [Msg::Palette]);
    // A text field owns a chord without Control or Command.
    assert_eq!(press(&mut runtime, &typed("k")), r#"Dispatch(Text("k"))"#);
    assert_eq!(runtime.app().text, "k");
    assert_eq!(seen(&runtime).len(), 2, "the handler saw both");
}

#[test]
fn a_press_without_text_types_nothing() {
    let mut runtime = focused(App::default());
    let press_of = KeyPress::new(character("q"), NONE);
    assert_eq!(press(&mut runtime, &press_of.into()), "Unused");
    assert_eq!(runtime.app().text, "");
}

#[test]
fn a_field_leaves_the_clipboard_to_the_host() {
    let mut runtime = focused(App {
        text: "word".into(),
        ..App::default()
    });
    press(&mut runtime, &chord("a", CMD));
    assert_eq!(runtime.selected_text().as_deref(), Some("word"));
    assert_eq!(press(&mut runtime, &chord("c", CMD)), "Copy");
    assert_eq!(press(&mut runtime, &chord("v", CTRL)), "Paste");
    assert_eq!(press(&mut runtime, &chord("x", CMD)), "Cut");
    assert_eq!(runtime.app().text, "word", "the host cuts, not the route");
    runtime.cut_selection().unwrap();
    assert_eq!(runtime.app().text, "");
}

#[test]
fn a_read_only_field_takes_no_edit() {
    let mut runtime = focused(App {
        text: "word".into(),
        read_only: true,
        ..App::default()
    });
    assert_eq!(press(&mut runtime, &typed("q")), r#"Dispatch(Text("q"))"#);
    press(&mut runtime, &KeyStroke::new(Some(Key::Backspace), NONE));
    press(&mut runtime, &chord("a", CMD));
    assert_eq!(press(&mut runtime, &chord("x", CMD)), "Cut");
    runtime.cut_selection().unwrap();
    assert_eq!(runtime.app().text, "word");
}

#[test]
fn a_disabled_field_owns_no_key() {
    let mut runtime = focused(App::default());
    runtime.apply(Msg::Disable).unwrap();
    // No field: a plain shortcut matches and Space activates.
    assert_eq!(press(&mut runtime, &typed("k")), "Consumed");
    let space = KeyStroke::new(Some(Key::Space), NONE).with_text(" ");
    assert_eq!(press(&mut runtime, &space), "Dispatch(Activate)");
    assert_eq!(runtime.app().text, "");
    assert!(seen(&runtime).is_empty(), "its handler does not run");
}

#[test]
fn without_focus_shortcuts_run_and_the_handler_does_not() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    assert_eq!(press(&mut runtime, &typed("k")), "Consumed");
    assert_eq!(runtime.app().log, [Msg::Palette]);
    let tab = KeyStroke::new(Some(Key::Tab), NONE);
    assert_eq!(
        press(&mut runtime, &tab),
        "Dispatch(FocusNext { reverse: false })"
    );
    assert!(seen(&runtime).is_empty());
}

#[test]
fn a_modal_blocks_the_shortcut_and_escape_closes_it() {
    let mut runtime = focused(App {
        modal: true,
        ..App::default()
    });
    assert_eq!(press(&mut runtime, &chord("k", CMD)), "Consumed");
    assert!(runtime.app().log.is_empty());
    let escape = KeyStroke::new(Some(Key::Escape), NONE);
    assert_eq!(press(&mut runtime, &escape), "Dispatch(Cancel)");
    assert_eq!(runtime.app().log, [Msg::Close]);
}

#[test]
fn a_repeated_shortcut_is_consumed_and_sends_nothing() {
    let mut runtime = focused(App::default());
    let repeat = chord("k", CMD).with_repeat(true);
    assert_eq!(press(&mut runtime, &repeat), "Consumed");
    assert!(runtime.app().log.is_empty());
    assert!(seen(&runtime)[0].repeat, "the handler sees the flag");
}

#[test]
fn a_control_chord_of_a_non_latin_source_reaches_the_handler_as_ascii() {
    for logical in [Some(character("ㄜ")), None] {
        let mut runtime = focused(App {
            takes: Some(character("c")),
            ..App::default()
        });
        let stroke = KeyStroke::new(logical, CTRL);
        assert_eq!(press_with(&mut runtime, &stroke, Some("c")), "Consumed");
        assert_eq!(seen(&runtime), [KeyPress::new(character("c"), CTRL)]);
    }
    // Only one printable ASCII character replaces the key.
    let mut runtime = focused(App::default());
    press_with(&mut runtime, &chord("ㄜ", CTRL), Some("ab"));
    assert_eq!(seen(&runtime)[0].key, character("ㄜ"));
}

#[test]
fn a_command_chord_of_a_non_latin_source_matches_the_logical_key_first() {
    let mut runtime = focused(App::default());
    assert_eq!(
        press_with(&mut runtime, &chord("ㄋ", CMD), Some("k")),
        "Consumed"
    );
    assert_eq!(
        press_with(&mut runtime, &chord("ㄜ", CMD), Some("k")),
        "Consumed"
    );
    assert_eq!(runtime.app().log, [Msg::Zhuyin, Msg::Palette]);
    // The handler keeps the logical key for Command.
    let keys: Vec<Key> = seen(&runtime).into_iter().map(|p| p.key).collect();
    assert_eq!(keys, [character("ㄋ"), character("ㄜ")]);
}

#[test]
fn command_translation_is_opt_in_and_reaches_the_focused_handler_once() {
    for (symbol, latin, default) in [("ㄏ", "c", "Copy"), ("ㄒ", "v", "Paste")] {
        for logical in [Some(character(symbol)), None] {
            let stroke = KeyStroke::new(logical, CMD).with_repeat(true);
            let mut runtime = focused(App {
                takes: Some(character(latin)),
                translate_command_keys: true,
                ..App::default()
            });
            assert_eq!(press_with(&mut runtime, &stroke, Some(latin)), "Consumed");
            assert_eq!(
                seen(&runtime),
                [KeyPress::new(character(latin), CMD).with_repeat(true)]
            );
            assert_eq!(runtime.app().log, [Msg::Handled]);

            // Passing the translated key on still gives the field its default.
            let mut runtime = focused(App {
                translate_command_keys: true,
                ..App::default()
            });
            assert_eq!(press_with(&mut runtime, &stroke, Some(latin)), default);
            assert_eq!(seen(&runtime).len(), 1);
        }
    }
}

#[test]
fn command_translation_keeps_shortcut_order_and_ime_ownership() {
    let mut runtime = focused(App {
        translate_command_keys: true,
        ..App::default()
    });
    assert_eq!(
        press_with(&mut runtime, &chord("ㄋ", CMD), Some("k")),
        "Consumed"
    );
    assert_eq!(runtime.app().log, [Msg::Zhuyin]);
    assert_eq!(seen(&runtime), [KeyPress::new(character("k"), CMD)]);
    for invalid in [None, Some("é"), Some("cv"), Some(" ")] {
        press_with(&mut runtime, &chord("ㄏ", CMD), invalid);
        assert_eq!(seen(&runtime), [KeyPress::new(character("ㄏ"), CMD)]);
    }
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄋ".into(),
            selection: None,
        }))
        .unwrap();
    let outcome = runtime
        .key_stroke(&chord("ㄏ", CMD), || panic!("IME owns the key"))
        .unwrap();
    assert!(matches!(outcome, KeyOutcome::Composing));
    assert!(seen(&runtime).is_empty());
}

#[test]
fn opted_in_command_translation_leaves_text_and_mixed_modifiers_alone() {
    let mut runtime = focused(App {
        translate_command_keys: true,
        ..App::default()
    });
    for stroke in [
        typed("ㄏ"),
        chord("c", CMD),
        chord("ㄏ", Modifiers { alt: true, ..CMD }),
    ] {
        runtime
            .key_stroke(&stroke, || panic!("no lookup for {stroke:?}"))
            .unwrap();
        assert_eq!(
            seen(&runtime),
            [KeyPress::new(stroke.key.unwrap(), stroke.modifiers)]
        );
    }
    let mods = Modifiers {
        control: true,
        ..CMD
    };
    press_with(&mut runtime, &chord("ㄏ", mods), Some("c"));
    assert_eq!(seen(&runtime), [KeyPress::new(character("ㄏ"), mods)]);
}

#[test]
fn the_layout_is_looked_up_only_for_a_non_latin_chord() {
    let mut runtime = focused(App::default());
    for stroke in [
        typed("ㄜ"),
        chord("q", CMD),
        chord("q", CTRL),
        chord("ㄜ", ALT),
    ] {
        runtime
            .key_stroke(&stroke, || panic!("no lookup for {stroke:?}"))
            .unwrap();
    }
}

#[test]
fn option_as_meta_types_nothing() {
    let mut runtime = focused(App::default());
    let stroke = chord("b", ALT).with_option_as_meta(true);
    assert_eq!(press(&mut runtime, &stroke), "Unused");
    assert_eq!(
        press(&mut runtime, &chord("∫", ALT)),
        r#"Dispatch(Text("∫"))"#
    );
    let zhuyin = chord("ㄖ", ALT).with_option_as_meta(true);
    press_with(&mut runtime, &zhuyin, Some("b"));
    assert_eq!(seen(&runtime).last().unwrap().key, character("b"));
}

//! App key handlers on Material text fields (part 1 of the key handler work).
//!
//! Every press goes through `Runtime::key_stroke`, the order the hosts use.

use std::num::NonZeroU16;

use surface::{Node, Role, Style};
use surface_app::{
    Application, DisplayContrast, Event, ImeEvent, Key, KeyOutcome, KeyPress, KeyStroke, Modifiers,
    Runtime, TextSelection, View,
};
use surface_material::{
    MultilineTextFieldSize, OutlinedTextFieldOptions, TextFieldAdornments, TextFieldAffix,
    TextFieldAppearance, TextFieldCounterOptions, TextFieldEditability, TextFieldTrailingAction,
    Theme, VectorIcon,
};
use surface_wgpu::TextSystem;

const ID: &str = "folder";
const AFTER: &str = "after";
const VALUE: &str = "src/專案👨‍👩‍👧";

/// Which keys the app handler takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Handler {
    /// The field has no key handler.
    Absent,
    /// The handler sees every press and takes none.
    Passes,
    /// The handler takes every press.
    Takes,
}

#[derive(Clone)]
enum Message {
    Edit(String),
    Submit,
    Key(KeyPress),
    SetEditability(TextFieldEditability),
}

struct Form {
    appearance: TextFieldAppearance,
    multiline: bool,
    adorned: bool,
    submits: bool,
    handler: Handler,
    editability: TextFieldEditability,
    value: String,
    keys: Vec<KeyPress>,
    submitted: usize,
}

impl Form {
    fn new(appearance: TextFieldAppearance, multiline: bool, handler: Handler) -> Self {
        Self {
            appearance,
            multiline,
            adorned: false,
            submits: true,
            handler,
            editability: TextFieldEditability::Editable,
            value: VALUE.to_owned(),
            keys: Vec::new(),
            submitted: 0,
        }
    }
}

impl Application for Form {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Edit(value) => self.value = value,
            Message::Submit => self.submitted += 1,
            Message::Key(press) => self.keys.push(press),
            Message::SetEditability(editability) => self.editability = editability,
        }
    }

    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let mut options = OutlinedTextFieldOptions::new(ID, "Folder", &self.value);
        options.editability = self.editability;
        let icon = VectorIcon::new([[4., 4.], [20., 4.], [12., 20.]]).unwrap();
        let adornments = if self.adorned {
            TextFieldAdornments {
                leading_icon: Some(&icon),
                trailing_action: Some(TextFieldTrailingAction {
                    icon: &icon,
                    name: "Browse",
                    disabled: false,
                    on_press: Message::Submit,
                }),
                prefix: Some(TextFieldAffix {
                    visual: "~/",
                    spoken_name: "home",
                }),
                suffix: None,
            }
        } else {
            TextFieldAdornments::default()
        };
        let counter = self.adorned.then_some(TextFieldCounterOptions {
            max_graphemes: 80,
            over_limit_error: "Too long",
            describe: &|count, max| format!("{count} of {max}"),
        });
        let submits = self.submits;
        let on_submit = move || submits.then_some(Message::Submit);
        let size = MultilineTextFieldSize::FixedRows(NonZeroU16::new(3).unwrap());
        let fields = theme.text_fields_for(DisplayContrast::Normal);
        let takes = self.handler == Handler::Takes;
        let handler = move |press: &KeyPress| takes.then(|| Message::Key(press.clone()));
        let field = match (self.handler, self.multiline) {
            (Handler::Absent, false) => fields.single_line(
                self.appearance,
                options,
                adornments,
                counter,
                Message::Edit,
                on_submit,
            ),
            (Handler::Absent, true) => fields.multiline(
                self.appearance,
                options,
                size,
                adornments,
                counter,
                Message::Edit,
            ),
            (_, false) => fields.with_key_handler(handler).single_line(
                self.appearance,
                options,
                adornments,
                counter,
                Message::Edit,
                on_submit,
            ),
            (_, true) => fields.with_key_handler(handler).multiline(
                self.appearance,
                options,
                size,
                adornments,
                counter,
                Message::Edit,
            ),
        };
        View::new(Node::new(Role::Window, "Form").styled(Style::column().padding(12.).gap(8.)))
            .children([
                field.expect("valid Material field"),
                theme.button(AFTER, "Next", Message::Submit),
            ])
    }
}

fn shapes() -> impl Iterator<Item = (TextFieldAppearance, bool, bool)> {
    [TextFieldAppearance::Outlined, TextFieldAppearance::Filled]
        .into_iter()
        .flat_map(|appearance| {
            [false, true].into_iter().flat_map(move |multiline| {
                [false, true]
                    .into_iter()
                    .map(move |adorned| (appearance, multiline, adorned))
            })
        })
}

/// Focus the editor and put the caret two steps before the end.
fn start(form: Form) -> (Runtime<Form>, TextSystem) {
    let mut text = TextSystem::default();
    let mut runtime = Runtime::new(form).unwrap();
    runtime.render_extended(360., 440., &mut text).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some(ID));
    for _ in 0..2 {
        let left = runtime
            .input_snapshot()
            .map(|input| input.selection.cursor)
            .unwrap();
        runtime
            .dispatch(Event::Edit {
                key: surface_app::EditKey::Left,
                extend: false,
                by_word: false,
            })
            .unwrap();
        assert!(runtime.input_snapshot().unwrap().selection.cursor <= left);
    }
    runtime.render_extended(360., 440., &mut text).unwrap();
    (runtime, text)
}

fn state(runtime: &Runtime<Form>) -> (String, Option<String>, Option<TextSelection>) {
    (
        runtime.app().value.clone(),
        runtime.focused().map(str::to_owned),
        runtime.input_snapshot().map(|input| input.selection),
    )
}

/// Route one press as a host does, and run the default action it returns.
fn press(runtime: &mut Runtime<Form>, stroke: &KeyStroke) -> &'static str {
    match runtime.key_stroke(stroke, || None).unwrap() {
        KeyOutcome::Composing => "composing",
        KeyOutcome::Consumed => "consumed",
        KeyOutcome::Dispatch(event) => {
            runtime.dispatch(event).unwrap();
            "dispatched"
        }
        _ => "other",
    }
}

fn strokes() -> Vec<KeyStroke> {
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    let plain = Modifiers::default();
    let key = |key, modifiers| KeyStroke::new(Some(key), modifiers);
    vec![
        key(Key::ArrowUp, plain),
        key(Key::ArrowDown, plain),
        key(Key::Tab, plain),
        key(Key::Tab, shift),
        key(Key::Enter, plain).with_text("\r"),
        key(Key::Escape, plain),
    ]
}

fn enter() -> KeyStroke {
    KeyStroke::new(Some(Key::Enter), Modifiers::default()).with_text("\r")
}

#[test]
fn a_taken_press_reaches_the_app_and_changes_nothing_else() {
    for (appearance, multiline, adorned) in shapes() {
        let mut form = Form::new(appearance, multiline, Handler::Takes);
        form.adorned = adorned;
        let (mut runtime, _) = start(form);
        let before = state(&runtime);
        for stroke in strokes() {
            for repeat in [false, true] {
                let stroke = stroke.clone().with_repeat(repeat);
                let case = (appearance, multiline, adorned, stroke.clone());
                assert_eq!(press(&mut runtime, &stroke), "consumed", "{case:?}");
                assert_eq!(state(&runtime), before, "{case:?}");
                assert_eq!(
                    runtime.app().keys.last(),
                    Some(
                        &KeyPress::new(stroke.key.clone().unwrap(), stroke.modifiers)
                            .with_repeat(repeat)
                    ),
                    "{case:?}"
                );
            }
        }
        assert_eq!(runtime.app().keys.len(), strokes().len() * 2);
        assert_eq!(runtime.app().submitted, 0);
    }
}

#[test]
fn a_passed_press_keeps_the_default_behavior_of_the_field() {
    for (appearance, multiline, adorned) in shapes() {
        for stroke in strokes() {
            for repeat in [false, true] {
                let stroke = stroke.clone().with_repeat(repeat);
                let run = |handler| {
                    let mut form = Form::new(appearance, multiline, handler);
                    form.adorned = adorned;
                    let (mut runtime, _) = start(form);
                    let outcome = press(&mut runtime, &stroke);
                    (outcome, state(&runtime), runtime.app().submitted)
                };
                assert_eq!(
                    run(Handler::Passes),
                    run(Handler::Absent),
                    "{:?}",
                    (appearance, multiline, adorned, stroke.clone())
                );
            }
        }
    }
}

#[test]
fn enter_submits_only_when_the_handler_passes_it() {
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        for (handler, submits, expected) in [
            (Handler::Passes, true, 1),
            (Handler::Passes, false, 0),
            (Handler::Takes, true, 0),
            (Handler::Takes, false, 0),
        ] {
            let mut form = Form::new(appearance, false, handler);
            form.submits = submits;
            let (mut runtime, _) = start(form);
            press(&mut runtime, &enter());
            assert_eq!(runtime.app().submitted, expected, "{handler:?} {submits}");
            assert_eq!(runtime.app().value, VALUE);
        }
    }
}

#[test]
fn a_passed_enter_still_breaks_a_multiline_line() {
    let (mut runtime, _) = start(Form::new(
        TextFieldAppearance::Filled,
        true,
        Handler::Passes,
    ));
    assert_eq!(press(&mut runtime, &enter()), "dispatched");
    assert!(runtime.app().value.contains('\n'));
}

#[test]
fn a_composition_keeps_its_keys_from_the_handler() {
    for (appearance, multiline, adorned) in shapes() {
        let mut form = Form::new(appearance, multiline, Handler::Takes);
        form.adorned = adorned;
        let (mut runtime, _) = start(form);
        runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
        runtime
            .dispatch(Event::Ime(ImeEvent::Preedit {
                text: "ㄓ".into(),
                selection: None,
            }))
            .unwrap();
        for stroke in strokes() {
            assert_eq!(press(&mut runtime, &stroke), "composing");
        }
        assert!(runtime.app().keys.is_empty());
        runtime.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap();
        assert_eq!(press(&mut runtime, &enter()), "consumed");
    }
}

#[test]
fn a_disabled_field_does_not_call_the_handler() {
    for (appearance, multiline, adorned) in shapes() {
        let mut form = Form::new(appearance, multiline, Handler::Takes);
        form.adorned = adorned;
        let (mut runtime, mut text) = start(form);
        // Disable the field while it has focus.
        runtime
            .queue()
            .post(Message::SetEditability(TextFieldEditability::Disabled));
        runtime.flush().unwrap();
        runtime.render_extended(360., 440., &mut text).unwrap();
        for stroke in strokes() {
            press(&mut runtime, &stroke);
        }
        assert!(runtime.app().keys.is_empty());
        assert_eq!(runtime.app().value, VALUE);
    }
}

#[test]
fn a_read_only_field_calls_the_handler_and_never_submits() {
    for (appearance, multiline, adorned) in shapes() {
        for handler in [Handler::Takes, Handler::Passes] {
            let mut form = Form::new(appearance, multiline, handler);
            form.adorned = adorned;
            form.editability = TextFieldEditability::ReadOnly;
            let (mut runtime, _) = start(form);
            press(&mut runtime, &enter());
            let taken = usize::from(handler == Handler::Takes);
            assert_eq!(runtime.app().keys.len(), taken);
            assert_eq!(runtime.app().submitted, 0);
            assert_eq!(runtime.app().value, VALUE);
        }
    }
}

#[test]
fn a_handler_does_not_change_the_dom_layout_or_paint() {
    for (appearance, multiline, adorned) in shapes() {
        let render = |handler| {
            let mut form = Form::new(appearance, multiline, handler);
            form.adorned = adorned;
            let (mut runtime, mut text) = start(form);
            let list = runtime.render_extended(360., 440., &mut text).unwrap();
            (
                format!("{:?}", runtime.dom()),
                format!("{:?}", runtime.computed().unwrap()),
                format!("{:?}", list.ops()),
            )
        };
        assert_eq!(render(Handler::Takes), render(Handler::Absent));
    }
}

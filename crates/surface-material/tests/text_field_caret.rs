//! Caret placement after the app sets a new value on a Material text field
//! (part 2 of issue #394).

use std::num::NonZeroU16;

use surface::{Node, Role, Style};
use surface_app::{
    Application, DisplayContrast, EditKey, Event, Key, KeyOutcome, KeyPress, KeyStroke, Modifiers,
    Runtime, View,
};
use surface_material::{
    MultilineTextFieldSize, OutlinedTextFieldOptions, TextFieldAdornments, TextFieldAppearance,
    Theme,
};
use surface_wgpu::TextSystem;

const ID: &str = "folder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CaretMode {
    Default,
    EndBeforeKeys,
    EndAfterKeys,
    EndWithoutKeys,
}

#[derive(Clone)]
enum Message {
    Edit(String),
    Complete(String),
    Noop,
}

struct Form {
    appearance: TextFieldAppearance,
    multiline: bool,
    mode: CaretMode,
    value: String,
    completion: String,
}

impl Form {
    fn new(appearance: TextFieldAppearance, multiline: bool, mode: CaretMode) -> Self {
        Self {
            appearance,
            multiline,
            mode,
            value: "src/".into(),
            completion: "src/專案👨‍👩‍👧‍👦/完成".into(),
        }
    }
}

impl Application for Form {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Edit(value) => self.value = value,
            Message::Complete(value) => self.value = value,
            Message::Noop => {}
        }
    }

    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let options = OutlinedTextFieldOptions::new(ID, "Folder", &self.value);
        let size = MultilineTextFieldSize::FixedRows(NonZeroU16::new(3).unwrap());
        let fields = theme.text_fields_for(DisplayContrast::Normal);
        let completion = self.completion.clone();
        let handler = move |press: &KeyPress| {
            (press.key == Key::Tab && press.modifiers.is_empty())
                .then(|| Message::Complete(completion.clone()))
        };
        let field = match (self.mode, self.multiline) {
            (CaretMode::Default, false) => fields.with_key_handler(handler).single_line(
                self.appearance,
                options,
                TextFieldAdornments::default(),
                None,
                Message::Edit,
                || None,
            ),
            (CaretMode::Default, true) => fields.with_key_handler(handler).multiline(
                self.appearance,
                options,
                size,
                TextFieldAdornments::default(),
                None,
                Message::Edit,
            ),
            (CaretMode::EndBeforeKeys, false) => fields
                .caret_at_end_on_value_change()
                .with_key_handler(handler)
                .single_line(
                    self.appearance,
                    options,
                    TextFieldAdornments::default(),
                    None,
                    Message::Edit,
                    || None,
                ),
            (CaretMode::EndBeforeKeys, true) => fields
                .caret_at_end_on_value_change()
                .with_key_handler(handler)
                .multiline(
                    self.appearance,
                    options,
                    size,
                    TextFieldAdornments::default(),
                    None,
                    Message::Edit,
                ),
            (CaretMode::EndAfterKeys, false) => fields
                .with_key_handler(handler)
                .caret_at_end_on_value_change()
                .single_line(
                    self.appearance,
                    options,
                    TextFieldAdornments::default(),
                    None,
                    Message::Edit,
                    || None,
                ),
            (CaretMode::EndAfterKeys, true) => fields
                .with_key_handler(handler)
                .caret_at_end_on_value_change()
                .multiline(
                    self.appearance,
                    options,
                    size,
                    TextFieldAdornments::default(),
                    None,
                    Message::Edit,
                ),
            (CaretMode::EndWithoutKeys, false) => {
                fields.caret_at_end_on_value_change().single_line(
                    self.appearance,
                    options,
                    TextFieldAdornments::default(),
                    None,
                    Message::Edit,
                    || None,
                )
            }
            (CaretMode::EndWithoutKeys, true) => fields.caret_at_end_on_value_change().multiline(
                self.appearance,
                options,
                size,
                TextFieldAdornments::default(),
                None,
                Message::Edit,
            ),
        };
        View::new(Node::new(Role::Window, "Form").styled(Style::column().padding(12.).gap(8.)))
            .children([
                field.expect("valid Material field"),
                theme.button("next", "Next", Message::Noop),
            ])
    }
}

fn start(form: Form) -> (Runtime<Form>, TextSystem) {
    let mut text = TextSystem::default();
    let mut runtime = Runtime::new(form).unwrap();
    runtime.render_extended(360., 440., &mut text).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    assert_eq!(runtime.focused(), Some(ID));
    (runtime, text)
}

#[test]
fn completion_with_caret_at_end_places_collapsed_caret_at_end_and_appends_next_char() {
    let completions = [
        (
            "src/crates/surface-material/src",
            "!",
            "src/crates/surface-material/src!",
        ),
        ("src/專案目錄/文件", "字", "src/專案目錄/文件字"),
        ("src/專案👨‍👩‍👧‍👦/🎉", "🚀", "src/專案👨‍👩‍👧‍👦/🎉🚀"),
    ];
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        for multiline in [false, true] {
            for mode in [CaretMode::EndBeforeKeys, CaretMode::EndAfterKeys] {
                for (completed, typed, expected) in completions {
                    let mut form = Form::new(appearance, multiline, mode);
                    form.completion = completed.into();
                    let (mut runtime, mut text) = start(form);

                    // Select part of the initial value so selection is non-empty before completion.
                    runtime
                        .dispatch(Event::Select {
                            anchor: 1,
                            cursor: 4,
                        })
                        .unwrap();

                    let tab = KeyStroke::new(Some(Key::Tab), Modifiers::default());
                    assert!(matches!(
                        runtime.key_stroke(&tab, || None).unwrap(),
                        KeyOutcome::Consumed
                    ));
                    assert_eq!(runtime.focused(), Some(ID));

                    let snap = runtime.input_snapshot().unwrap();
                    assert_eq!(snap.value, completed, "{appearance:?} {multiline} {mode:?}");
                    assert!(snap.selection.is_collapsed());
                    assert_eq!(snap.selection.anchor, completed.len());
                    assert_eq!(snap.selection.cursor, completed.len());

                    // Render and type next character: it lands at the end.
                    runtime.render_extended(360., 440., &mut text).unwrap();
                    runtime.dispatch(Event::Text(typed.into())).unwrap();
                    assert_eq!(runtime.app().value, expected);
                    let snap = runtime.input_snapshot().unwrap();
                    assert_eq!(snap.selection.anchor, expected.len());
                    assert_eq!(snap.selection.cursor, expected.len());
                }
            }
        }
    }
}

#[test]
fn completion_without_key_handler_also_moves_caret_to_end() {
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        for multiline in [false, true] {
            let (mut runtime, _) =
                start(Form::new(appearance, multiline, CaretMode::EndWithoutKeys));
            runtime
                .dispatch(Event::Select {
                    anchor: 0,
                    cursor: 2,
                })
                .unwrap();
            let completed = "目錄/測試👨‍👩‍👧‍👦";
            runtime.queue().post(Message::Complete(completed.into()));
            runtime.flush().unwrap();
            let snap = runtime.input_snapshot().unwrap();
            assert_eq!(snap.value, completed);
            assert!(snap.selection.is_collapsed());
            assert_eq!(snap.selection.cursor, completed.len());
            runtime.dispatch(Event::Text("!".into())).unwrap();
            assert_eq!(runtime.app().value, format!("{completed}!"));
        }
    }
}

#[test]
fn user_mid_string_edit_keeps_caret_when_option_is_enabled() {
    let (mut runtime, _) = start(Form::new(
        TextFieldAppearance::Outlined,
        false,
        CaretMode::EndBeforeKeys,
    ));
    runtime
        .dispatch(Event::Edit {
            key: EditKey::Left,
            extend: false,
            by_word: false,
        })
        .unwrap();
    runtime.dispatch(Event::Text("X".into())).unwrap();
    assert_eq!(runtime.app().value, "srcX/");
    let snap = runtime.input_snapshot().unwrap();
    assert_eq!((snap.selection.anchor, snap.selection.cursor), (4, 4));
}

#[test]
fn without_caret_option_completion_keeps_previous_caret_offset() {
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        for multiline in [false, true] {
            let (mut runtime, _) = start(Form::new(appearance, multiline, CaretMode::Default));
            let before = runtime.input_snapshot().unwrap().selection;
            assert_eq!((before.anchor, before.cursor), (4, 4));

            let tab = KeyStroke::new(Some(Key::Tab), Modifiers::default());
            assert!(matches!(
                runtime.key_stroke(&tab, || None).unwrap(),
                KeyOutcome::Consumed
            ));
            let snap = runtime.input_snapshot().unwrap();
            assert_eq!(snap.value, "src/專案👨‍👩‍👧‍👦/完成");
            assert_eq!((snap.selection.anchor, snap.selection.cursor), (4, 4));
        }
    }
}

#[test]
fn caret_option_does_not_change_dom_layout_or_paint() {
    for appearance in [TextFieldAppearance::Outlined, TextFieldAppearance::Filled] {
        for multiline in [false, true] {
            let render = |mode| {
                let (mut runtime, mut text) = start(Form::new(appearance, multiline, mode));
                let list = runtime.render_extended(360., 440., &mut text).unwrap();
                (
                    format!("{:?}", runtime.dom()),
                    format!("{:?}", runtime.computed().unwrap()),
                    format!("{:?}", list.ops()),
                )
            };
            assert_eq!(render(CaretMode::EndBeforeKeys), render(CaretMode::Default));
            assert_eq!(render(CaretMode::EndAfterKeys), render(CaretMode::Default));
        }
    }
}

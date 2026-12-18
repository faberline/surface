use surface::{
    Color, DisplayList, ExtendedPaintOp, Length, Node, PaintOp, Rect, Role, Style, TextAlignment,
    TextMeasurer,
};
use surface_app::{
    utf16_to_utf8, utf8_to_utf16, Application, EditKey, Event, ImeEvent, Key, KeyPress, Modifiers,
    Runtime, TextEditor, TextOptions, View,
};

#[test]
fn cleared_native_preedit_preserves_a_commit_range_but_does_not_lock_normal_keys() {
    let options = TextOptions::default();
    let mut editor = TextEditor::new("台灣");
    editor.select(0, "台".len());
    editor.ime(
        ImeEvent::Preedit {
            text: "ㄓㄨㄥ".into(),
            selection: None,
        },
        &options,
    );
    editor.ime(
        ImeEvent::Preedit {
            text: String::new(),
            selection: None,
        },
        &options,
    );
    assert!(!editor.is_composing());
    assert!(editor.ime(ImeEvent::Commit("中".into()), &options));
    assert_eq!(editor.value(), "中灣");
    editor.select(editor.value().len(), editor.value().len());
    editor.ime(
        ImeEvent::Preedit {
            text: "ㄅ".into(),
            selection: None,
        },
        &options,
    );
    editor.ime(
        ImeEvent::Preedit {
            text: String::new(),
            selection: None,
        },
        &options,
    );
    assert!(editor.insert("文", &options));
    assert_eq!(editor.value(), "中灣文");
    assert!(editor.key(EditKey::Backspace, false, false, &options));
    assert_eq!(editor.value(), "中灣");
}

#[derive(Default)]
struct App {
    text: String,
    changes: usize,
}
#[derive(Clone)]
enum Message {
    Text(String),
}
impl Application for App {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Text(text) => {
                self.text = text;
                self.changes += 1;
            }
        }
    }
    fn view(&self) -> View<Message> {
        View::new(
            Node::new(Role::TextInput, "姓名")
                .id("name")
                .text(&self.text)
                .styled(Style::default().padding(12.)),
        )
        .on_input(Message::Text)
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}

#[test]
fn stable_editor_read_only_transition_cancels_preedit_before_the_next_key() {
    #[derive(Clone)]
    enum Update {
        ReadOnly,
        Enter,
        Value(String),
    }

    struct Editor {
        value: String,
        read_only: bool,
        enters: usize,
        inputs: usize,
    }

    impl Application for Editor {
        type Message = Update;

        fn update(&mut self, message: Update) {
            match message {
                Update::ReadOnly => self.read_only = true,
                Update::Enter => self.enters += 1,
                Update::Value(value) => {
                    self.value = value;
                    self.inputs += 1;
                }
            }
        }

        fn view(&self) -> View<Update> {
            View::new(Node::new(Role::Window, "")).children([
                View::new(
                    Node::new(Role::TextInput, "Field")
                        .id("field")
                        .text(&self.value),
                )
                .text_options(TextOptions {
                    read_only: self.read_only,
                    ..TextOptions::default()
                })
                .on_input(Update::Value)
                .on_key(|press| (press.key == Key::Enter).then_some(Update::Enter)),
                View::new(Node::new(Role::Button, "Next").id("next"))
                    .protect_composition_on_press(),
            ])
        }
    }

    for clear_native_preedit in [false, true] {
        let initial = "台灣文";
        let mut runtime = Runtime::new(Editor {
            value: initial.into(),
            read_only: false,
            enters: 0,
            inputs: 0,
        })
        .unwrap();
        runtime.activate("field").unwrap();
        runtime.render(240., 160., &mut Metrics).unwrap();
        runtime
            .dispatch(Event::Select {
                anchor: 6,
                cursor: 3,
            })
            .unwrap();
        runtime
            .dispatch(Event::Ime(ImeEvent::Preedit {
                text: "ㄅ".into(),
                selection: Some((3, 3)),
            }))
            .unwrap();
        if clear_native_preedit {
            runtime
                .dispatch(Event::Ime(ImeEvent::Preedit {
                    text: String::new(),
                    selection: None,
                }))
                .unwrap();
        }
        runtime.render(240., 160., &mut Metrics).unwrap();
        let editor = runtime.editor("field").unwrap();
        assert!(editor.composition().is_some());
        assert_eq!(editor.is_composing(), !clear_native_preedit);
        let selection = editor.selection().clone();
        let id = runtime.dom().by_id("field").unwrap();

        runtime.apply(Update::ReadOnly).unwrap();
        let editor = runtime.editor("field").unwrap();
        assert!(!editor.is_composing() && editor.composition().is_none());
        assert_eq!(editor.value(), initial);
        assert_eq!(editor.selection(), &selection);
        assert_eq!(runtime.dom().by_id("field"), Some(id));
        assert_eq!(runtime.focused(), Some("field"));
        assert!(runtime.input_snapshot().unwrap().read_only);
        assert!(
            runtime.input_snapshot().unwrap().caret.is_none(),
            "stale preedit caret was invalidated"
        );
        assert_eq!(runtime.app().inputs, 0);

        // The exact next key works without waiting for a stale IME event.
        assert!(runtime
            .key(&KeyPress::new(Key::Enter, Modifiers::default()))
            .unwrap());
        assert_eq!(runtime.app().enters, 1);
        runtime
            .dispatch(Event::ImeFor {
                id: "field".into(),
                event: ImeEvent::Commit("誤".into()),
            })
            .unwrap();
        assert_eq!(runtime.editor("field").unwrap().value(), initial);
        assert_eq!(runtime.editor("field").unwrap().selection(), &selection);
        assert_eq!(runtime.app().inputs, 0);
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_eq!(runtime.focused(), Some("next"));
    }
}

#[test]
fn placeholder_only_paints_and_yields_to_both_native_composition_routes() {
    const HINT: &str = "搜尋文件";
    const HINT_COLOR: Color = Color::rgb(90, 78, 87);
    const INK: Color = Color::rgb(14, 17, 23);

    #[derive(Default)]
    struct Editor {
        value: String,
        hint: bool,
        multiline: bool,
    }
    impl Application for Editor {
        type Message = String;
        fn update(&mut self, value: String) {
            self.value = value;
        }
        fn view(&self) -> View<String> {
            let field = View::new(
                Node::new(Role::TextInput, "Accessible search field")
                    .id("field")
                    .text(&self.value)
                    .styled(
                        Style::column()
                            .height(Length::Px(48.))
                            .line_height(24.)
                            .foreground(INK),
                    ),
            )
            .center_single_line_text()
            .text_options(TextOptions {
                multiline: self.multiline,
                ..TextOptions::default()
            })
            .on_input(|value| value);
            let field = if self.hint {
                field.text_input_placeholder(HINT, HINT_COLOR)
            } else {
                field
            };
            View::new(Node::new(Role::Group, "Root")).children([field])
        }
    }

    fn run(list: &DisplayList) -> (&str, Color) {
        list.ops
            .iter()
            .find_map(|op| match op {
                PaintOp::StyledText {
                    text,
                    color,
                    editable: true,
                    ..
                } => Some((text.as_str(), *color)),
                _ => None,
            })
            .unwrap()
    }
    fn render(runtime: &mut Runtime<Editor>) -> DisplayList {
        runtime.render(200., 84., &mut Metrics).unwrap()
    }

    let mut runtime = Runtime::new(Editor {
        hint: true,
        ..Editor::default()
    })
    .unwrap();
    let mut legacy = Runtime::new(Editor::default()).unwrap();
    for app in [&mut runtime, &mut legacy] {
        app.activate("field").unwrap();
    }
    let paint = render(&mut runtime);
    assert_eq!(run(&paint), (HINT, HINT_COLOR));
    assert_eq!(run(&render(&mut legacy)), ("", INK));
    assert_eq!(runtime.export_dom().unwrap(), legacy.export_dom().unwrap());
    let field = runtime.dom().by_id("field").unwrap();
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(
        frame.node(field).unwrap().node.name(),
        "Accessible search field"
    );
    assert_eq!(frame.node(field).unwrap().node.text_value(), Some(""));
    let caret = runtime.input_snapshot().unwrap().caret.unwrap();
    assert_eq!(Some(caret), legacy.input_snapshot().unwrap().caret);
    assert!(paint.ops.iter().any(
        |op| matches!(op, PaintOp::Quad { rect, color, .. } if *rect == caret && *color == INK)
    ));
    let extended = runtime.render_extended(200., 84., &mut Metrics).unwrap();
    assert!(extended.ops().iter().any(
        |op| matches!(op, ExtendedPaintOp::Legacy(PaintOp::StyledText {
        text, color, ..
    }) if text == HINT && *color == HINT_COLOR)
    ));

    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    assert_eq!(run(&render(&mut runtime)).0, "");
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄕ".into(),
            selection: None,
        }))
        .unwrap();
    assert_eq!(run(&render(&mut runtime)), ("ㄕ", INK));
    assert!(runtime.app().value.is_empty());
    assert_eq!(runtime.snapshot().text_inputs["field"].display_value, "ㄕ");
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: String::new(),
            selection: None,
        }))
        .unwrap();
    assert!(!runtime.input_snapshot().unwrap().composing);
    assert!(runtime.editor("field").unwrap().composition().is_some());
    assert_eq!(run(&render(&mut runtime)), (HINT, HINT_COLOR));
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("設".into())))
        .unwrap();
    assert_eq!(run(&render(&mut runtime)), ("設", INK));
    assert_eq!(runtime.app().value, "設");
    runtime
        .dispatch(Event::InputValue {
            value: String::new(),
            anchor: 0,
            cursor: 0,
        })
        .unwrap();
    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap();
    assert_eq!(run(&render(&mut runtime)), (HINT, HINT_COLOR));
    assert!(runtime.app().value.is_empty());

    let mut multiline = Runtime::new(Editor {
        value: "value\n".repeat(16),
        hint: true,
        multiline: true,
    })
    .unwrap();
    multiline.activate("field").unwrap();
    assert!(render(&mut multiline).ops.iter().any(|op| matches!(op,
        PaintOp::StyledText { scroll, editable: true, .. } if scroll.1 > 0.)));
    multiline.dispatch(Event::Blur).unwrap();
    multiline.apply(String::new()).unwrap();
    assert!(render(&mut multiline).ops.iter().any(|op| matches!(op,
        PaintOp::StyledText { text, scroll, editable: true, .. } if text == HINT && *scroll == (0., 0.))));
}

#[test]
fn centered_single_line_uses_one_origin_for_paint_and_caret_without_shrinking_the_target() {
    struct Editor {
        centered: bool,
        multiline: bool,
    }
    impl Application for Editor {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            let field = View::new(
                Node::new(Role::TextInput, "Query")
                    .id("query")
                    .text("ab")
                    .styled(
                        Style::column()
                            .height(Length::Px(48.))
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .on_input(|_| ())
            .text_options(TextOptions {
                multiline: self.multiline,
                ..TextOptions::default()
            });
            let field = if self.centered {
                field.center_single_line_text()
            } else {
                field
            };
            View::new(Node::new(Role::Group, "Page")).children([field])
        }
    }

    for (centered, multiline, inset) in [(false, false, 0.), (true, true, 0.), (true, false, 12.)] {
        let mut runtime = Runtime::new(Editor {
            centered,
            multiline,
        })
        .unwrap();
        runtime.render(220., 100., &mut Metrics).unwrap();
        runtime
            .dispatch(Event::PointerDown { x: 5., y: 1. })
            .unwrap();
        runtime.dispatch(Event::PointerUp { x: 5., y: 1. }).unwrap();
        assert_eq!(runtime.focused(), Some("query"));
        let paint = runtime.render(220., 100., &mut Metrics).unwrap();
        let field = runtime.dom().by_id("query").unwrap();
        let bounds = runtime.computed().unwrap().nodes[field.index()].bounds;
        assert_eq!(bounds, Rect::new(0., 0., 220., 48.));
        let caret = runtime.input_snapshot().unwrap().caret.unwrap();
        assert_eq!((caret.y, caret.height), (inset, 24.));
        assert!(paint.ops.iter().any(|op| matches!(op, PaintOp::StyledText {
            rect, scroll, editable: true, ..
        } if *rect == bounds && rect.y - scroll.1 == caret.y)));
    }
}

#[test]
fn caret_taller_than_the_editor_viewport_keeps_its_position_on_repeated_frames() {
    struct Editor;
    impl Application for Editor {
        type Message = ();

        fn update(&mut self, _: ()) {}

        fn text_scale(&self) -> f32 {
            2.
        }

        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Group, "Page")).children([View::new(
                Node::new(Role::TextInput, "Query")
                    .id("query")
                    .text("ab")
                    .styled(
                        Style::column()
                            .height(Length::Px(56.))
                            .padding(8.)
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .on_input(|_| ())])
        }
    }

    let mut runtime = Runtime::new(Editor).unwrap();
    runtime.render(320., 100., &mut Metrics).unwrap();
    runtime.activate("query").unwrap();
    for _ in 0..4 {
        let paint = runtime.render(320., 100., &mut Metrics).unwrap();
        assert!(
            paint.ops.iter().any(|op| matches!(op,
            PaintOp::StyledText { editable: true, scroll, .. } if scroll.1 == 0.)),
            "an oversized caret should keep the start of the text row visible"
        );
        let caret = runtime.input_snapshot().unwrap().caret.unwrap();
        assert_eq!(caret.y, 8.);
    }
}

#[test]
fn right_aligned_editor_shares_paint_pointer_and_composition_geometry() {
    editor_alignment_geometry(surface::TextAlignment::Right, 130., 194., 162., 186.);
}

#[test]
fn centered_editor_shares_paint_pointer_and_composition_geometry() {
    editor_alignment_geometry(surface::TextAlignment::Center, 68., 100., 84., 96.);
}

fn editor_alignment_geometry(
    alignment: surface::TextAlignment,
    hint_x: f32,
    empty_caret: f32,
    text_x: f32,
    resized_x: f32,
) {
    struct Editor(String, surface::TextAlignment);

    impl Application for Editor {
        type Message = String;

        fn update(&mut self, value: String) {
            self.0 = value;
        }

        fn view(&self) -> View<String> {
            let field = View::new(
                Node::new(Role::TextInput, "搜尋文件")
                    .id("query")
                    .text(&self.0)
                    .styled(
                        Style::column()
                            .height(Length::Px(48.))
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .center_single_line_text();
            let field = if self.1 == surface::TextAlignment::Right {
                field.right_align_single_line_text()
            } else {
                field.single_line_text_alignment(self.1)
            };
            View::new(Node::new(Role::Group, "Page")).children([field
                .inset_single_line_text_horizontally(4.)
                .text_input_placeholder("搜尋文件", Color::rgb(90, 78, 87))
                .on_input(|value| value)])
        }
    }

    fn text_origin(list: &DisplayList, expected: &str) -> (f32, f32) {
        list.ops
            .iter()
            .find_map(|op| match op {
                PaintOp::StyledText {
                    text,
                    rect,
                    scroll,
                    editable: true,
                    ..
                } if text == expected => Some((rect.x - scroll.0, rect.y - scroll.1)),
                _ => None,
            })
            .expect("expected editor paint run")
    }

    let mut runtime = Runtime::new(Editor(String::new(), alignment)).unwrap();
    runtime.activate("query").unwrap();
    let empty = runtime.render(200., 80., &mut Metrics).unwrap();
    assert_eq!(text_origin(&empty, "搜尋文件"), (hint_x, 12.));
    let input = runtime.input_snapshot().unwrap();
    assert_eq!(input.value, "");
    assert_eq!(input.caret.unwrap(), Rect::new(empty_caret, 12., 1., 24.));

    runtime.dispatch(Event::Text("設計".into())).unwrap();
    let query = runtime.render(200., 80., &mut Metrics).unwrap();
    assert_eq!(text_origin(&query, "設計"), (text_x, 12.));
    for event in [
        Event::PointerDown {
            x: text_x + 2.,
            y: 20.,
        },
        Event::PointerMove {
            x: text_x + 13.,
            y: 20.,
        },
        Event::PointerUp {
            x: text_x + 13.,
            y: 20.,
        },
    ] {
        runtime.dispatch(event).unwrap();
    }
    let snapshot = runtime.input_snapshot().unwrap();
    assert_eq!(
        (snapshot.selection.anchor, snapshot.selection.cursor),
        (0, 3)
    );
    let range = runtime.render(200., 80., &mut Metrics).unwrap();
    assert!(range
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, .. }
        if *rect == Rect::new(text_x, 12., 16., 24.))));

    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄕ".into(),
            selection: Some((3, 3)),
        }))
        .unwrap();
    let preedit = runtime.render(224., 80., &mut Metrics).unwrap();
    assert_eq!(text_origin(&preedit, "ㄕ計"), (resized_x, 12.));
    assert!(preedit
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, .. }
        if *rect == Rect::new(resized_x, 34., 16., 1.))));
    let snapshot = runtime.input_snapshot().unwrap();
    assert!(snapshot.composing);
    assert_eq!(snapshot.value, "設計");
    assert_eq!(snapshot.caret.unwrap().x, resized_x + 16.);
    runtime.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap();

    let long = "文".repeat(20);
    runtime
        .dispatch(Event::InputValue {
            anchor: long.len(),
            cursor: long.len(),
            value: long.clone(),
        })
        .unwrap();
    let overflow = runtime.render(200., 80., &mut Metrics).unwrap();
    assert_eq!(text_origin(&overflow, &long), (-126., 12.));
    assert!(overflow
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::StyledText { text, clip, .. }
        if text == &long && *clip == Rect::new(4., 0., 192., 48.))));
    assert_eq!(runtime.input_snapshot().unwrap().caret.unwrap().x, 194.);

    runtime.dispatch(Event::Blur).unwrap();
    runtime.apply(String::new()).unwrap();
    let cleared = runtime.render(200., 80., &mut Metrics).unwrap();
    assert_eq!(text_origin(&cleared, "搜尋文件"), (hint_x, 12.));
}

#[test]
fn composition_is_visible_but_does_not_change_app_state_until_one_commit() {
    let mut runtime = Runtime::new(App {
        text: "台灣".to_owned(),
        changes: 0,
    })
    .unwrap();
    runtime.activate("name").unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: "台".len(),
        })
        .unwrap();
    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓㄨㄥ".to_owned(),
            selection: Some((9, 9)),
        }))
        .unwrap();
    runtime.dispatch(Event::Text("n".to_owned())).unwrap();
    assert_eq!(runtime.app().text, "台灣");
    assert_eq!(runtime.app().changes, 0);
    let paint = runtime.render(300., 56., &mut Metrics).unwrap();
    assert!(paint
        .ops
        .iter()
        .any(|op| matches!(op,PaintOp::EditableText{text,..} if text=="ㄓㄨㄥ灣")));
    assert!(
        paint
            .ops
            .iter()
            .any(|op| matches!(op,PaintOp::Quad{rect,..} if rect.height==1.&&rect.width>1.)),
        "preedit underline is painted"
    );
    assert!(runtime.input_snapshot().unwrap().caret.is_some());
    // Native winit clears preedit before it sends the final commit.
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: String::new(),
            selection: None,
        }))
        .unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Commit("中".to_owned())))
        .unwrap();
    assert_eq!(runtime.app().text, "中灣");
    assert_eq!(runtime.app().changes, 1);
    runtime.dispatch(Event::Text("文".to_owned())).unwrap();
    assert_eq!(runtime.app().text, "中文灣");
}
#[test]
fn cancelled_composition_preserves_selected_text_and_blur_clears_it() {
    let mut runtime = Runtime::new(App {
        text: "台灣".to_owned(),
        changes: 0,
    })
    .unwrap();
    runtime.activate("name").unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 3,
        })
        .unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ni".to_owned(),
            selection: Some((2, 2)),
        }))
        .unwrap();
    runtime.dispatch(Event::Blur).unwrap();
    assert_eq!(runtime.app().text, "台灣");
    assert_eq!(runtime.app().changes, 0);
    assert!(!runtime.editor("name").unwrap().is_composing());
    assert!(runtime.input_snapshot().is_none());
}
#[test]
fn editor_deletes_graphemes_replaces_selection_and_undoes_composition() {
    let options = TextOptions::default();
    let mut editor = TextEditor::new("中👨‍👩‍👧‍👦e\u{301}");
    editor.key(EditKey::Backspace, false, false, &options);
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
    editor.key(EditKey::Backspace, false, false, &options);
    assert_eq!(editor.value(), "中");
    editor.key(EditKey::Undo, false, false, &options);
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
    editor.key(EditKey::SelectAll, false, false, &options);
    editor.ime(
        ImeEvent::Preedit {
            text: "ㄨㄣˊ".to_owned(),
            selection: Some((999, 999)),
        },
        &options,
    );
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
    editor.ime(ImeEvent::Commit("文".to_owned()), &options);
    assert_eq!(editor.value(), "文");
    editor.key(EditKey::Undo, false, false, &options);
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
    editor.key(EditKey::Redo, false, false, &options);
    assert_eq!(editor.value(), "文");
    editor.key(EditKey::Home, false, false, &options);
    editor.insert("中", &options);
    assert_eq!(editor.value(), "中文");
}
#[test]
fn browser_offsets_and_field_policies_do_not_split_unicode() {
    let text = "中😀文";
    assert_eq!(utf16_to_utf8(text, 3), 7);
    assert_eq!(utf16_to_utf8(text, 2), 3);
    assert_eq!(utf8_to_utf16(text, 7), 3);
    let mut editor = TextEditor::new("");
    let options = TextOptions {
        max_graphemes: Some(2),
        ..Default::default()
    };
    editor.insert("中\n👨‍👩‍👧‍👦文", &options);
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
    let readonly = TextOptions {
        read_only: true,
        ..Default::default()
    };
    assert!(!editor.insert("壞", &readonly));
    assert!(!editor.key(EditKey::Backspace, false, false, &readonly));
    assert_eq!(editor.value(), "中👨‍👩‍👧‍👦");
}

#[test]
fn late_ime_commits_do_not_follow_focus_to_another_control() {
    struct Pair {
        left: String,
        right: String,
    }
    #[derive(Clone)]
    enum Msg {
        Left(String),
        Right(String),
    }
    impl Application for Pair {
        type Message = Msg;
        fn update(&mut self, m: Msg) {
            match m {
                Msg::Left(v) => self.left = v,
                Msg::Right(v) => self.right = v,
            }
        }
        fn view(&self) -> View<Msg> {
            View::new(Node::new(Role::Group, "Fields")).children([
                View::new(
                    Node::new(Role::TextInput, "Left")
                        .id("left")
                        .text(&self.left),
                )
                .on_input(Msg::Left),
                View::new(
                    Node::new(Role::TextInput, "Right")
                        .id("right")
                        .text(&self.right),
                )
                .on_input(Msg::Right),
            ])
        }
    }
    let mut r = Runtime::new(Pair {
        left: "原文".to_owned(),
        right: "新欄位".to_owned(),
    })
    .unwrap();
    r.activate("left").unwrap();
    r.dispatch(Event::ImeFor {
        id: "left".to_owned(),
        event: ImeEvent::Preedit {
            text: "待選字".to_owned(),
            selection: Some((9, 9)),
        },
    })
    .unwrap();
    r.activate("right").unwrap();
    assert!(!r
        .dispatch(Event::ImeFor {
            id: "left".to_owned(),
            event: ImeEvent::Commit("錯欄位".to_owned())
        })
        .unwrap());
    assert_eq!(r.app().left, "原文");
    assert_eq!(r.app().right, "新欄位");
}

#[test]
fn browser_rejected_value_does_not_create_a_change_or_break_controlled_state() {
    let mut e = TextEditor::new("中文");
    let options = TextOptions {
        max_graphemes: Some(2),
        ..Default::default()
    };
    assert!(!e.replace_from_host("中文多字", 12, 12, &options));
    assert_eq!(e.value(), "中文");
    let mut e = TextEditor::new("hello world");
    e.key(EditKey::Backspace, false, true, &Default::default());
    assert_eq!(e.value(), "hello ");
    e.key(EditKey::Undo, false, false, &Default::default());
    assert_eq!(e.value(), "hello world");
}

#[test]
fn top_inset_keeps_the_whole_editor_target_and_aligns_all_text_geometry() {
    struct Editor(String);

    impl Application for Editor {
        type Message = String;

        fn update(&mut self, text: String) {
            self.0 = text;
        }

        fn view(&self) -> View<String> {
            View::new(Node::new(Role::Group, "Page")).children([View::new(
                Node::new(Role::TextInput, "名稱")
                    .id("editor")
                    .text(&self.0)
                    .styled(
                        Style::column()
                            .height(Length::Px(64.))
                            .padding(4.)
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .center_single_line_text()
            .inset_single_line_text_from_top(24.)
            .inset_single_line_text_horizontally(4.)
            .focused_text_input_placeholder("輸入名稱", Color::rgb(80, 82, 84))
            .on_input(|text| text)])
        }
    }

    fn editor_clip(paint: &DisplayList, value: &str, rect: Rect) {
        assert!(paint.ops.iter().any(|op| matches!(op, PaintOp::StyledText {
            text, rect: target, clip, scroll, multiline: false, editable: true, ..
        } if text == value && *target == rect && *clip == rect && *scroll == (0., 0.))));
    }

    let mut runtime = Runtime::new(Editor(String::new())).unwrap();
    runtime.render(200., 100., &mut Metrics).unwrap();
    // A tap above and left of the inset text still targets the same editor.
    runtime
        .dispatch(Event::PointerDown { x: 5., y: 1. })
        .unwrap();
    runtime.dispatch(Event::PointerUp { x: 5., y: 1. }).unwrap();
    assert_eq!(runtime.focused(), Some("editor"));
    let paint = runtime.render(200., 100., &mut Metrics).unwrap();
    let editor = runtime.dom().by_id("editor").unwrap();
    assert_eq!(
        runtime.computed().unwrap().nodes[editor.index()].bounds,
        Rect::new(0., 0., 200., 64.)
    );
    let clip = Rect::new(8., 28., 184., 32.);
    editor_clip(&paint, "輸入名稱", clip);
    let input = runtime.input_snapshot().unwrap();
    assert_eq!(input.value, "");
    assert_eq!(input.caret, Some(Rect::new(8., 28., 1., 24.)));

    runtime.dispatch(Event::Text("設計".into())).unwrap();
    editor_clip(
        &runtime.render(200., 100., &mut Metrics).unwrap(),
        "設計",
        clip,
    );
    for event in [
        Event::PointerDown { x: 10., y: 31. },
        Event::PointerMove { x: 20., y: 31. },
        Event::PointerUp { x: 20., y: 31. },
    ] {
        runtime.dispatch(event).unwrap();
    }
    let selection = runtime.input_snapshot().unwrap().selection;
    assert_eq!((selection.anchor, selection.cursor), (0, "設".len()));
    let paint = runtime.render(200., 100., &mut Metrics).unwrap();
    assert!(paint
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, clip: target, .. }
        if *rect == Rect::new(8., 28., 16., 24.) && *target == clip)));

    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄕ".into(),
            selection: Some(("ㄕ".len(), "ㄕ".len())),
        }))
        .unwrap();
    let paint = runtime.render(120., 100., &mut Metrics).unwrap();
    let narrow_clip = Rect::new(8., 28., 104., 32.);
    editor_clip(&paint, "ㄕ計", narrow_clip);
    assert!(paint
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, clip, .. }
        if *rect == Rect::new(8., 50., 16., 1.) && *clip == narrow_clip)));
    let input = runtime.input_snapshot().unwrap();
    assert!(input.composing);
    assert_eq!(input.value, "設計");
    assert_eq!(input.caret, Some(Rect::new(24., 28., 1., 24.)));
}

#[test]
fn measured_sibling_sets_one_text_box_without_shrinking_the_editor_target() {
    #[derive(Default)]
    struct Editor(String);

    impl Application for Editor {
        type Message = String;

        fn update(&mut self, text: String) {
            self.0 = text;
        }

        fn view(&self) -> View<String> {
            View::new(Node::new(Role::Group, "Page")).children([
                View::new(
                    Node::new(Role::TextInput, "名稱")
                        .id("editor")
                        .text(&self.0)
                        .styled(
                            Style::column()
                                .height(Length::Px(56.))
                                .font_size(16.)
                                .line_height(24.),
                        ),
                )
                .center_single_line_text()
                .inset_single_line_text_horizontally(8.)
                .single_line_text_horizontal_bounds_from("content")
                .focused_text_input_placeholder("輸入名稱", Color::rgb(0, 0, 0))
                .on_input(|text| text),
                View::new(
                    Node::new(Role::Group, "").id("content").styled(
                        Style::column()
                            .width(Length::Px(90.))
                            .height(Length::Px(8.))
                            .absolute(surface::Insets {
                                left: Length::Px(45.),
                                top: Length::Px(8.),
                                ..surface::Insets::default()
                            }),
                    ),
                )
                .without_interaction(None),
            ])
        }
    }

    let mut runtime = Runtime::new(Editor::default()).unwrap();
    runtime.render(200., 100., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::PointerDown { x: 3., y: 2. })
        .unwrap();
    runtime.dispatch(Event::PointerUp { x: 3., y: 2. }).unwrap();
    assert_eq!(runtime.focused(), Some("editor"));
    let paint = runtime.render(200., 100., &mut Metrics).unwrap();
    assert!(paint.ops.iter().any(|op| matches!(op, PaintOp::StyledText {
        text, clip, editable: true, ..
    } if text == "輸入名稱" && *clip == Rect::new(45., 0., 90., 56.))));
    assert_eq!(
        runtime.input_snapshot().unwrap().caret,
        Some(Rect::new(45., 16., 1., 24.))
    );

    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄨ".into(),
            selection: Some(("ㄨ".len(), "ㄨ".len())),
        }))
        .unwrap();
    // The sibling now lies partly outside the editor. Use the normal inset
    // and keep the same preedit and focus through this layout change.
    let paint = runtime.render(120., 100., &mut Metrics).unwrap();
    let input = runtime.input_snapshot().unwrap();
    assert!(input.composing);
    assert!(input.value.is_empty());
    assert_eq!(input.caret, Some(Rect::new(24., 16., 1., 24.)));
    assert!(paint
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, clip, .. }
        if *rect == Rect::new(8., 38., 16., 1.) && *clip == Rect::new(8., 0., 104., 56.))));
}

#[test]
fn multiline_text_uses_one_measured_viewport_for_paint_and_caret() {
    #[derive(Default)]
    struct Editor(String);

    impl Application for Editor {
        type Message = String;

        fn update(&mut self, value: String) {
            self.0 = value;
        }

        fn view(&self) -> View<String> {
            View::new(Node::new(Role::Group, "Page")).children([
                View::new(
                    Node::new(Role::TextInput, "備註")
                        .id("editor")
                        .text(&self.0)
                        .styled(
                            Style::column()
                                .height(Length::Px(96.))
                                .font_size(16.)
                                .line_height(24.),
                        ),
                )
                .text_options(TextOptions {
                    multiline: true,
                    ..TextOptions::default()
                })
                .multiline_text_viewport_from("viewport", TextAlignment::Left)
                .on_input(|text| text),
                View::new(
                    Node::new(Role::Group, "").id("viewport").styled(
                        Style::column()
                            .width(Length::Px(80.))
                            .height(Length::Px(48.))
                            .absolute(surface::Insets {
                                left: Length::Px(40.),
                                top: Length::Px(24.),
                                ..surface::Insets::default()
                            }),
                    ),
                )
                .without_interaction(None),
            ])
        }
    }

    let mut runtime = Runtime::new(Editor::default()).unwrap();
    runtime.render(200., 160., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::PointerDown { x: 6., y: 6. })
        .unwrap();
    runtime.dispatch(Event::PointerUp { x: 6., y: 6. }).unwrap();
    assert_eq!(runtime.focused(), Some("editor"));
    runtime.dispatch(Event::Text("中".into())).unwrap();

    let viewport = Rect::new(40., 24., 80., 48.);
    let paint = runtime.render(200., 160., &mut Metrics).unwrap();
    assert!(paint.ops.iter().any(|op| matches!(
        op,
        PaintOp::StyledText { rect, clip, text, multiline: true, editable: true, .. }
            if *rect == viewport && *clip == viewport && text == "中"
    )));
    assert_eq!(
        runtime.input_snapshot().unwrap().caret,
        Some(Rect::new(56., 24., 1., 24.))
    );

    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: Some(("ㄓ".len(), "ㄓ".len())),
        }))
        .unwrap();
    let paint = runtime.render(100., 160., &mut Metrics).unwrap();
    let input = runtime.input_snapshot().unwrap();
    assert!(input.composing);
    assert_eq!(input.value, "中");
    assert_eq!(input.caret, Some(Rect::new(32., 0., 1., 24.)));
    assert!(paint
        .ops
        .iter()
        .any(|op| matches!(op, PaintOp::Quad { rect, clip, .. }
        if *rect == Rect::new(16., 22., 16., 1.) && *clip == Rect::new(0., 0., 100., 96.))));
}

#[test]
fn fixed_editor_consumes_wheel_before_its_scroll_ancestor() {
    const VALUE: &str = "aaaa\nb\ncccc\nd\ne\nf";

    struct Editor;
    impl Application for Editor {
        type Message = ();

        fn update(&mut self, _: ()) {}

        fn view(&self) -> View<()> {
            let editor = View::new(
                Node::new(Role::TextInput, "Notes")
                    .id("editor")
                    .text(VALUE)
                    .styled(
                        Style::column()
                            .height(Length::Px(72.))
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .text_options(TextOptions {
                multiline: true,
                read_only: true,
                ..Default::default()
            })
            .multiline_text_viewport_from("text-viewport", TextAlignment::Left);
            let viewport = View::new(
                Node::new(Role::Group, "").id("text-viewport").styled(
                    Style::column()
                        .width(Length::Px(100.))
                        .height(Length::Px(48.))
                        .absolute(surface::Insets {
                            left: Length::Px(20.),
                            top: Length::Px(12.),
                            ..Default::default()
                        }),
                ),
            )
            .without_interaction(None);
            let section = View::new(
                Node::new(Role::Group, "").styled(Style::column().height(Length::Px(72.))),
            )
            .children([editor, viewport]);
            let space = View::new(
                Node::new(Role::Group, "").styled(Style::column().height(Length::Px(200.))),
            );
            View::new(
                Node::new(Role::Group, "Form")
                    .id("form")
                    .styled(Style::column().height(Length::Px(100.)).clip(true)),
            )
            .children([section, space])
        }
    }

    fn offset(paint: &DisplayList) -> f32 {
        paint
            .ops
            .iter()
            .find_map(|op| match op {
                PaintOp::StyledText { text, scroll, .. } if text == VALUE => Some(scroll.1),
                _ => None,
            })
            .expect("the editor paints its text")
    }

    let mut runtime = Runtime::new(Editor).unwrap();
    let wheel = |delta_y| Event::Scroll {
        x: 24.,
        y: 18.,
        delta_x: 0.,
        delta_y,
    };
    let render = |runtime: &mut Runtime<Editor>| runtime.render(180., 160., &mut Metrics).unwrap();
    render(&mut runtime);
    runtime
        .dispatch(Event::PointerDown { x: 21., y: 13. })
        .unwrap();
    runtime
        .dispatch(Event::PointerUp { x: 21., y: 13. })
        .unwrap();
    assert_eq!(runtime.focused(), Some("editor"));
    assert_eq!(offset(&render(&mut runtime)), 0.);

    assert!(runtime.dispatch(wheel(24.)).unwrap());
    assert_eq!(offset(&render(&mut runtime)), 24.);
    assert_eq!(runtime.scroll_metrics("form").unwrap().offset.1, 0.);
    assert_eq!(runtime.input_snapshot().unwrap().caret, None);
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 0,
        })
        .unwrap();
    assert_eq!(offset(&render(&mut runtime)), 24.);

    runtime
        .dispatch(Event::Edit {
            key: EditKey::Down,
            extend: false,
            by_word: false,
        })
        .unwrap();
    assert_eq!(offset(&render(&mut runtime)), 24.);
    assert_eq!(
        runtime.input_snapshot().unwrap().selection.cursor,
        VALUE.find('b').unwrap()
    );
    assert_eq!(runtime.input_snapshot().unwrap().caret.unwrap().y, 12.);

    assert!(runtime.dispatch(wheel(36.)).unwrap());
    assert!(runtime.dispatch(wheel(60.)).unwrap());
    assert_eq!(offset(&render(&mut runtime)), 96.);
    assert_eq!(runtime.scroll_metrics("form").unwrap().offset.1, 24.);
    assert_eq!(runtime.editor("editor").unwrap().value(), VALUE);
    assert_eq!(runtime.focused(), Some("editor"));

    let edit = |key| Event::Edit {
        key,
        extend: false,
        by_word: false,
    };
    runtime.dispatch(edit(EditKey::PageDown)).unwrap();
    render(&mut runtime);
    assert_eq!(
        runtime.input_snapshot().unwrap().selection.cursor,
        VALUE.find('d').unwrap()
    );

    assert!(runtime.scroll_to("form", surface_app::ScrollTarget::Bottom));
    render(&mut runtime);
    let bottom = runtime.scroll_metrics("form").unwrap().offset.1;
    runtime.dispatch(edit(EditKey::PageUp)).unwrap();
    render(&mut runtime);
    let visible = runtime.input_snapshot().unwrap();
    assert_eq!(visible.selection.cursor, VALUE.find('b').unwrap());
    assert_eq!(visible.caret.unwrap().height, 24.);
    assert!(runtime.scroll_metrics("form").unwrap().offset.1 < bottom);

    runtime
        .dispatch(Event::Select {
            anchor: 3,
            cursor: 3,
        })
        .unwrap();
    render(&mut runtime);
    runtime.dispatch(edit(EditKey::Down)).unwrap();
    render(&mut runtime);
    assert_eq!(
        runtime.input_snapshot().unwrap().selection.cursor,
        VALUE.find('b').unwrap() + 1
    );
    runtime.dispatch(edit(EditKey::Down)).unwrap();
    render(&mut runtime);
    assert_eq!(
        runtime.input_snapshot().unwrap().selection.cursor,
        VALUE.find('c').unwrap() + 3
    );
}

#[test]
fn top_inset_preserves_one_measured_line_and_leaves_multiline_unchanged() {
    struct Editor {
        inset: f32,
        centered: bool,
        multiline: bool,
    }

    impl Application for Editor {
        type Message = ();

        fn update(&mut self, _: ()) {}

        fn view(&self) -> View<()> {
            let editor = View::new(
                Node::new(Role::TextInput, "Query")
                    .id("editor")
                    .text("ab")
                    .styled(
                        Style::column()
                            .height(Length::Px(40.))
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .inset_single_line_text_from_top(self.inset)
            .text_options(TextOptions {
                multiline: self.multiline,
                ..TextOptions::default()
            })
            .on_input(|_| ());
            let editor = if self.centered {
                editor.center_single_line_text()
            } else {
                editor
            };
            View::new(Node::new(Role::Group, "Page")).children([editor])
        }
    }

    for (inset, centered, multiline, clip_top, caret_top) in [
        (100., false, false, 16., 16.),
        (f32::NAN, false, false, 0., 0.),
        (f32::NEG_INFINITY, false, false, 0., 0.),
        (-7., false, false, 0., 0.),
        (100., true, false, 0., 8.),
        (100., false, true, 0., 0.),
    ] {
        let mut runtime = Runtime::new(Editor {
            inset,
            centered,
            multiline,
        })
        .unwrap();
        runtime.activate("editor").unwrap();
        let paint = runtime.render(200., 80., &mut Metrics).unwrap();
        assert_eq!(
            runtime.input_snapshot().unwrap().caret.unwrap().y,
            caret_top
        );
        assert!(paint.ops.iter().any(|op| matches!(op, PaintOp::StyledText {
            rect, clip, scroll, multiline: wraps, editable: true, ..
        } if *rect == Rect::new(0., clip_top, 200., 40. - clip_top)
            && *clip == *rect && rect.y - scroll.1 == caret_top && *wraps == multiline)));
    }
}

#[test]
fn sync_caret_to_end_places_collapsed_caret_at_end_for_ascii_cjk_and_emoji() {
    let mut editor = TextEditor::new("src/");
    editor.select(0, 2);

    // Unchanged value keeps the existing selection and caret.
    editor.sync_caret_to_end("src/");
    assert_eq!(editor.selection().anchor, 0);
    assert_eq!(editor.selection().cursor, 2);

    // Longer value with CJK, ZWJ emoji, and combining mark places collapsed caret at end.
    let completed = "src/專案👨‍👩‍👧‍👦e\u{301}/完成";
    editor.sync_caret_to_end(completed);
    assert_eq!(editor.value(), completed);
    assert_eq!(editor.selection().anchor, completed.len());
    assert_eq!(editor.selection().cursor, completed.len());
    assert!(editor.selection().is_collapsed());
    assert!(editor.insert("🚀", &TextOptions::default()));
    assert_eq!(editor.value(), format!("{completed}🚀"));

    // Backward non-empty selection + shorter value still lands collapsed at end.
    editor.select(completed.len(), 0);
    editor.sync_caret_to_end("台灣");
    assert_eq!(editor.selection().anchor, "台灣".len());
    assert_eq!(editor.selection().cursor, "台灣".len());
    assert!(editor.selection().is_collapsed());

    // Empty value collapses to 0.
    editor.sync_caret_to_end("");
    assert_eq!(editor.selection().anchor, 0);
    assert_eq!(editor.selection().cursor, 0);

    // Existing sync keeps the old caret offset clamped to the new value.
    let mut legacy = TextEditor::new("src/");
    legacy.select(2, 2);
    legacy.sync(completed);
    assert_eq!(legacy.selection().anchor, 2);
    assert_eq!(legacy.selection().cursor, 2);
}

#[test]
fn view_caret_at_end_on_value_change_moves_caret_for_app_updates_only() {
    #[derive(Clone)]
    enum Msg {
        Input(String),
        Complete(String),
        Tick,
    }

    struct App {
        value: String,
        caret_to_end: bool,
        ticks: usize,
    }

    impl Application for App {
        type Message = Msg;

        fn update(&mut self, msg: Msg) {
            match msg {
                Msg::Input(text) => self.value = text,
                Msg::Complete(text) => self.value = text,
                Msg::Tick => self.ticks += 1,
            }
        }

        fn view(&self) -> View<Msg> {
            let mut input = View::new(
                Node::new(Role::TextInput, "Path")
                    .id("path")
                    .text(&self.value)
                    .styled(Style::column().height(Length::Px(40.))),
            )
            .on_input(Msg::Input);
            if self.caret_to_end {
                input = input.caret_at_end_on_value_change();
            }
            View::new(Node::new(Role::Group, "Root")).children([input])
        }
    }

    // With caret_at_end_on_value_change: app completion puts caret at end with empty selection,
    // while user edits in the middle and unchanged rebuilds keep the user's caret.
    let mut runtime = Runtime::new(App {
        value: "ab".into(),
        caret_to_end: true,
        ticks: 0,
    })
    .unwrap();
    runtime.render(240., 80., &mut Metrics).unwrap();
    runtime.activate("path").unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 1,
        })
        .unwrap();

    // Unrelated rebuild does not disturb the selection.
    runtime.queue().post(Msg::Tick);
    runtime.flush().unwrap();
    let snap = runtime.input_snapshot().unwrap();
    assert_eq!((snap.selection.anchor, snap.selection.cursor), (0, 1));

    // App sets a new value with CJK + emoji.
    let completed = "目錄/測試👨‍👩‍👧‍👦";
    runtime.queue().post(Msg::Complete(completed.into()));
    runtime.flush().unwrap();
    let snap = runtime.input_snapshot().unwrap();
    assert_eq!(snap.value, completed);
    assert_eq!(
        (snap.selection.anchor, snap.selection.cursor),
        (completed.len(), completed.len())
    );
    assert!(snap.selection.is_collapsed());

    // Next typed character goes at the end.
    runtime.dispatch(Event::Text("!".into())).unwrap();
    assert_eq!(runtime.app().value, format!("{completed}!"));

    // User moves caret left and inserts in the middle: caret stays right after insertion.
    runtime
        .dispatch(Event::Edit {
            key: EditKey::Left,
            extend: false,
            by_word: false,
        })
        .unwrap();
    runtime.dispatch(Event::Text("中".into())).unwrap();
    assert_eq!(runtime.app().value, format!("{completed}中!"));
    let snap = runtime.input_snapshot().unwrap();
    let expected = completed.len() + "中".len();
    assert_eq!(
        (snap.selection.anchor, snap.selection.cursor),
        (expected, expected)
    );

    // Without the option: old caret offset is preserved when the app sets a new value.
    let mut legacy = Runtime::new(App {
        value: "ab".into(),
        caret_to_end: false,
        ticks: 0,
    })
    .unwrap();
    legacy.render(240., 80., &mut Metrics).unwrap();
    legacy.activate("path").unwrap();
    legacy
        .dispatch(Event::Select {
            anchor: 1,
            cursor: 1,
        })
        .unwrap();
    legacy.queue().post(Msg::Complete(completed.into()));
    legacy.flush().unwrap();
    let snap = legacy.input_snapshot().unwrap();
    assert_eq!(snap.value, completed);
    assert_eq!((snap.selection.anchor, snap.selection.cursor), (0, 0));
}

#[test]
fn editor_geometry_trusts_only_a_passive_sibling_inside_the_content_box() {
    #[derive(Clone, Copy, Debug)]
    enum Reference {
        Valid,
        SelfId,
        Missing,
        WrongRole,
        Nested,
        Focusable,
        Interactive,
        ZeroWidth,
        ZeroHeight,
        Left,
        Top,
        Right,
        Bottom,
    }
    struct Page(Reference);
    impl Application for Page {
        type Message = ();
        fn update(&mut self, (): ()) {}
        fn view(&self) -> View<()> {
            use Reference::*;
            let id = match self.0 {
                SelfId => "editor",
                Missing => "missing",
                _ => "viewport",
            };
            let editor = View::new(
                Node::new(Role::TextInput, "Notes")
                    .id("editor")
                    .text("中")
                    .styled(
                        Style::column()
                            .width(Length::Px(200.))
                            .height(Length::Px(96.))
                            .padding(8.)
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .text_options(TextOptions {
                multiline: true,
                ..Default::default()
            })
            .multiline_text_viewport_from(id, TextAlignment::Left)
            .on_input(|_| ());
            let (x, y, w, h) = match self.0 {
                ZeroWidth => (32., 20., 0., 48.),
                ZeroHeight => (32., 20., 80., 0.),
                Left => (7., 20., 80., 48.),
                Top => (32., 7., 80., 48.),
                Right => (113., 20., 80., 48.),
                Bottom => (32., 41., 80., 48.),
                _ => (32., 20., 80., 48.),
            };
            let role = if matches!(self.0, WrongRole) {
                Role::Text
            } else {
                Role::Group
            };
            let mut node = Node::new(role, "").id("viewport").styled(
                Style::column()
                    .width(Length::Px(w))
                    .height(Length::Px(h))
                    .absolute(surface::Insets {
                        left: Length::Px(x),
                        top: Length::Px(y),
                        ..Default::default()
                    }),
            );
            if matches!(self.0, Focusable) {
                node = node.tab_index(0);
            }
            let view = View::new(node);
            let area = match self.0 {
                Nested => View::new(
                    Node::new(Role::Group, "")
                        .styled(Style::column().absolute(surface::Insets::all(0.))),
                )
                .children([view]),
                Interactive => view.on_press(()),
                Focusable => view,
                _ => view.without_interaction(None),
            };
            View::new(Node::new(Role::Window, "").styled(Style::column())).children([editor, area])
        }
    }
    use Reference::*;
    for reference in [
        Valid,
        SelfId,
        Missing,
        WrongRole,
        Nested,
        Focusable,
        Interactive,
        ZeroWidth,
        ZeroHeight,
        Left,
        Top,
        Right,
        Bottom,
    ] {
        let mut rt = Runtime::new(Page(reference)).unwrap();
        rt.activate("editor").unwrap();
        let paint = rt.render(240., 132., &mut Metrics).unwrap();
        let origin = if matches!(reference, Valid) {
            Rect::new(32., 20., 80., 48.)
        } else {
            Rect::new(8., 8., 184., 80.)
        };
        assert_eq!(
            rt.input_snapshot().unwrap().caret,
            Some(Rect::new(origin.x + 16., origin.y, 1., 24.)),
            "{reference:?}"
        );
        assert!(
            paint.ops.iter().any(
                |op| matches!(op,PaintOp::StyledText{rect,clip,editable:true,..}
            if *rect==origin && *clip==origin)
            ),
            "{reference:?}"
        );
    }
}

#[test]
fn a_long_editor_scrolls_back_to_the_first_character_without_mutating_the_value() {
    let value = "中文測試輸入法文字".to_owned();
    let mut rt = Runtime::new(App {
        text: value.clone(),
        changes: 0,
    })
    .unwrap();
    rt.activate("name").unwrap();
    let scroll = |rt: &mut Runtime<App>| {
        rt.render(88., 56., &mut Metrics)
            .unwrap()
            .ops
            .into_iter()
            .find_map(|op| match op {
                PaintOp::EditableText { scroll, .. } => Some(scroll.0),
                _ => None,
            })
            .unwrap()
    };
    assert!(scroll(&mut rt) > 0.);
    rt.queue().set_text_selection("name", 0, 0);
    assert_eq!(scroll(&mut rt), 0.);
    assert_eq!(rt.input_snapshot().unwrap().caret.unwrap().x, 12.);
    assert_eq!(rt.app().text, value);
    assert_eq!(rt.app().changes, 0);
}

#[test]
fn line_edges_keep_multibyte_selections_and_crlf_intact() {
    let options = TextOptions {
        multiline: true,
        ..Default::default()
    };
    let prefix = "標題\n";
    let body = "👨‍👩‍👦e\u{301} 台灣";
    let cursor = prefix.len() + "👨‍👩‍👦".len();
    let end = prefix.len() + body.len();
    for separator in ["\n", "\r\n"] {
        let text = format!("{prefix}{body}{separator}尾");
        let mut editor = TextEditor::new(&text);
        editor.select(cursor, cursor);
        assert!(!editor.key(EditKey::End, true, false, &options));
        assert_eq!(editor.selection().range(), cursor..end);
        assert_eq!(editor.selected_text(), "e\u{301} 台灣");
        assert!(!editor.key(EditKey::Home, true, false, &options));
        assert_eq!(editor.selection().anchor, cursor);
        assert_eq!(editor.selected_text(), "👨‍👩‍👦");
        assert!(!editor.key(EditKey::End, false, false, &options));
        assert!(editor.selection().is_collapsed());
        assert_eq!(editor.selection().cursor, end);
        assert!(!editor.key(EditKey::Right, false, false, &options));
        assert_eq!(editor.selection().cursor, end + separator.len());
        assert_eq!(editor.value(), text);
    }
}

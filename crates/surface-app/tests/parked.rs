use surface::{Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, ImeEvent, Runtime, View};

#[derive(Clone)]
enum Msg {
    Edited(String),
    Hide(bool),
    Document(usize),
    Disable(bool),
}
#[derive(Default)]
struct App {
    hidden: bool,
    text: String,
    document: usize,
    disabled: bool,
}
impl Application for App {
    type Message = Msg;
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Edited(text) => self.text = text,
            Msg::Hide(hidden) => self.hidden = hidden,
            Msg::Document(document) => self.document = document,
            Msg::Disable(disabled) => self.disabled = disabled,
        }
    }
    fn view(&self) -> View<Msg> {
        let input = View::new(
            Node::new(Role::TextInput, "Input")
                .id(format!("input-{}", self.document))
                .text(&self.text)
                .disabled(self.disabled),
        )
        .on_input(Msg::Edited);
        let input = if self.hidden { input.parked() } else { input };
        View::new(Node::new(Role::Window, "Window").styled(Style::column())).children([
            View::new(Node::new(Role::Button, "Toggle").id("toggle"))
                .on_press(Msg::Hide(!self.hidden)),
            input,
        ])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size, size * 1.5)
    }
}
#[test]
fn parked_editor_is_not_visible_or_interactive_but_retains_selection() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.activate("input-0").unwrap();
    runtime.dispatch(Event::Text("台灣".into())).unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 3,
        })
        .unwrap();
    runtime.dispatch(Event::Ime(ImeEvent::Begin)).unwrap();
    runtime
        .dispatch(Event::Ime(ImeEvent::Preedit {
            text: "ㄓ".into(),
            selection: None,
        }))
        .unwrap();
    runtime.apply(Msg::Hide(true)).unwrap();
    assert!(runtime.dom().by_id("input-0").is_none());
    assert!(runtime.activate("input-0").is_err());
    assert_ne!(runtime.focused(), Some("input-0"));
    let editor = runtime.editor("input-0").unwrap();
    assert!(!editor.is_composing());
    assert_eq!(
        (editor.selection().anchor, editor.selection().cursor),
        (0, 3)
    );
    runtime.render(300., 200., &mut Metrics).unwrap();
    for _ in 0..3 {
        runtime
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        assert_ne!(runtime.focused(), Some("input-0"));
    }
    runtime.apply(Msg::Hide(false)).unwrap();
    let editor = runtime.editor("input-0").unwrap();
    assert_eq!(
        (editor.selection().anchor, editor.selection().cursor),
        (0, 3)
    );
    assert_eq!(editor.value(), "台灣");
}
#[test]
fn switching_logical_input_releases_parked_editor_even_when_text_is_equal() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.activate("input-0").unwrap();
    runtime.dispatch(Event::Text("台灣".into())).unwrap();
    runtime
        .dispatch(Event::Select {
            anchor: 0,
            cursor: 3,
        })
        .unwrap();
    runtime.apply(Msg::Hide(true)).unwrap();
    assert!(runtime.editor("input-0").is_some());
    runtime.apply(Msg::Document(1)).unwrap();
    assert!(runtime.editor("input-0").is_none());
    runtime.apply(Msg::Hide(false)).unwrap();
    let editor = runtime.editor("input-1").unwrap();
    assert_eq!(editor.value(), "台灣");
    assert_eq!(editor.selection().anchor, editor.selection().cursor);
    runtime.apply(Msg::Document(0)).unwrap();
    assert!(runtime.editor("input-1").is_none());
    let editor = runtime.editor("input-0").unwrap();
    assert_eq!(editor.selection().anchor, editor.selection().cursor);
}
#[test]
fn repeated_switching_does_not_keep_old_editors() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.activate("input-0").unwrap();
    runtime.dispatch(Event::Text("same".into())).unwrap();
    runtime.apply(Msg::Hide(true)).unwrap();
    for document in 1..=256 {
        runtime.apply(Msg::Document(document)).unwrap();
        assert!(runtime.editor(&format!("input-{}", document - 1)).is_none());
    }
    runtime.apply(Msg::Hide(false)).unwrap();
    assert_eq!(runtime.editor("input-256").unwrap().value(), "same");
}
#[test]
fn disabled_parked_input_does_not_retain_its_editor() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    runtime.render(300., 200., &mut Metrics).unwrap();
    runtime.activate("input-0").unwrap();
    runtime.dispatch(Event::Text("private".into())).unwrap();
    runtime.apply(Msg::Hide(true)).unwrap();
    assert!(runtime.editor("input-0").is_some());
    runtime.apply(Msg::Disable(true)).unwrap();
    assert!(runtime.editor("input-0").is_none());
}
#[test]
fn parked_root_returns_existing_invalid_tree_error() {
    struct Root;
    impl Application for Root {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Window")).parked()
        }
    }
    assert!(matches!(
        Runtime::new(Root),
        Err(surface_app::AppError::Dom(surface::DomError::InvalidTree(
            0
        )))
    ));
}
#[test]
fn duplicate_parked_and_visible_ids_are_rejected() {
    struct Duplicate;
    impl Application for Duplicate {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Window")).children([
                View::new(Node::new(Role::TextInput, "A").id("same")).on_input(|_| ()),
                View::new(Node::new(Role::TextInput, "B").id("same"))
                    .on_input(|_| ())
                    .parked(),
            ])
        }
    }
    assert!(matches!(
        Runtime::new(Duplicate),
        Err(surface_app::AppError::Dom(surface::DomError::DuplicateId(
            _
        )))
    ));
}

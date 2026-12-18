use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};
struct App {
    modal: bool,
    nested: bool,
}
#[derive(Clone)]
enum Message {
    Open,
    Close,
}
impl Application for App {
    type Message = Message;
    fn update(&mut self, message: Message) {
        self.modal = matches!(message, Message::Open);
    }
    fn view(&self) -> View<Message> {
        let button = |id: &str| {
            View::new(
                Node::new(Role::Button, id)
                    .id(id)
                    .text(id)
                    .styled(Style::default().height(Length::Px(40.))),
            )
            .on_press(Message::Open)
        };
        let contents = [
            button("first"),
            View::new(
                Node::new(Role::Group, "spacer").styled(Style::default().height(Length::Px(180.))),
            ),
            button("last"),
        ];
        let mut children = if self.nested {
            vec![
                View::new(
                    Node::new(Role::Group, "top").styled(Style::default().height(Length::Px(120.))),
                ),
                View::new(
                    Node::new(Role::Group, "inner")
                        .id("inner")
                        .styled(Style::column().height(Length::Px(90.)).clip(true)),
                )
                .children(contents),
            ]
        } else {
            Vec::from(contents)
        };
        if self.modal {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Dialog").id("dialog").styled(
                        Style::column()
                            .height(Length::Px(80.))
                            .fixed(Insets::all(0.))
                            .clip(true),
                    ),
                )
                .modal(Message::Close)
                .children([View::new(
                    Node::new(Role::Button, "Close")
                        .id("close")
                        .text("Close")
                        .styled(Style::default().height(Length::Px(40.))),
                )
                .on_press(Message::Close)]),
            );
        }
        View::new(
            Node::new(Role::Window, "Scroll test")
                .id("root")
                .styled(Style::column().clip(true)),
        )
        .children(children)
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size / 2., size * 1.5)
    }
}
fn render(runtime: &mut Runtime<App>) {
    runtime.render(240., 100., &mut Metrics).unwrap();
}
fn visible(runtime: &Runtime<App>, key: &str) -> bool {
    let id = runtime.dom().by_id(key).unwrap();
    let bounds = &runtime.computed().unwrap().nodes[id.index()];
    let visible = bounds.bounds.intersect(bounds.clip);
    visible.width > 0. && visible.height == bounds.bounds.height
}
#[test]
fn tab_reaches_clipped_controls_and_reverse_tab_reveals_the_first() {
    let mut runtime = Runtime::new(App {
        modal: false,
        nested: false,
    })
    .unwrap();
    render(&mut runtime);
    assert!(!visible(&runtime, "last"));
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("first"));
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("last"));
    assert!(visible(&runtime, "last"));
    runtime
        .dispatch(Event::FocusNext { reverse: true })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("first"));
    assert!(visible(&runtime, "first"));
}
#[test]
fn nested_scrollers_reveal_inner_then_outer_and_do_not_fight_manual_scroll() {
    let mut runtime = Runtime::new(App {
        modal: false,
        nested: true,
    })
    .unwrap();
    render(&mut runtime);
    // Activating a control opens a fixed modal, so use keyboard focus here.
    runtime
        .dispatch(Event::FocusNext { reverse: true })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("last"));
    assert!(visible(&runtime, "last"));
    let snapshot = runtime.snapshot();
    let inner = snapshot
        .dom
        .nodes
        .iter()
        .find(|node| node.stable_id() == Some("inner"))
        .unwrap();
    assert!(inner.style().scroll_y > 0.);
    let id = runtime.dom().by_id("root").unwrap();
    let before = runtime.dom().get(id).unwrap().style().scroll_y;
    runtime
        .dispatch(Event::Scroll {
            x: 10.,
            y: 1.,
            delta_x: 0.,
            delta_y: -30.,
        })
        .unwrap();
    render(&mut runtime);
    assert!(
        runtime.dom().get(id).unwrap().style().scroll_y < before,
        "unchanged focus must not undo a deliberate scroll"
    );
}
#[test]
fn a_fixed_modal_does_not_scroll_its_background_ancestors() {
    let mut runtime = Runtime::new(App {
        modal: false,
        nested: false,
    })
    .unwrap();
    render(&mut runtime);
    runtime.activate("first").unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("close"));
    assert!(visible(&runtime, "close"));
    assert_eq!(
        runtime
            .dom()
            .get(runtime.dom().root())
            .unwrap()
            .style()
            .scroll_y,
        0.
    );
}

#[test]
fn resizing_keeps_the_same_focused_control_in_view() {
    let mut runtime = Runtime::new(App {
        modal: false,
        nested: false,
    })
    .unwrap();
    runtime.render(240., 300., &mut Metrics).unwrap();
    runtime
        .dispatch(Event::FocusNext { reverse: true })
        .unwrap();
    runtime.render(240., 300., &mut Metrics).unwrap();
    assert_eq!(runtime.focused(), Some("last"));
    assert!(visible(&runtime, "last"));
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("last"));
    assert!(visible(&runtime, "last"));
}

mod field_reveal {
    use super::*;
    use surface::Rect;

    #[derive(Clone, Copy, Debug, Default)]
    enum Hint {
        #[default]
        Error,
        Help,
        Empty,
        Hidden,
        Outside,
        Flat,
        Narrow,
        Wide,
        Tall,
    }

    #[derive(Default)]
    struct Form {
        hint: Hint,
        inset: f32,
        padding: f32,
    }

    impl Application for Form {
        type Message = String;

        fn update(&mut self, _: String) {
            panic!("moving focus must leave the field unchanged");
        }

        fn view(&self) -> View<String> {
            let field = View::new(
                Node::new(Role::TextInput, "Date")
                    .id("date")
                    .invalid(!matches!(self.hint, Hint::Help))
                    .described_by_text("hint")
                    .text("2026/02/31")
                    .styled(
                        Style::column()
                            .height(Length::Px(40.))
                            .width(Length::Px(120.)),
                    ),
            )
            .on_input(|s| s);
            let (width, height) = match self.hint {
                Hint::Tall => (120., 96.),
                Hint::Flat => (120., 0.),
                Hint::Narrow => (0., 24.),
                Hint::Wide => (360., 24.),
                _ => (120., 24.),
            };
            let hint = View::new(
                Node::new(Role::Text, "")
                    .id("hint")
                    .text(if matches!(self.hint, Hint::Empty) {
                        " "
                    } else {
                        "Invalid day"
                    })
                    .styled(
                        Style::column()
                            .height(Length::Px(height))
                            .width(Length::Px(width)),
                    ),
            );
            let hint = if matches!(self.hint, Hint::Hidden) {
                hint.without_interaction(None)
            } else {
                hint
            };
            let spacer = || {
                View::new(
                    Node::new(Role::Group, "").styled(Style::column().height(Length::Px(160.))),
                )
            };
            let mut content = vec![spacer(), field];
            let sibling = if matches!(self.hint, Hint::Outside) {
                Some(hint)
            } else {
                content.push(hint);
                None
            };
            content.push(spacer());
            let panel = View::new(
                Node::new(Role::Group, "Form")
                    .id("panel")
                    .scroll_reveal_bottom_inset(self.inset)
                    .styled(
                        Style::column()
                            .height(Length::Px(100.))
                            .width(Length::Px(240.))
                            .padding(self.padding)
                            .clip(true),
                    ),
            )
            .children(content);
            View::new(Node::new(Role::Window, "Window"))
                .children(std::iter::once(panel).chain(sibling))
        }
    }

    fn focus(form: Form) -> Runtime<Form> {
        let mut rt = Runtime::new(form).unwrap();
        rt.render(320., 180., &mut Metrics).unwrap();
        rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
        rt.render(320., 180., &mut Metrics).unwrap();
        assert_eq!(rt.focused(), Some("date"));
        rt
    }

    fn bounds(rt: &Runtime<Form>, name: &str) -> Rect {
        let id = rt.dom().by_id(name).unwrap();
        rt.computed().unwrap().nodes[id.index()].bounds
    }

    #[test]
    fn reveal_scrolls_both_field_and_validation_above_the_overlay_if_they_fit() {
        for (inset, padding) in [(0., 0.), (20., 6.), (36., 0.)] {
            let mut rt = focus(Form {
                inset,
                padding,
                ..Default::default()
            });
            let field = bounds(&rt, "date");
            let error = bounds(&rt, "hint");
            assert!(field.y >= padding && field.y + field.height <= error.y);
            assert_eq!(error.y + error.height, 100. - inset - padding);
            let frame = rt.accessibility_frame().unwrap();
            assert_eq!(
                frame.description_target(rt.dom().by_id("date").unwrap()),
                rt.dom().by_id("hint")
            );
            let offset = rt.scroll_metrics("panel").unwrap().offset;
            rt.render(320., 180., &mut Metrics).unwrap();
            assert_eq!(rt.scroll_metrics("panel").unwrap().offset, offset);
        }
    }

    #[test]
    fn a_hint_that_cannot_join_the_field_does_not_shift_the_viewport() {
        for hint in [
            Hint::Help,
            Hint::Empty,
            Hint::Hidden,
            Hint::Outside,
            Hint::Flat,
            Hint::Narrow,
            Hint::Wide,
            Hint::Tall,
        ] {
            let rt = focus(Form {
                hint,
                inset: 12.,
                padding: 4.,
            });
            let field = bounds(&rt, "date");
            assert_eq!(field.y + field.height, 84., "{hint:?}");
            assert_eq!(rt.scroll_metrics("panel").unwrap().offset.0, 0.);
        }
    }

    #[test]
    fn a_shallow_viewport_drops_padding_before_clipping_the_field() {
        let rt = focus(Form {
            inset: 60.,
            padding: 6.,
            ..Default::default()
        });
        let field = bounds(&rt, "date");
        assert_eq!((field.y, field.height), (0., 40.));
        let closed = focus(Form {
            inset: 100.,
            ..Default::default()
        });
        assert_eq!(closed.scroll_metrics("panel").unwrap().offset, (0., 0.));
    }
}

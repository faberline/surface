//! What a host inside another page asks before it takes input from the page.
use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Modifiers, Runtime, ScrollInput, View};

#[derive(Clone)]
enum Message {
    Press,
    Close,
}

#[derive(Default)]
struct App {
    empty: bool,
    modal: bool,
}

fn button(id: &'static str) -> View<Message> {
    View::new(
        Node::new(Role::Button, id).id(id).styled(
            Style::default()
                .width(Length::Px(80.))
                .height(Length::Px(20.)),
        ),
    )
    .on_press(Message::Press)
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        if matches!(message, Message::Close) {
            self.modal = false;
        }
    }

    fn view(&self) -> View<Message> {
        let root = View::new(Node::new(Role::Window, "Test").styled(Style::column()));
        if self.empty {
            return root;
        }
        let list = View::new(
            Node::new(Role::Group, "List").id("list").styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(50.))
                    .clip(true),
            ),
        )
        .children([View::new(
            Node::new(Role::Group, "Rows").styled(
                Style::default()
                    .width(Length::Px(100.))
                    .height(Length::Px(150.)),
            ),
        )]);
        let modal = self.modal.then(|| {
            View::new(
                Node::new(Role::Dialog, "Modal")
                    .id("modal")
                    .styled(Style::default().fixed(Default::default())),
            )
            .modal(Message::Close)
            .children([button("inside")])
        });
        root.children(
            [list, button("first"), button("last")]
                .into_iter()
                .chain(modal),
        )
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn runtime(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    runtime
}

fn render(runtime: &mut Runtime<App>) {
    runtime.render(320., 200., &mut Metrics).unwrap();
}

fn tab(runtime: &mut Runtime<App>, reverse: bool) {
    runtime.dispatch(Event::FocusNext { reverse }).unwrap();
    render(runtime);
}

#[test]
fn tab_leaves_only_past_the_first_and_the_last_control() {
    let mut runtime = runtime(App::default());
    assert!(!runtime.tab_leaves(false), "Tab enters the app first");
    assert!(!runtime.tab_leaves(true));

    tab(&mut runtime, false);
    assert_eq!(runtime.focused(), Some("first"));
    assert!(runtime.tab_leaves(true));
    assert!(!runtime.tab_leaves(false));

    tab(&mut runtime, false);
    assert_eq!(runtime.focused(), Some("last"));
    assert!(runtime.tab_leaves(false));
    assert!(!runtime.tab_leaves(true));
}

#[test]
fn tab_leaves_an_app_without_controls_but_not_a_modal() {
    let empty = runtime(App {
        empty: true,
        ..App::default()
    });
    assert!(empty.tab_leaves(false) && empty.tab_leaves(true));

    let mut modal = runtime(App {
        modal: true,
        ..App::default()
    });
    tab(&mut modal, false);
    assert_eq!(modal.focused(), Some("inside"));
    assert!(!modal.tab_leaves(false) && !modal.tab_leaves(true));
}

fn wheel(runtime: &mut Runtime<App>, y: f32, delta: f32) -> (bool, bool) {
    let handled = runtime
        .dispatch_scroll_input(ScrollInput {
            position: (30., y),
            delta: (0., delta),
            modifiers: Modifiers::default(),
        })
        .unwrap();
    let used = runtime.scroll_input_used();
    render(runtime);
    (handled, used)
}

#[test]
fn a_wheel_at_the_end_of_the_range_is_not_used() {
    let mut runtime = runtime(App::default());
    assert_eq!(wheel(&mut runtime, 30., 60.), (true, true));
    assert_eq!(wheel(&mut runtime, 30., 60.), (true, true));
    assert_eq!(runtime.scroll_metrics("list").unwrap().offset.1, 100.);
    // The region still handles this input, but nothing moves.
    assert_eq!(wheel(&mut runtime, 30., 60.), (true, false));
    assert_eq!(wheel(&mut runtime, 30., -60.), (true, true));
    // Below the list there is nothing to scroll.
    assert!(!wheel(&mut runtime, 180., 60.).1);
}

#[test]
fn a_wheel_before_the_next_layout_keeps_the_last_answer() {
    let mut runtime = runtime(App::default());
    let input = |delta| ScrollInput {
        position: (30., 30.),
        delta: (0., delta),
        modifiers: Modifiers::default(),
    };
    assert!(runtime.dispatch_scroll_input(input(10.)).unwrap());
    assert!(runtime.scroll_input_used());
    assert!(runtime.dispatch_scroll_input(input(10.)).unwrap());
    assert!(runtime.scroll_input_used());
}

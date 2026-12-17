use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityActivationResult, AccessibilityFocusResult, Application, Runtime, View,
};

#[derive(Default)]
struct App {
    selected: Option<&'static str>,
    requests: usize,
}
impl Application for App {
    type Message = &'static str;
    fn update(&mut self, id: Self::Message) {
        self.selected = Some(id);
        self.requests += 1;
    }
    fn view(&self) -> View<Self::Message> {
        let tabs = ["one", "two", "three", "disabled", "unrelated"].map(|id| {
            let mut style = Style::default()
                .width(Length::Px(80.))
                .height(Length::Px(40.));
            style.min_width = 80.;
            View::new(
                Node::new(
                    if id == "unrelated" {
                        Role::Button
                    } else {
                        Role::Tab
                    },
                    id,
                )
                .id(id)
                .disabled(id == "disabled")
                .selected(self.selected == Some(id))
                .tab_index(0)
                .styled(style),
            )
            .on_press(id)
            .accessible_activation()
            .accessibility_scroll_into_view()
        });
        let strip = View::new(
            Node::new(Role::Group, "strip")
                .id("strip")
                .styled(Style::row().width(Length::Px(400.)).height(Length::Px(40.))),
        )
        .children(tabs);
        let viewport = View::new(
            Node::new(Role::Group, "viewport").id("viewport").styled(
                Style::column()
                    .width(Length::Px(80.))
                    .height(Length::Px(40.))
                    .clip(true),
            ),
        )
        .children([strip])
        .accessibility_scroll_pages();
        View::new(Node::new(Role::Window, "window").styled(Style::column())).children([View::new(
            Node::new(Role::TabList, "tabs")
                .id("tabs")
                .styled(Style::column().width(Length::Px(80.))),
        )
        .children([viewport])])
    }
}

#[test]
fn clipped_disabled_tab_has_semantics_without_actions_and_other_roles_stay_hidden() {
    let rt = start();
    let frame = rt.accessibility_frame().unwrap();
    let disabled = rt.dom().by_id("disabled").unwrap();
    let unrelated = rt.dom().by_id("unrelated").unwrap();
    assert!(!visible(&rt, "disabled"));
    assert!(frame.web_clipped_tab(disabled));
    assert!(frame.web_clipped_tab_focus_target(disabled).is_none());
    assert!(frame.web_clipped_tab_activation_target(disabled).is_none());
    assert!(!frame.web_clipped_tab(unrelated));
    assert!(frame.web_clipped_tab_focus_target(unrelated).is_none());
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}
fn render(rt: &mut Runtime<App>) {
    rt.render(200., 100., &mut Metrics).unwrap();
}
fn start() -> Runtime<App> {
    let mut rt = Runtime::new(App::default()).unwrap();
    render(&mut rt);
    rt
}
fn visible(rt: &Runtime<App>, name: &str) -> bool {
    let id = rt.dom().by_id(name).unwrap();
    let node = &rt.computed().unwrap().nodes[id.index()];
    let b = node.bounds.intersect(node.clip);
    b.width > 0. && b.height > 0.
}
#[test]
fn opted_in_clipped_tab_focus_and_press_reveal_and_reject_stale_tokens() {
    let mut rt = start();
    let id = rt.dom().by_id("three").unwrap();
    let frame = rt.accessibility_frame().unwrap();
    assert!(!visible(&rt, "three"));
    assert!(frame.focus_target(id).is_none());
    assert!(frame.activation_target(id).is_none());
    let focus = frame.web_clipped_tab_focus_target(id).unwrap();
    let press = frame.web_clipped_tab_activation_target(id).unwrap();
    assert_eq!(
        rt.accessibility_focus(&focus).unwrap(),
        AccessibilityFocusResult::Moved
    );
    render(&mut rt);
    assert!(visible(&rt, "three"));
    assert_eq!(rt.focused(), Some("three"));
    assert_eq!(
        rt.accessibility_activate(&press).unwrap(),
        AccessibilityActivationResult::Rejected
    );
    let mut rt = start();
    let id = rt.dom().by_id("three").unwrap();
    let press = rt
        .accessibility_frame()
        .unwrap()
        .web_clipped_tab_activation_target(id)
        .unwrap();
    assert_eq!(
        rt.accessibility_activate(&press).unwrap(),
        AccessibilityActivationResult::Activated
    );
    render(&mut rt);
    assert!(visible(&rt, "three"));
    assert_eq!(rt.app().selected, Some("three"));
    assert_eq!(rt.app().requests, 1);
    assert_eq!(
        rt.accessibility_activate(&press).unwrap(),
        AccessibilityActivationResult::Rejected
    );
    assert_eq!(rt.app().requests, 1);
}

#[test]
fn a_tab_clipped_on_the_left_can_be_revealed_but_cannot_forward_keys() {
    use surface_app::{Event, Key, KeyPress, Modifiers, ScrollTarget};
    let mut rt = start();
    assert!(rt.scroll_to("viewport", ScrollTarget::Offset { x: 160., y: 0. }));
    render(&mut rt);
    let frame = rt.accessibility_frame().unwrap();
    let first = rt.dom().by_id("one").unwrap();
    assert!(!visible(&rt, "one"));
    assert!(visible(&rt, "three"));
    assert!(!frame.web_clipped_tab(rt.dom().by_id("three").unwrap()));
    let focus = frame.web_clipped_tab_focus_target(first).unwrap();
    let press = KeyPress::new(Key::Enter, Modifiers::default());
    assert!(!rt
        .accessibility_key(&focus, &press, Event::Activate)
        .unwrap());
    assert_eq!(
        rt.accessibility_focus(&focus).unwrap(),
        AccessibilityFocusResult::Moved
    );
    render(&mut rt);
    assert!(visible(&rt, "one"));
    assert_eq!(rt.focused(), Some("one"));
    assert_eq!(rt.scroll_metrics("viewport").unwrap().offset, (0., 0.));
    assert_eq!(rt.app().requests, 0);
}

#[test]
fn horizontal_reveal_requires_a_real_tab_list_and_an_opted_in_viewport() {
    #[derive(Clone, Copy)]
    struct Strip {
        list: bool,
        pages: bool,
        tab_height: f32,
    }
    impl Application for Strip {
        type Message = ();
        fn update(&mut self, (): ()) {}
        fn view(&self) -> View<()> {
            let style = |width, height| {
                Style::column()
                    .width(Length::Px(width))
                    .height(Length::Px(height))
            };
            let tab = View::new(
                Node::new(Role::Tab, "Tab")
                    .id("t")
                    .styled(style(40., self.tab_height)),
            )
            .on_press(())
            .accessible_activation()
            .accessibility_scroll_into_view();
            let strip = View::new(
                Node::new(Role::Group, "Strip")
                    .styled(Style::row().width(Length::Px(160.)).height(Length::Px(40.))),
            )
            .children([
                View::new(Node::new(Role::Group, "").styled(style(120., 40.))),
                tab,
            ]);
            let viewport = View::new(
                Node::new(Role::Group, "Viewport")
                    .id("v")
                    .styled(style(80., 40.).clip(true)),
            )
            .children([strip]);
            let viewport = if self.pages {
                viewport.accessibility_scroll_pages()
            } else {
                viewport
            };
            let role = if self.list {
                Role::TabList
            } else {
                Role::Group
            };
            View::new(Node::new(Role::Window, "Window")).children([View::new(
                Node::new(role, "Items").id("items").styled(style(80., 40.)),
            )
            .children([viewport])])
        }
    }
    for (list, pages, tab_height, exposed) in [
        (true, true, 40., true),
        (false, true, 40., false),
        (true, false, 40., false),
        (true, true, 0., false),
    ] {
        let mut rt = Runtime::new(Strip {
            list,
            pages,
            tab_height,
        })
        .unwrap();
        rt.render(200., 90., &mut Metrics).unwrap();
        let tab = rt.dom().by_id("t").unwrap();
        let frame = rt.accessibility_frame().unwrap();
        assert_eq!(frame.web_clipped_tab(tab), exposed);
        assert_eq!(
            frame.web_clipped_tab_activation_target(tab).is_some(),
            exposed
        );
    }
}

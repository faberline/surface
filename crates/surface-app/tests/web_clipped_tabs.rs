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

use surface::{Color, ExtendedPaintOp, Node, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, DisplayContrast, EditKey, Event, Runtime,
    SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions, Theme,
    VerticalChoiceMenuAppearance, VerticalDetailMenuAppearance, VerticalMenuDetailGroup,
    VerticalMenuDetailItem, VerticalMenuGroupBoundary, VerticalMenuSelection,
};
use surface_wgpu::TextSystem;

#[derive(Clone, Copy)]
enum Message {
    Open,
    Dismiss,
    Pick,
}
struct Fixture {
    open: bool,
    measurement: CommandMenuMeasurement,
    contrast: DisplayContrast,
    boundary: VerticalMenuGroupBoundary,
}
impl Application for Fixture {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Open => self.open = true,
            Message::Dismiss => self.open = false,
            Message::Pick => {}
        }
    }
    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.measurement.advance("menu", "trigger", &frame)
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let item = |id, disabled| VerticalMenuDetailItem {
            item: CommandMenuItem {
                id,
                label: id,
                leading_icon: None,
                trailing_icon: None,
                disabled,
                on_press: Message::Pick,
            },
            description: Some("Details"),
            trailing: Some(surface_material::VerticalMenuTrailing::Label("New")),
        };
        let menu = theme.vertical_detail_menu(
            CommandMenuOptions {
                id: "menu",
                label: "Menu",
                trigger_id: "trigger",
                open: self.open,
                direction: LayoutDirection::LeftToRight,
                preferred_width: 240.,
                restore_focus_to: None,
            },
            VerticalDetailMenuAppearance {
                choice: VerticalChoiceMenuAppearance::default(),
                contrast: self.contrast,
                boundary: self.boundary,
            },
            theme.button("trigger", "Open", Message::Open),
            [
                VerticalMenuDetailGroup {
                    id: "first",
                    label: None,
                    mode: VerticalMenuSelection::Multiple {
                        checked_ids: &["enabled", "disabled"],
                    },
                    items: vec![item("enabled", false), item("disabled", true)],
                },
                VerticalMenuDetailGroup {
                    id: "second",
                    label: None,
                    mode: VerticalMenuSelection::Commands,
                    items: vec![item("command", false)],
                },
            ],
            Message::Dismiss,
            &self.measurement,
        );
        View::new(Node::new(Role::Window, "Window").styled(Style::column().padding(20.)))
            .children([menu])
    }
}
fn render(rt: &mut Runtime<Fixture>) {
    let mut fonts = TextSystem::default();
    for _ in 0..8 {
        rt.render_extended(720., 760., &mut fonts).unwrap();
        if !rt.needs_frame() {
            return;
        }
    }
    panic!("did not settle")
}
fn node<'a>(rt: &'a Runtime<Fixture>, id: &str) -> &'a Node {
    rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap()
}
fn open(contrast: DisplayContrast, boundary: VerticalMenuGroupBoundary) -> Runtime<Fixture> {
    let mut rt = Runtime::new(Fixture {
        open: false,
        measurement: CommandMenuMeasurement::default(),
        contrast,
        boundary,
    })
    .unwrap();
    render(&mut rt);
    assert!(rt.activate("trigger").unwrap());
    render(&mut rt);
    rt
}
fn palette(selected: bool) -> SystemContrastColors {
    let pair = |n| SystemColorPair {
        background: Color::rgb(n, 0, 0),
        foreground: Color::rgb(0, n, 0),
    };
    let c = SystemContrastColors::new(pair(20), pair(40), pair(60))
        .with_disabled_text(Color::rgb(0, 0, 80));
    if selected {
        c.with_selected_item(pair(100))
    } else {
        c
    }
}
#[test]
fn detail_and_divider_are_passive_and_keyboard_skips_separator() {
    let mut rt = open(DisplayContrast::Normal, VerticalMenuGroupBoundary::Divider);
    for (id, value) in [
        ("enabled-description", "Details"),
        ("enabled-trailing-label", "New"),
    ] {
        assert_eq!(node(&rt, id).text_value(), Some(value));
        assert!(!node(&rt, id).is_focusable());
    }
    assert_eq!(
        node(&rt, "enabled").description_text_target(),
        Some("enabled-description")
    );
    assert_eq!(
        rt.accessibility_frame()
            .unwrap()
            .description_target(rt.dom().by_id("enabled").unwrap()),
        rt.dom().by_id("enabled-description")
    );
    assert_eq!(node(&rt, "second-separator").role(), Role::Separator);
    assert!(!node(&rt, "second-separator").is_focusable());
    let separator = rt.dom().by_id("second-separator").unwrap();
    let frame = rt.accessibility_frame().unwrap();
    assert!(frame.node(separator).is_some());
    assert!(!frame.accepts_focus(separator));
    assert_eq!(rt.focused(), Some("enabled"));
    rt.dispatch(Event::Edit {
        key: EditKey::Down,
        extend: false,
        by_word: false,
    })
    .unwrap();
    rt.dispatch(Event::Edit {
        key: EditKey::Down,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(rt.focused(), Some("command"));
    let gap = open(DisplayContrast::Normal, VerticalMenuGroupBoundary::Gap);
    assert!(gap.dom().by_id("second-separator").is_none());
}
#[test]
fn forced_colors_use_system_pairs_and_disabled_marker() {
    for has_selected in [false, true] {
        let system = palette(has_selected);
        let mut rt = open(
            DisplayContrast::Forced(system),
            VerticalMenuGroupBoundary::Divider,
        );
        let selected = system.selected_item.unwrap_or(system.highlight);
        assert_eq!(
            node(&rt, "menu").style().background,
            system.canvas.background
        );
        assert_eq!(
            node(&rt, "menu").style().border_color,
            system.canvas.foreground
        );
        assert_eq!(
            node(&rt, "command-face").style().background,
            system.button.background
        );
        assert_eq!(
            node(&rt, "command-label").style().foreground,
            system.button.foreground
        );
        assert_eq!(
            node(&rt, "enabled-face").style().background,
            selected.background
        );
        assert_eq!(
            node(&rt, "enabled-label").style().foreground,
            selected.foreground
        );
        let gray = system.disabled_text.unwrap();
        assert_eq!(node(&rt, "disabled-label").style().foreground, gray);
        let mark = rt.computed().unwrap().nodes
            [rt.dom().by_id("disabled-leading").unwrap().index()]
        .bounds;
        let mut fonts = TextSystem::default();
        let paint = rt.render_extended(720., 760., &mut fonts).unwrap();
        assert!(paint.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color() == gray && path.rect().intersect(mark) == path.rect())));
    }
}

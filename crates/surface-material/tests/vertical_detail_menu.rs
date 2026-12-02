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
    rtl_large: bool,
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
    fn text_scale(&self) -> f32 {
        if self.rtl_large {
            2.
        } else {
            1.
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
                label: if id == "shortcut" {
                    "Export a long document title"
                } else {
                    id
                },
                leading_icon: None,
                trailing_icon: None,
                disabled,
                on_press: Message::Pick,
            },
            description: Some(if id == "shortcut" {
                "Preserve the document layout"
            } else {
                "Details"
            }),
            trailing: Some(if id == "shortcut" {
                surface_material::VerticalMenuTrailing::Label("Cmd+E")
            } else if id == "disabled-dot" {
                surface_material::VerticalMenuTrailing::Badge {
                    accessible_name: "New",
                    label: None,
                }
            } else if id == "command" || id == "disabled-badge" {
                surface_material::VerticalMenuTrailing::Badge {
                    accessible_name: "New",
                    label: Some("New"),
                }
            } else {
                surface_material::VerticalMenuTrailing::Label("New")
            }),
        };
        let menu = theme.vertical_detail_menu(
            CommandMenuOptions {
                id: "menu",
                label: "Menu",
                trigger_id: "trigger",
                open: self.open,
                direction: if self.rtl_large {
                    LayoutDirection::RightToLeft
                } else {
                    LayoutDirection::LeftToRight
                },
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
                    label: Some("Actions"),
                    mode: VerticalMenuSelection::Commands,
                    items: vec![
                        item("command", false),
                        item("disabled-badge", true),
                        item("disabled-dot", true),
                        item("shortcut", false),
                    ],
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
        rtl_large: false,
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
        assert_eq!(
            node(&rt, "second-header").style().foreground,
            system.canvas.foreground
        );
        for id in ["disabled", "disabled-badge", "disabled-dot"] {
            assert_eq!(
                node(&rt, &format!("{id}-face")).style().background,
                system.canvas.background
            );
            assert_eq!(node(&rt, &format!("{id}-label")).style().foreground, gray);
            assert_eq!(
                node(&rt, &format!("{id}-description")).style().foreground,
                gray
            );
        }
        assert_eq!(
            node(&rt, "disabled-trailing-label").style().foreground,
            gray
        );
        assert_eq!(
            node(&rt, "enabled-trailing-label").style().foreground,
            selected.foreground
        );
        assert_eq!(
            node(&rt, "command-trailing-badge").style().background,
            system.canvas.foreground
        );
        assert_eq!(
            node(&rt, "command-trailing-badge").style().foreground,
            system.canvas.background
        );
        assert_eq!(
            node(&rt, "disabled-badge-trailing-badge")
                .style()
                .background,
            system.canvas.background
        );
        assert_eq!(
            node(&rt, "disabled-badge-trailing-badge")
                .style()
                .foreground,
            gray
        );
        assert_eq!(
            node(&rt, "disabled-dot-trailing-badge").style().background,
            gray
        );
        for (id, ink) in [
            ("command-trailing-badge", system.canvas.background),
            ("disabled-badge-trailing-badge", gray),
        ] {
            let badge = rt.dom().by_id(id).unwrap();
            let text = rt
                .dom()
                .children(badge)
                .find_map(|child| {
                    let node = rt.dom().get(child).unwrap();
                    (node.text_value() == Some("New")).then_some(node)
                })
                .expect("badge text");
            assert_eq!(text.style().foreground, ink);
        }
        let mark = rt.computed().unwrap().nodes
            [rt.dom().by_id("disabled-leading").unwrap().index()]
        .bounds;
        let mut fonts = TextSystem::default();
        let paint = rt.render_extended(720., 760., &mut fonts).unwrap();
        assert!(paint.ops().iter().any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color() == gray && path.rect().intersect(mark) == path.rect())));
    }
}

#[test]
fn disabled_fallback_uses_canvas_text_when_gray_is_unavailable() {
    let colors = palette(false);
    let system = SystemContrastColors::new(colors.canvas, colors.button, colors.highlight);
    let rt = open(
        DisplayContrast::Forced(system),
        VerticalMenuGroupBoundary::Divider,
    );
    let Color(r, g, b, _) = system.canvas.foreground;
    assert_eq!(
        node(&rt, "disabled-face").style().background,
        system.canvas.background
    );
    assert_eq!(
        node(&rt, "disabled-label").style().foreground,
        Color(r, g, b, 97)
    );
}

#[test]
fn compact_large_rtl_details_reserve_the_complete_trailing_label() {
    let mut rt = Runtime::new(Fixture {
        open: false,
        measurement: CommandMenuMeasurement::default(),
        contrast: DisplayContrast::Normal,
        boundary: VerticalMenuGroupBoundary::Divider,
        rtl_large: true,
    })
    .unwrap();
    let mut fonts = TextSystem::default();
    for _ in 0..8 {
        rt.render_extended(320., 1200., &mut fonts).unwrap();
        if !rt.needs_frame() {
            break;
        }
    }
    assert!(rt.activate("trigger").unwrap());
    for _ in 0..8 {
        rt.render_extended(320., 1200., &mut fonts).unwrap();
        if !rt.needs_frame() {
            break;
        }
    }
    let bounds = |id| rt.computed().unwrap().nodes[rt.dom().by_id(id).unwrap().index()].bounds;
    let row = bounds("shortcut");
    let text = bounds("shortcut-label");
    let description = bounds("shortcut-description");
    let trailing = bounds("shortcut-trailing-label");
    assert_eq!(
        node(&rt, "shortcut-trailing-label").text_value(),
        Some("Cmd+E")
    );
    assert!(trailing.x >= row.x && trailing.x + trailing.width <= row.x + row.width);
    let trailing_node =
        &rt.computed().unwrap().nodes[rt.dom().by_id("shortcut-trailing-label").unwrap().index()];
    assert_eq!(trailing.intersect(trailing_node.clip), trailing);
    assert!(trailing.x + trailing.width <= text.x + 0.5);
    assert!(trailing.x + trailing.width <= description.x + 0.5);
    assert!(text.height > 24. && description.height > 20.);
}

use std::collections::BTreeSet;

use surface::{
    Color, Corners, DisplayList, ExtendedPaintOp, Length, Node, NodeId, PaintOp, Rect, Role, Style,
    TextMeasurer,
};
use surface_app::{
    AccessibilityActivationResult, Application, EditKey, Event, Runtime, SystemColorPair,
    SystemContrastColors, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, DividerKind, ListItem, ListLines, ListMode, ListOptions, ListStyle,
    MultiSelectListOptions, Theme, VectorIcon,
};

#[derive(Clone)]
enum Message {
    Boundary,
    Activate(&'static str),
    SetChecked { id: &'static str, checked: bool },
    Reverse,
    Remove(&'static str),
}

struct App {
    system: Option<SystemContrastColors>,
    mode: ListMode<'static>,
    checked: Option<BTreeSet<&'static str>>,
    dividers: bool,
    style: ListStyle,
    rows: Vec<&'static str>,
    direction: LayoutDirection,
    scale: f32,
    dark: bool,
    viewport: (f32, f32),
    scroll_height: f32,
    presses: Vec<&'static str>,
}

impl App {
    fn new(style: ListStyle, mode: ListMode<'static>) -> Self {
        Self {
            style,
            system: None,
            mode,
            checked: None,
            dividers: false,
            rows: vec!["a", "b", "c"],
            direction: LayoutDirection::LeftToRight,
            scale: 1.,
            dark: false,
            viewport: (400., 440.),
            scroll_height: 350.,
            presses: Vec::new(),
        }
    }
}

impl Application for App {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Boundary => {}
            Message::Activate(id) => {
                self.presses.push(id);
                if matches!(self.mode, ListMode::SingleSelect { .. }) {
                    self.mode = ListMode::SingleSelect {
                        selected_id: Some(id),
                    };
                }
            }
            Message::SetChecked { id, checked } => {
                let selected = self.checked.as_mut().unwrap();
                if checked {
                    selected.insert(id);
                } else {
                    selected.remove(id);
                }
                self.presses.push(id);
            }
            Message::Reverse => self.rows.reverse(),
            Message::Remove(id) => self.rows.retain(|row| *row != id),
        }
    }

    fn text_scale(&self) -> f32 {
        self.scale
    }

    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let icon = VectorIcon::new([[4., 3.], [20., 3.], [12., 21.]]).unwrap();
        let items = self.rows.iter().map(|&id| {
            let (headline, overline, supporting, lines) = match id {
                "a" => ("收入", None, None, ListLines::One),
                "b" => ("暫停", None, Some("待處理"), ListLines::Two),
                "c" => ("完成", Some("現況"), Some("已經審核"), ListLines::Three),
                "long" => (
                    "這個很長的專案名稱會在窄視窗內依照可用寬度換行",
                    Some("工作狀態"),
                    Some("完整的說明可從無障礙介面取得"),
                    ListLines::Three,
                ),
                _ => ("無法開啟", None, None, ListLines::One),
            };
            ListItem {
                id,
                headline,
                overline,
                supporting,
                leading: Some(&icon),
                trailing: Some(if id == "long" {
                    "這是一個較長的狀態標籤"
                } else {
                    "今天"
                }),
                lines,
                disabled: id == "b",
                on_activate: (id != "missing").then(|| match &self.checked {
                    Some(selected) => Message::SetChecked {
                        id,
                        checked: !selected.contains(id),
                    },
                    None => Message::Activate(id),
                }),
            }
        });
        let list = if let Some(selected) = &self.checked {
            let options = MultiSelectListOptions {
                id: "list",
                name: "專案",
                style: self.style,
                direction: self.direction,
                is_selected: &|id| selected.contains(id),
            };
            if let Some(colors) = self.system {
                theme.multi_select_list_with_system_colors(options, items, colors)
            } else {
                theme.multi_select_list(options, items)
            }
        } else {
            let options = ListOptions {
                id: "list",
                name: "專案",
                style: self.style,
                mode: self.mode,
                direction: self.direction,
            };
            if let Some(colors) = self.system {
                theme.list_with_system_colors(options, items, colors)
            } else if self.dividers {
                theme.list_with_dividers(options, items, |id| match id {
                    "a" => Some(("first-rule", DividerKind::Inset)),
                    "c" => Some(("tail-rule", DividerKind::Full)),
                    _ => None,
                })
            } else {
                theme.list(options, items)
            }
        };
        let boundary = |id| {
            View::new(
                Node::new(Role::Button, id)
                    .id(id)
                    .styled(Style::row().height(Length::Px(36.))),
            )
            .on_press(Message::Boundary)
        };
        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Percent(1.))))
            .children([
                boundary("before"),
                View::new(
                    Node::new(Role::Group, "捲動區").id("scroll").styled(
                        Style::column()
                            .height(Length::Px(self.scroll_height))
                            .clip(true),
                    ),
                )
                .children([list])
                .accessibility_scroll_pages(),
                boundary("after"),
            ])
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, value: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let natural = value.chars().count() as f32 * size;
        let line_width = width.map_or(natural, |width| width.min(natural));
        let count = (natural / line_width.max(1.)).ceil().max(1.);
        (line_width, size * 1.5 * count)
    }
}

fn runtime(app: App) -> Runtime<App> {
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    runtime
}

fn render(runtime: &mut Runtime<App>) -> DisplayList {
    let (width, height) = runtime.app().viewport;
    runtime.render(width, height, &mut Metrics).unwrap()
}

fn id(runtime: &Runtime<App>, key: &str) -> NodeId {
    runtime.dom().by_id(key).unwrap()
}

fn node<'a>(runtime: &'a Runtime<App>, key: &str) -> &'a Node {
    runtime.dom().get(id(runtime, key)).unwrap()
}

fn bounds(runtime: &Runtime<App>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[id(runtime, key).index()].bounds
}

fn tab(runtime: &mut Runtime<App>, reverse: bool, expected: &str) {
    assert!(runtime.dispatch(Event::FocusNext { reverse }).unwrap());
    render(runtime);
    assert_eq!(runtime.focused(), Some(expected));
}

fn navigate(runtime: &mut Runtime<App>, key: EditKey, expected: &str) {
    assert!(runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false
        })
        .unwrap());
    render(runtime);
    assert_eq!(runtime.focused(), Some(expected));
}

fn tap(runtime: &mut Runtime<App>, x: f32, y: f32) {
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(runtime);
}

#[test]
fn all_list_styles_keep_row_minimums_gaps_and_exact_resting_corners() {
    for (style, corners, gap, icon_size, end_inset) in [
        (ListStyle::Baseline, [shape::NONE; 3], 0., 24., 24.),
        (ListStyle::Standard, [shape::EXTRA_SMALL; 3], 0., 20., 16.),
        (
            ListStyle::Segmented,
            [
                Corners::new(16., 16., 4., 4.),
                shape::EXTRA_SMALL,
                Corners::new(4., 4., 16., 16.),
            ],
            2.,
            20.,
            16.,
        ),
    ] {
        let runtime = runtime(App::new(style, ListMode::Passive));
        assert_eq!(node(&runtime, "list").role(), Role::List);
        for ((key, height), corners) in ["a", "b", "c"]
            .into_iter()
            .zip([56., 72., 88.])
            .zip(corners)
        {
            let row = bounds(&runtime, key);
            assert_eq!((row.width, row.height), (400., height), "{style:?} {key}");
            let item = node(&runtime, key);
            assert_eq!(item.role(), Role::ListItem);
            assert_eq!(item.style().corner_radii(), corners);
            assert!(!item.is_focusable());
            let leading = bounds(&runtime, &format!("{key}-leading"));
            let trailing = bounds(&runtime, &format!("{key}-trailing"));
            assert_eq!(
                (leading.x - row.x, leading.width, leading.height),
                (16., icon_size, icon_size)
            );
            let first_line = if key == "c" { "overline" } else { "headline" };
            let copy = bounds(&runtime, &format!("{key}-{first_line}"));
            let (slot_gap, top_inset) = if style == ListStyle::Baseline {
                (16., 12.)
            } else {
                (12., 10.)
            };
            assert_eq!(copy.x - leading.x - leading.width, slot_gap);
            if key == "c" {
                assert_eq!(leading.y - row.y, top_inset);
            }
            assert_eq!(row.x + row.width - trailing.x - trailing.width, end_inset);
        }
        assert_eq!(bounds(&runtime, "b").y - bounds(&runtime, "a").y - 56., gap);
        assert_eq!(bounds(&runtime, "c").y - bounds(&runtime, "b").y - 72., gap);
        assert_eq!(
            node(&runtime, "c-headline").style().font_size,
            typography::BODY_LARGE.font_size
        );
        assert_eq!(
            node(&runtime, "c-supporting").style().font_size,
            typography::BODY_MEDIUM.font_size
        );
        assert_eq!(
            node(&runtime, "c-overline").style().font_size,
            typography::LABEL_SMALL.font_size
        );
        let frame = runtime.accessibility_frame().unwrap();
        assert_eq!(
            frame.node(id(&runtime, "c-headline")).unwrap().node.name(),
            "完成"
        );
        assert!(frame.node(id(&runtime, "c-leading")).is_none());
    }
    let mut app = App::new(ListStyle::Segmented, ListMode::Passive);
    app.rows.truncate(1);
    assert_eq!(
        node(&runtime(app), "a").style().corner_radii(),
        shape::LARGE
    );
}

#[test]
fn single_select_separates_focus_activation_and_controlled_selection() {
    let mut app = App::new(
        ListStyle::Segmented,
        ListMode::SingleSelect {
            selected_id: Some("c"),
        },
    );
    app.rows.push("missing");
    let mut runtime = runtime(app);
    assert_eq!(node(&runtime, "list").role(), Role::RadioGroup);
    assert_eq!(node(&runtime, "c").role(), Role::Radio);
    assert_eq!(node(&runtime, "c").name(), "完成");
    assert_eq!(node(&runtime, "c").is_checked(), Some(true));
    assert_eq!(
        node(&runtime, "c").style().background,
        Theme::light().colors.secondary_container
    );
    assert_eq!(node(&runtime, "c").style().corner_radii(), shape::LARGE);
    assert_eq!(node(&runtime, "a").is_checked(), Some(false));
    assert!(node(&runtime, "b").is_disabled());
    assert!(node(&runtime, "missing").is_disabled());
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(
        frame.description_target(id(&runtime, "c")),
        Some(id(&runtime, "c-supporting"))
    );
    assert_eq!(
        frame
            .node(id(&runtime, "c-supporting"))
            .unwrap()
            .node
            .name(),
        "已經審核"
    );
    assert!(frame.node(id(&runtime, "c-headline")).is_none());
    assert!(frame.node(id(&runtime, "c-mark")).is_none());
    assert!(frame.activation_target(id(&runtime, "b")).is_none());
    assert!(frame.focus_target(id(&runtime, "missing")).is_none());
    tab(&mut runtime, false, "before");
    tab(&mut runtime, false, "c");
    navigate(&mut runtime, EditKey::Right, "a");
    navigate(&mut runtime, EditKey::Left, "c");
    navigate(&mut runtime, EditKey::Up, "a");
    navigate(&mut runtime, EditKey::Up, "c");
    navigate(&mut runtime, EditKey::Home, "a");
    navigate(&mut runtime, EditKey::End, "c");
    assert!(runtime.app().presses.is_empty());
    assert_eq!(node(&runtime, "c").is_checked(), Some(true));
    tab(&mut runtime, false, "after");
    tab(&mut runtime, true, "c");
    navigate(&mut runtime, EditKey::Down, "a");
    assert!(runtime.dispatch(Event::Activate).unwrap());
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["a"]);
    assert_eq!(node(&runtime, "a").is_checked(), Some(true));
    assert_eq!(node(&runtime, "c").is_checked(), Some(false));
    runtime.apply(Message::Reverse).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("a"));
    runtime.apply(Message::Remove("a")).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("c"));
    assert_eq!(runtime.app().presses, ["a"]);
}

#[test]
fn action_uses_one_named_button_and_keeps_gap_and_clipped_content_inert() {
    let mut app = App::new(ListStyle::Segmented, ListMode::Action);
    app.scroll_height = 80.;
    let mut runtime = runtime(app);
    let parent = node(&runtime, "a").parent().unwrap();
    assert_eq!(runtime.dom().get(parent).unwrap().role(), Role::ListItem);
    assert_eq!(node(&runtime, "a").role(), Role::Button);
    assert_eq!(node(&runtime, "a").name(), "收入");
    assert_eq!(node(&runtime, "a").is_checked(), None);
    let a = bounds(&runtime, "a");
    tap(&mut runtime, a.x + 1., a.y + 1.);
    assert_eq!(runtime.app().presses, ["a"]);
    tap(&mut runtime, a.x + 40., a.y + a.height + 1.);
    let c = bounds(&runtime, "c");
    tap(&mut runtime, c.x + 40., c.y + 10.);
    assert_eq!(runtime.app().presses, ["a"]);
    tab(&mut runtime, false, "before");
    tab(&mut runtime, false, "a");
    navigate(&mut runtime, EditKey::Down, "c");
    assert!(runtime.scroll_metrics("scroll").unwrap().offset.1 > 0.);
    let press = runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(id(&runtime, "c"))
        .unwrap();
    runtime.accessibility_activate(&press).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["a", "c"]);
}

#[test]
fn decorative_divider_keeps_interactive_rows_in_one_named_list() {
    let mut app = App::new(ListStyle::Baseline, ListMode::Action);
    app.rows = vec!["a", "c"];
    app.direction = LayoutDirection::RightToLeft;
    app.dividers = true;
    let mut runtime = runtime(app);
    let first = bounds(&runtime, "a");
    let rule = bounds(&runtime, "first-rule");
    let last = bounds(&runtime, "c");
    assert_eq!(rule.x, first.x);
    assert_eq!(rule.width, first.width - 16.);
    assert_eq!(rule.y, first.y + first.height);
    assert_eq!(rule.height, 1.);
    assert_eq!(last.y, rule.y + rule.height);
    assert!(runtime.dom().by_id("tail-rule").is_none());

    let frame = runtime.accessibility_frame().unwrap();
    let list = id(&runtime, "list");
    assert_eq!(frame.node(list).unwrap().node.name(), "專案");
    for item in ["a", "c"] {
        let row = node(&runtime, item).parent().unwrap();
        assert_eq!(runtime.dom().get(row).unwrap().parent(), Some(list));
    }
    assert!(frame.node(id(&runtime, "first-rule")).is_none());

    tap(&mut runtime, rule.x + 1., rule.y + 0.5);
    assert!(runtime.app().presses.is_empty());
    tab(&mut runtime, false, "before");
    tab(&mut runtime, false, "a");
    navigate(&mut runtime, EditKey::Down, "c");
    assert!(runtime.dispatch(Event::Activate).unwrap());
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["c"]);
    tab(&mut runtime, false, "after");
}

#[test]
fn compact_rtl_contains_wrapped_copy_and_mirrors_the_typed_slots() {
    let mut app = App::new(ListStyle::Segmented, ListMode::Action);
    app.rows = vec!["long"];
    app.viewport = (320., 480.);
    app.direction = LayoutDirection::RightToLeft;
    app.scale = 2.;
    app.dark = true;
    let runtime = runtime(app);
    let row = bounds(&runtime, "long");
    let headline = bounds(&runtime, "long-headline");
    let supporting = bounds(&runtime, "long-supporting");
    let leading = bounds(&runtime, "long-leading");
    let trailing = bounds(&runtime, "long-trailing");
    assert_eq!(row.width, 320.);
    assert!(row.height > 88.);
    assert!(headline.height > 48.);
    assert!(supporting.height > 40.);
    for child in [headline, supporting, leading, trailing] {
        assert_eq!(child.intersect(row), child);
    }
    assert!(trailing.x + trailing.width < headline.x);
    assert!(headline.x + headline.width < leading.x);
    assert_eq!(row.x + row.width - leading.x - leading.width, 16.);
    assert_eq!(leading.y - row.y, 10.);
    assert_eq!(
        node(&runtime, "long").style().background,
        Theme::dark().colors.surface
    );
}

#[test]
fn expressive_live_corners_and_focus_stroke_share_the_row_geometry() {
    let mut runtime = runtime(App::new(ListStyle::Segmented, ListMode::Action));
    let row = bounds(&runtime, "a");
    let fill = Theme::light().colors.surface;
    let colors = Theme::light().colors;
    let x = row.x + row.width / 2.;
    let y = row.y + row.height / 2.;
    let surface_radius = |list: &DisplayList, radius| {
        assert!(list.ops.iter().any(|op| matches!(op, PaintOp::Quad {
            rect, radius: shown, color, ..
        } if *rect == row && *shown == radius && *color == fill)));
    };
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    surface_radius(&render(&mut runtime), 12.);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    surface_radius(&render(&mut runtime), 16.);
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    runtime.dispatch(Event::PointerLeave).unwrap();
    tab(&mut runtime, false, "after");
    tab(&mut runtime, true, "a");
    let list = render(&mut runtime);
    surface_radius(&list, 16.);
    assert!(list.ops.iter().any(|op| matches!(op, PaintOp::Stroke {
        rect, clip, radius: 16., width: 3., color,
    } if *rect == row && *clip == bounds(&runtime, "scroll") && *color == colors.secondary)));
    let Color(r, g, b, _) = colors.on_surface;
    assert!(list.ops.iter().any(|op| matches!(op, PaintOp::Quad {
        rect, radius: 16., color, ..
    } if *rect == row && *color == Color(r, g, b, 26))));
}

#[test]
fn baseline_focus_rounds_the_stroke_without_rounding_the_row_fill() {
    let mut runtime = runtime(App::new(ListStyle::Baseline, ListMode::Action));
    tab(&mut runtime, false, "before");
    tab(&mut runtime, false, "a");
    let row = bounds(&runtime, "a");
    let colors = Theme::light().colors;
    let Color(r, g, b, _) = colors.on_surface;
    let list = render(&mut runtime);
    assert!(list.ops.iter().any(|op| matches!(op, PaintOp::Quad {
        rect, radius: 0., color, ..
    } if *rect == row && *color == Color(r, g, b, 26))));
    assert!(list.ops.iter().any(|op| matches!(op, PaintOp::Stroke {
        rect, radius: 16., width: 3., color, ..
    } if *rect == row && *color == colors.secondary)));
}

#[test]
fn expressive_list_hover_and_press_move_the_complete_row_outline() {
    let mut runtime = runtime(App::new(ListStyle::Segmented, ListMode::Action));
    let row = bounds(&runtime, "a");
    let colors = Theme::light().colors;
    let Color(r, g, b, _) = colors.on_surface;
    let x = row.x + row.width / 2.;
    let y = row.y + row.height / 2.;
    let resting = Corners::new(16., 16., 4., 4.);
    let painted = |list: &DisplayList, expected_ink| {
        list.ops.iter().find_map(|operation| match operation {
            PaintOp::Shape {
                rect,
                corners,
                color,
                ..
            } if *rect == row && *color == expected_ink => Some(*corners),
            PaintOp::Quad {
                rect,
                radius,
                color,
                ..
            } if *rect == row && *color == expected_ink => Some(Corners::all(*radius)),
            _ => None,
        })
    };

    runtime.set_time(0.);
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(resting)
    );
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(resting)
    );
    assert!(runtime.needs_frame());
    runtime.set_time(100.);
    let midway = render(&mut runtime);
    let hover = painted(&midway, colors.surface).unwrap();
    assert!(hover.top_left > 12. && hover.top_left < resting.top_left);
    assert!(hover.bottom_left > resting.bottom_left && hover.bottom_left < 12.);
    assert_eq!(painted(&midway, Color(r, g, b, 20)), Some(hover));
    assert_eq!(node(&runtime, "a").style().corner_radii(), resting);
    assert_eq!(bounds(&runtime, "a"), row);

    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    let press_start = render(&mut runtime);
    assert_eq!(painted(&press_start, colors.surface), Some(hover));
    assert_eq!(painted(&press_start, Color(r, g, b, 26)), Some(hover));
    runtime.set_time(200.);
    let press_half = render(&mut runtime);
    let press = painted(&press_half, colors.surface).unwrap();
    assert!(press.top_left > hover.top_left && press.top_left < 16.);
    assert_eq!(painted(&press_half, Color(r, g, b, 26)), Some(press));
    assert!(runtime.app().presses.is_empty());

    runtime.set_reduced_motion(true);
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(shape::LARGE)
    );
    assert!(!runtime.needs_frame());
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(shape::MEDIUM)
    );
    runtime.dispatch(Event::PointerLeave).unwrap();
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(resting)
    );
    assert_eq!(runtime.app().presses, ["a"]);

    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    assert_eq!(
        painted(&render(&mut runtime), colors.surface),
        Some(shape::LARGE)
    );
    runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap();
    let released = render(&mut runtime);
    assert_eq!(painted(&released, colors.surface), Some(resting));
    assert!(!released.ops.iter().any(|op| matches!(op, PaintOp::Stroke {
        rect, color, ..
    } if *rect == row && *color == colors.secondary)));
    assert_eq!(runtime.focused(), Some("a"));
    assert_eq!(runtime.app().presses, ["a", "a"]);
}

#[test]
fn selected_list_icons_change_ink_with_interaction_and_keep_label_ink() {
    let mut runtime = runtime(App::new(
        ListStyle::Standard,
        ListMode::SingleSelect {
            selected_id: Some("a"),
        },
    ));
    let colors = Theme::light().colors;
    let row = bounds(&runtime, "a");
    let leading = bounds(&runtime, "a-leading");
    let mark = bounds(&runtime, "a-mark");
    let verify_ink = |runtime: &mut Runtime<App>, icon_ink| {
        let frame = runtime.render_extended(400., 440., &mut Metrics).unwrap();
        for icon in [leading, mark] {
            assert!(frame.ops().iter().any(|op| matches!(op,
                ExtendedPaintOp::FillPath(path)
                    if path.rect().intersect(icon) == path.rect() && path.color() == icon_ink
            )));
        }
        assert_eq!(
            node(runtime, "a-headline").style().foreground,
            colors.on_secondary_container
        );
    };
    verify_ink(&mut runtime, colors.on_secondary_container);
    runtime
        .dispatch(Event::PointerMove {
            x: row.x + row.width / 2.,
            y: row.y + row.height / 2.,
        })
        .unwrap();
    verify_ink(&mut runtime, colors.on_surface);
}

#[test]
fn multi_select_keeps_independent_checks_and_one_accessible_press_per_row() {
    let mut app = App::new(ListStyle::Segmented, ListMode::Passive);
    app.checked = Some(BTreeSet::from(["b", "c"]));
    app.rows.push("missing");
    let mut runtime = runtime(app);
    let group = node(&runtime, "list");
    assert_eq!(group.role(), Role::Group);
    assert!(group.uses_web_multiselect_listbox_semantics());
    for (key, checked) in [("a", false), ("b", true), ("c", true), ("missing", false)] {
        let row = node(&runtime, key);
        assert_eq!(row.parent(), Some(id(&runtime, "list")));
        assert_eq!(row.role(), Role::Checkbox);
        assert!(row.uses_web_multiselect_listbox_semantics());
        assert_eq!(row.is_checked(), Some(checked));
        let bounds = bounds(&runtime, key);
        assert!(bounds.width >= 48. && bounds.height >= 48.);
    }
    let frame = runtime.accessibility_frame().unwrap();
    assert_eq!(frame.node(id(&runtime, "c")).unwrap().node.name(), "完成");
    assert_eq!(
        frame.description_target(id(&runtime, "c")),
        Some(id(&runtime, "c-supporting"))
    );
    assert!(frame.node(id(&runtime, "c-mark")).is_none());
    for key in ["b", "missing"] {
        assert!(node(&runtime, key).is_disabled());
        assert!(frame.focus_target(id(&runtime, key)).is_none());
        assert!(frame.activation_target(id(&runtime, key)).is_none());
    }
    tab(&mut runtime, false, "before");
    tab(&mut runtime, false, "c");
    navigate(&mut runtime, EditKey::Up, "a");
    navigate(&mut runtime, EditKey::Up, "c");
    navigate(&mut runtime, EditKey::Down, "a");
    assert!(runtime.app().presses.is_empty());
    assert_eq!(node(&runtime, "a").is_checked(), Some(false));
    assert_eq!(node(&runtime, "c").is_checked(), Some(true));

    let marker = bounds(&runtime, "a-mark");
    tap(&mut runtime, marker.x + 9., marker.y + 9.);
    assert_eq!(runtime.app().presses, ["a"]);
    assert_eq!(bounds(&runtime, "a-mark"), marker);
    for checked in ["a", "b", "c"] {
        assert_eq!(node(&runtime, checked).is_checked(), Some(true));
    }
    let pressed = runtime
        .accessibility_frame()
        .unwrap()
        .activation_target(id(&runtime, "a"))
        .unwrap();
    assert_eq!(
        runtime.accessibility_activate(&pressed).unwrap(),
        AccessibilityActivationResult::Activated
    );
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["a", "a"]);
    assert_eq!(node(&runtime, "a").is_checked(), Some(false));
    assert_eq!(node(&runtime, "b").is_checked(), Some(true));
    assert_eq!(node(&runtime, "c").is_checked(), Some(true));
    runtime.apply(Message::Reverse).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("a"));
    runtime.apply(Message::Remove("a")).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("c"));
    assert_eq!(runtime.app().presses, ["a", "a"]);
}

#[test]
fn multi_select_keeps_18_dp_checkbox_tokens_and_wrapped_rows_in_compact_rtl() {
    for style in [
        ListStyle::Baseline,
        ListStyle::Standard,
        ListStyle::Segmented,
    ] {
        let mut app = App::new(style, ListMode::Passive);
        app.checked = Some(BTreeSet::from(["b", "long"]));
        app.rows = vec!["a", "b", "long"];
        app.viewport = (320., 640.);
        app.scroll_height = 550.;
        app.direction = LayoutDirection::RightToLeft;
        app.dark = true;
        app.scale = 2.;
        let mut runtime = runtime(app);
        let paint = runtime.render_extended(320., 640., &mut Metrics).unwrap();
        let colors = Theme::dark().colors;
        let Color(r, g, b, _) = colors.on_surface;
        let disabled_ink = Color(r, g, b, 97);
        let row = bounds(&runtime, "long");
        let headline = bounds(&runtime, "long-headline");
        assert_eq!(row.width, 320.);
        assert!(row.height > 88.);
        assert!(headline.height > 48.);
        let checked = bounds(&runtime, "long-mark");
        let unchecked = bounds(&runtime, "a-mark");
        let disabled = bounds(&runtime, "b-mark");
        for mark in [checked, unchecked, disabled] {
            assert_eq!((mark.width, mark.height), (18., 18.));
            assert_eq!(
                mark.x,
                if style == ListStyle::Baseline {
                    24.
                } else {
                    16.
                }
            );
        }
        assert!(checked.x + checked.width < headline.x);
        assert!(headline.x + headline.width < bounds(&runtime, "long-leading").x);
        assert_eq!(checked.intersect(row), checked);
        assert_eq!(
            node(&runtime, "long").style().background,
            colors.secondary_container
        );
        assert_eq!(node(&runtime, "b").style().background, disabled_ink);
        for (mark, color) in [(checked, colors.primary), (disabled, disabled_ink)] {
            assert!(paint.ops().iter().any(|op| matches!(op,
                ExtendedPaintOp::Legacy(PaintOp::Quad { rect, radius: 2., color: ink, .. })
                    if *rect == mark && *ink == color
            )));
        }
        assert!(paint.ops().iter().any(|op| matches!(op,
            ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, radius: 2., width: 2., color, .. })
                if *rect == unchecked && *color == colors.on_surface_variant
        )));
        for (mark, ink) in [(checked, colors.on_primary), (disabled, colors.surface)] {
            assert!(paint.ops().iter().any(|op| matches!(op,
                ExtendedPaintOp::FillPath(path)
                    if path.rect().intersect(mark) == path.rect() && path.color() == ink
            )));
        }
        assert!(!paint.ops().iter().any(|op| matches!(op,
            ExtendedPaintOp::FillPath(path) if path.rect().intersect(unchecked) == path.rect()
        )));
    }
}

#[test]
fn system_colors_follow_the_row_backing_and_selection() {
    let pair = |background, foreground| SystemColorPair {
        background,
        foreground,
    };
    let colors = SystemContrastColors::new(
        pair(Color(1, 2, 3, 255), Color(4, 5, 6, 255)),
        pair(Color(7, 8, 9, 255), Color(10, 11, 12, 255)),
        pair(Color(13, 14, 15, 255), Color(16, 17, 18, 255)),
    )
    .with_disabled_text(Color(19, 20, 21, 255));
    for mode in [
        ListMode::Passive,
        ListMode::Action,
        ListMode::SingleSelect {
            selected_id: Some("a"),
        },
    ] {
        let mut app = App::new(ListStyle::Standard, mode);
        app.system = Some(colors);
        let runtime = runtime(app);
        let (background, ink) = match mode {
            ListMode::Passive => (colors.canvas.background, colors.canvas.foreground),
            ListMode::Action => (colors.button.background, colors.button.foreground),
            ListMode::SingleSelect { .. } => {
                (colors.highlight.background, colors.highlight.foreground)
            }
        };
        assert_eq!(node(&runtime, "a").style().background, background);
        assert_eq!(node(&runtime, "a-headline").style().foreground, ink);
        assert_eq!(
            node(&runtime, "b").style().background,
            colors.canvas.background
        );
        assert_eq!(
            node(&runtime, "b-headline").style().foreground,
            colors.disabled_text.unwrap()
        );
    }
    let mut app = App::new(ListStyle::Standard, ListMode::Action);
    app.system = Some(colors);
    app.checked = Some(BTreeSet::from(["a", "b"]));
    let runtime = runtime(app);
    assert_eq!(
        node(&runtime, "a-mark").style().background,
        colors.highlight.foreground
    );
    assert_eq!(
        node(&runtime, "b-mark").style().background,
        colors.disabled_text.unwrap()
    );
}

use std::collections::BTreeSet;

use surface::{
    Color, Corners, DisplayList, Length, Node, NodeId, PaintOp, Rect, Role, Style, TextMeasurer,
};
use surface_app::{
    Application, DisplayContrast, Event, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, ListItem, ListLines, ListMode, ListOptions, ListStyle, ListTrailing,
    MultiSelectListOptions, RichListItem, Theme, VectorIcon,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Message {
    Boundary,
    Activate(&'static str),
    SetChecked { id: &'static str, checked: bool },
}

#[derive(Clone)]
struct RowSpec {
    id: &'static str,
    headline: &'static str,
    supporting: Option<&'static str>,
    plain_trailing: Option<&'static str>,
    rich_trailing: Option<ListTrailing<'static>>,
    lines: ListLines,
    disabled: bool,
}

struct App {
    style: ListStyle,
    mode: ListMode<'static>,
    checked: Option<BTreeSet<&'static str>>,
    direction: LayoutDirection,
    dark: bool,
    contrast: DisplayContrast,
    system: Option<SystemContrastColors>,
    viewport: (f32, f32),
    rows: Vec<RowSpec>,
    presses: Vec<&'static str>,
}

impl App {
    fn new(style: ListStyle, mode: ListMode<'static>, rows: Vec<RowSpec>) -> Self {
        Self {
            style,
            mode,
            checked: None,
            direction: LayoutDirection::LeftToRight,
            dark: false,
            contrast: DisplayContrast::default(),
            system: None,
            viewport: (420., 480.),
            rows,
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
        }
    }

    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let icon = VectorIcon::new([[4., 3.], [20., 3.], [12., 21.]]).unwrap();
        let items = self.rows.iter().map(|spec| {
            let base = ListItem {
                id: spec.id,
                headline: spec.headline,
                overline: None,
                supporting: spec.supporting,
                leading: Some(&icon),
                trailing: spec.plain_trailing,
                lines: spec.lines,
                disabled: spec.disabled,
                on_activate: Some(match &self.checked {
                    Some(selected) => Message::SetChecked {
                        id: spec.id,
                        checked: !selected.contains(spec.id),
                    },
                    None => Message::Activate(spec.id),
                }),
            };
            let item = RichListItem::new(base);
            match spec.rich_trailing {
                Some(trailing) => item.with_trailing(trailing),
                None => item,
            }
        });
        let list = if let Some(selected) = &self.checked {
            let options = MultiSelectListOptions {
                id: "list",
                name: "Files",
                style: self.style,
                direction: self.direction,
                is_selected: &|id| selected.contains(id),
            };
            if let Some(colors) = self.system {
                theme.multi_select_rich_list_with_system_colors(options, items, colors)
            } else {
                theme.multi_select_rich_list(options, items)
            }
        } else {
            let options = ListOptions {
                id: "list",
                name: "Files",
                style: self.style,
                mode: self.mode,
                direction: self.direction,
            };
            if let Some(colors) = self.system {
                theme.rich_list_with_system_colors(options, items, colors)
            } else if self.contrast != DisplayContrast::default() {
                theme.rich_list_with_display_contrast(options, items, self.contrast)
            } else {
                theme.rich_list(options, items)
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
            .children([boundary("before"), list, boundary("after")])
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

    fn measure_text(
        &mut self,
        value: &str,
        style: &surface::TextStyle,
        width: Option<f32>,
    ) -> (f32, f32) {
        let natural = value.chars().count() as f32 * (style.font_size * 0.6 + style.letter_spacing);
        let line_width = width.map_or(natural, |width| width.min(natural));
        let count = (natural / line_width.max(1.)).ceil().max(1.);
        (line_width, style.line_height_px() * count)
    }
}

fn render(runtime: &mut Runtime<App>) -> DisplayList {
    let (w, h) = runtime.app().viewport;
    runtime.render(w, h, &mut Metrics).unwrap()
}

fn id(runtime: &Runtime<App>, key: &str) -> NodeId {
    runtime
        .dom()
        .by_id(key)
        .unwrap_or_else(|| panic!("missing node {key}"))
}

fn node<'a>(runtime: &'a Runtime<App>, key: &str) -> &'a Node {
    runtime.dom().get(id(runtime, key)).unwrap()
}

fn bounds(runtime: &Runtime<App>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[id(runtime, key).index()].bounds
}

fn center(rect: Rect) -> (f32, f32) {
    (rect.x + rect.width / 2., rect.y + rect.height / 2.)
}

fn click(runtime: &mut Runtime<App>, rect: Rect) {
    let (x, y) = center(rect);
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
}

fn sample_rows() -> Vec<RowSpec> {
    vec![
        RowSpec {
            id: "tag-normal",
            headline: "Cargo.toml",
            supporting: Some("Workspace manifest"),
            plain_trailing: None,
            rich_trailing: Some(ListTrailing::Tag("New file")),
            lines: ListLines::Two,
            disabled: false,
        },
        RowSpec {
            id: "tag-selected",
            headline: "README.md",
            supporting: None,
            plain_trailing: None,
            rich_trailing: Some(ListTrailing::Tag("Modified")),
            lines: ListLines::One,
            disabled: false,
        },
        RowSpec {
            id: "tag-disabled",
            headline: "Cargo.lock",
            supporting: None,
            plain_trailing: None,
            rich_trailing: Some(ListTrailing::Tag("Ignored")),
            lines: ListLines::One,
            disabled: true,
        },
        RowSpec {
            id: "badge-labeled",
            headline: "Diagnostics",
            supporting: None,
            plain_trailing: None,
            rich_trailing: Some(ListTrailing::Badge {
                accessible_name: "3 warnings",
                label: Some("3"),
            }),
            lines: ListLines::One,
            disabled: false,
        },
        RowSpec {
            id: "badge-dot",
            headline: "Updates",
            supporting: Some("Background sync"),
            plain_trailing: None,
            rich_trailing: Some(ListTrailing::Badge {
                accessible_name: "New update available",
                label: None,
            }),
            lines: ListLines::Two,
            disabled: false,
        },
        RowSpec {
            id: "tag-blank",
            headline: "Empty tag row",
            supporting: None,
            plain_trailing: Some("ignored plain"),
            rich_trailing: Some(ListTrailing::Tag("   ")),
            lines: ListLines::One,
            disabled: false,
        },
    ]
}

#[test]
fn tag_geometry_colors_and_states_match_spec() {
    for style in [
        ListStyle::Baseline,
        ListStyle::Standard,
        ListStyle::Segmented,
    ] {
        let mut runtime = Runtime::new(App::new(
            style,
            ListMode::SingleSelect {
                selected_id: Some("tag-selected"),
            },
            sample_rows(),
        ))
        .unwrap();
        render(&mut runtime);

        let theme = Theme::light();
        let end_inset = if style == ListStyle::Baseline {
            24.
        } else {
            16.
        };

        // Normal tag: 20px high, 4px corners, Secondary Container / On Secondary Container.
        let normal_face = node(&runtime, "tag-normal-trailing-face");
        let normal_label = node(&runtime, "tag-normal-trailing");
        let normal_face_rect = bounds(&runtime, "tag-normal-trailing-face");
        let normal_label_rect = bounds(&runtime, "tag-normal-trailing");
        let normal_row = bounds(&runtime, "tag-normal");
        assert_eq!(normal_face_rect.height, 20.);
        assert_eq!(normal_face.style().corner_radii(), Corners::all(4.));
        assert_eq!(
            normal_face.style().background,
            theme.colors.secondary_container
        );
        assert_eq!(
            normal_label.style().foreground,
            theme.colors.on_secondary_container
        );
        assert_eq!(normal_label.style().text_style(), typography::LABEL_SMALL);
        assert!((normal_label_rect.x - normal_face_rect.x - 8.).abs() <= 0.5);
        assert!(
            ((normal_face_rect.x + normal_face_rect.width)
                - (normal_label_rect.x + normal_label_rect.width)
                - 8.)
                .abs()
                <= 0.5
        );
        assert!((normal_label_rect.y - normal_face_rect.y - 2.).abs() <= 0.5);
        // Centered vertically in the row.
        assert!(
            ((normal_face_rect.y + normal_face_rect.height / 2.)
                - (normal_row.y + normal_row.height / 2.))
                .abs()
                <= 0.5
        );
        // Placed at trailing end before the selection mark.
        let mark = bounds(&runtime, "tag-normal-mark");
        assert!(normal_face_rect.x + normal_face_rect.width < mark.x);
        assert!(mark.x + mark.width <= normal_row.x + normal_row.width - end_inset + 0.5);

        // Selected row tag: Surface / On Surface so it stays visible on Secondary Container.
        let selected_face = node(&runtime, "tag-selected-trailing-face");
        let selected_label = node(&runtime, "tag-selected-trailing");
        assert_eq!(selected_face.style().background, theme.colors.surface);
        assert_eq!(selected_label.style().foreground, theme.colors.on_surface);

        // Disabled row tag: same disabled text color as the row headline.
        let disabled_headline = node(&runtime, "tag-disabled-headline");
        let disabled_label = node(&runtime, "tag-disabled-trailing");
        assert_eq!(
            disabled_label.style().foreground,
            disabled_headline.style().foreground
        );

        // Blank tag adds no node and no space.
        assert!(runtime.dom().by_id("tag-blank-trailing").is_none());
        assert!(runtime.dom().by_id("tag-blank-trailing-face").is_none());
    }
}

#[test]
fn rtl_places_tag_and_badge_at_left_end() {
    let mut app = App::new(ListStyle::Standard, ListMode::Action, sample_rows());
    app.direction = LayoutDirection::RightToLeft;
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    let tag = bounds(&runtime, "tag-normal-trailing-face");
    let headline = bounds(&runtime, "tag-normal-headline");
    assert!(tag.x + tag.width < headline.x);

    let badge = bounds(&runtime, "badge-labeled-trailing-badge");
    let badge_headline = bounds(&runtime, "badge-labeled-headline");
    assert!(badge.x + badge.width < badge_headline.x);
}

#[test]
fn forced_colors_give_tag_matched_system_pair_and_outline() {
    let system = SystemContrastColors::new(
        SystemColorPair {
            background: Color(0, 0, 0, 255),
            foreground: Color(255, 255, 255, 255),
        },
        SystemColorPair {
            background: Color(16, 16, 16, 255),
            foreground: Color(240, 240, 0, 255),
        },
        SystemColorPair {
            background: Color(0, 120, 215, 255),
            foreground: Color(255, 255, 255, 255),
        },
    )
    .with_disabled_text(Color(160, 160, 160, 255));
    let mut app = App::new(
        ListStyle::Segmented,
        ListMode::SingleSelect {
            selected_id: Some("tag-selected"),
        },
        sample_rows(),
    );
    app.system = Some(system);
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    for row_id in ["tag-normal", "tag-selected", "tag-disabled"] {
        let face = node(&runtime, &format!("{row_id}-trailing-face"));
        let label = node(&runtime, &format!("{row_id}-trailing"));
        assert!(
            face.style().border_width > 0.,
            "{row_id} tag needs forced-colors outline"
        );
        assert_eq!(face.style().border_color, label.style().foreground);
        assert_eq!(face.style().background, system.canvas.background);
        if row_id == "tag-disabled" {
            assert_eq!(label.style().foreground, system.disabled_text.unwrap());
        } else {
            assert_eq!(label.style().foreground, system.canvas.foreground);
        }
    }
}

#[test]
fn long_tag_stays_single_line_and_does_not_push_headline_out() {
    let rows = vec![RowSpec {
        id: "long",
        headline: "src/components/navigation/drawer.rs",
        supporting: None,
        plain_trailing: None,
        rich_trailing: Some(ListTrailing::Tag(
            "Very long status tag label that must stay on one line and clip cleanly",
        )),
        lines: ListLines::One,
        disabled: false,
    }];
    let mut app = App::new(ListStyle::Standard, ListMode::Action, rows);
    app.viewport = (320., 240.);
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    let row = bounds(&runtime, "long");
    let headline = bounds(&runtime, "long-headline");
    let face = bounds(&runtime, "long-trailing-face");
    assert!(
        headline.width >= 100.,
        "headline was pushed out: {headline:?}"
    );
    assert_eq!(
        face.height, 20.,
        "long tag wrapped onto multiple lines: {face:?}"
    );
    assert!(
        face.width <= row.width * 0.35,
        "long tag exceeded max width: {face:?}"
    );
    assert!(node(&runtime, "long-trailing-face").style().clip);
}

#[test]
fn press_on_tag_or_badge_activates_row_once_and_neither_takes_focus() {
    let mut runtime = Runtime::new(App::new(
        ListStyle::Segmented,
        ListMode::Action,
        sample_rows(),
    ))
    .unwrap();
    render(&mut runtime);

    let rect = bounds(&runtime, "tag-normal-trailing-face");
    click(&mut runtime, rect);
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["tag-normal"]);

    let rect = bounds(&runtime, "badge-labeled-trailing-badge");
    click(&mut runtime, rect);
    render(&mut runtime);
    assert_eq!(runtime.app().presses, ["tag-normal", "badge-labeled"]);

    let rect = bounds(&runtime, "badge-dot-trailing-badge");
    click(&mut runtime, rect);
    render(&mut runtime);
    assert_eq!(
        runtime.app().presses,
        ["tag-normal", "badge-labeled", "badge-dot"]
    );

    // Neither tag nor badge is focusable.
    assert!(!node(&runtime, "tag-normal-trailing-face").is_focusable());
    assert!(!node(&runtime, "tag-normal-trailing").is_focusable());
    assert!(!node(&runtime, "badge-labeled-trailing-badge").is_focusable());
    assert!(!node(&runtime, "badge-labeled-trailing").is_focusable());

    // Keyboard Tab on a fresh runtime enters list on first enabled row, then exits to "after" without stopping on tags/badges.
    let mut tab_runtime = Runtime::new(App::new(
        ListStyle::Segmented,
        ListMode::Action,
        sample_rows(),
    ))
    .unwrap();
    render(&mut tab_runtime);
    tab_runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut tab_runtime);
    assert_eq!(tab_runtime.focused(), Some("before"));
    tab_runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut tab_runtime);
    assert_eq!(tab_runtime.focused(), Some("tag-normal"));
    tab_runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut tab_runtime);
    assert_eq!(tab_runtime.focused(), Some("after"));

    // After clicking the dot badge, Tab moves straight to "after".
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("after"));
}

#[test]
fn accessibility_exposes_tag_and_badge_once_in_row_description() {
    let mut runtime = Runtime::new(App::new(
        ListStyle::Standard,
        ListMode::Action,
        sample_rows(),
    ))
    .unwrap();
    render(&mut runtime);

    let frame = runtime.accessibility_frame().unwrap();

    // Tag + supporting: headline stays row name; both tag and supporting appear once in description_parts.
    assert_eq!(node(&runtime, "tag-normal").name(), "Cargo.toml");
    let parts: Vec<&str> = frame
        .description_parts(id(&runtime, "tag-normal"))
        .into_iter()
        .map(|(target, _)| {
            let n = frame.node(target).unwrap().node;
            n.text_value().unwrap_or(n.name())
        })
        .collect();
    assert_eq!(parts.iter().filter(|&&t| t == "New file").count(), 1);
    assert_eq!(
        parts.iter().filter(|&&t| t == "Workspace manifest").count(),
        1
    );

    // Labeled badge: headline stays name; accessible_name appears once in description_parts; visual badge is not a second AT node.
    assert_eq!(node(&runtime, "badge-labeled").name(), "Diagnostics");
    let badge_parts: Vec<&str> = frame
        .description_parts(id(&runtime, "badge-labeled"))
        .into_iter()
        .map(|(target, _)| {
            let n = frame.node(target).unwrap().node;
            n.text_value().unwrap_or(n.name())
        })
        .collect();
    assert_eq!(badge_parts, ["3 warnings"]);
    assert!(frame
        .node(id(&runtime, "badge-labeled-trailing-badge"))
        .is_none());

    // Dot badge + supporting: accessible_name appears once alongside supporting text.
    assert_eq!(node(&runtime, "badge-dot").name(), "Updates");
    let dot_parts: Vec<&str> = frame
        .description_parts(id(&runtime, "badge-dot"))
        .into_iter()
        .map(|(target, _)| {
            let n = frame.node(target).unwrap().node;
            n.text_value().unwrap_or(n.name())
        })
        .collect();
    assert_eq!(
        dot_parts
            .iter()
            .filter(|&&t| t == "New update available")
            .count(),
        1
    );
    assert_eq!(
        dot_parts
            .iter()
            .filter(|&&t| t == "Background sync")
            .count(),
        1
    );
    assert!(frame
        .node(id(&runtime, "badge-dot-trailing-badge"))
        .is_none());
}

#[test]
fn badge_in_row_matches_theme_badge_geometry_and_colors() {
    let mut runtime = Runtime::new(App::new(
        ListStyle::Standard,
        ListMode::Passive,
        sample_rows(),
    ))
    .unwrap();
    render(&mut runtime);

    let theme = Theme::light();
    let labeled = node(&runtime, "badge-labeled-trailing-badge");
    let labeled_rect = bounds(&runtime, "badge-labeled-trailing-badge");
    assert_eq!(labeled_rect.height, 16.);
    assert_eq!(labeled.style().background, theme.colors.error);
    assert_eq!(labeled.style().corner_radii(), shape::FULL);

    let dot = node(&runtime, "badge-dot-trailing-badge");
    let dot_rect = bounds(&runtime, "badge-dot-trailing-badge");
    assert_eq!(dot_rect.width, 6.);
    assert_eq!(dot_rect.height, 6.);
    assert_eq!(dot.style().background, theme.colors.error);
    assert_eq!(dot.style().corner_radii(), shape::FULL);
}

#[test]
fn multi_select_selected_tag_uses_surface_pair() {
    let mut app = App::new(ListStyle::Segmented, ListMode::Passive, sample_rows());
    app.checked = Some(BTreeSet::from(["tag-selected"]));
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    let theme = Theme::light();
    assert_eq!(
        node(&runtime, "tag-selected-trailing-face")
            .style()
            .background,
        theme.colors.surface
    );
    assert_eq!(
        node(&runtime, "tag-selected-trailing").style().foreground,
        theme.colors.on_surface
    );
}

#[test]
fn plain_list_unchanged_without_tag_or_badge() {
    struct PlainApp {
        rich: bool,
    }
    impl Application for PlainApp {
        type Message = Message;
        fn update(&mut self, _: Message) {}
        fn view(&self) -> View<Message> {
            let theme = Theme::light();
            let options = ListOptions {
                id: "list",
                name: "Plain",
                style: ListStyle::Segmented,
                mode: ListMode::Action,
                direction: LayoutDirection::LeftToRight,
            };
            let make_item = || ListItem {
                id: "a",
                headline: "Alpha",
                overline: None,
                supporting: Some("Details"),
                leading: None,
                trailing: Some("12:00"),
                lines: ListLines::Two,
                disabled: false,
                on_activate: Some(Message::Activate("a")),
            };
            let list = if self.rich {
                theme.rich_list(options, [RichListItem::from(make_item())])
            } else {
                theme.list(options, [make_item()])
            };
            View::new(
                Node::new(Role::Window, "").styled(Style::column().width(Length::Percent(1.))),
            )
            .children([list])
        }
    }

    let mut plain = Runtime::new(PlainApp { rich: false }).unwrap();
    let mut rich = Runtime::new(PlainApp { rich: true }).unwrap();
    let plain_dl = plain.render(400., 300., &mut Metrics).unwrap();
    let rich_dl = rich.render(400., 300., &mut Metrics).unwrap();

    assert_eq!(plain.dom().len(), rich.dom().len());
    assert_eq!(plain_dl.ops.len(), rich_dl.ops.len());
    for (a, b) in plain_dl.ops.iter().zip(rich_dl.ops.iter()) {
        match (a, b) {
            (
                PaintOp::Quad {
                    rect: ra,
                    color: ca,
                    ..
                },
                PaintOp::Quad {
                    rect: rb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ca, cb);
            }
            (
                PaintOp::StyledText {
                    rect: ra,
                    text: ta,
                    color: ca,
                    ..
                },
                PaintOp::StyledText {
                    rect: rb,
                    text: tb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ta, tb);
                assert_eq!(ca, cb);
            }
            _ => {}
        }
    }
}

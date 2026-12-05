use std::sync::LazyLock;

use surface::{
    Align, Color, Corners, ExtendedPaintOp, Node, PaintOp, Rect, Role, Style, TextMeasurer,
};
use surface_app::{
    Application, DisplayContrast, Event, Key, KeyPress, Modifiers, Runtime, SystemColorPair,
    SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, BaselineButtonOptions, ButtonAppearance, ButtonIcon, ButtonOptions,
    ButtonShape, Theme, VectorIcon,
};

static ICON: LazyLock<VectorIcon> =
    LazyLock::new(|| VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap());

#[derive(Clone)]
enum Message {
    Press,
}

struct Model {
    appearance: ButtonAppearance,
    baseline: bool,
    disabled: bool,
    checked: Option<bool>,
    dark: bool,
    rtl: bool,
    scale: f32,
    width: f32,
    icon: Option<ButtonIcon<'static>>,
    contrast: DisplayContrast,
    hits: usize,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            appearance: ButtonAppearance::Filled,
            baseline: true,
            disabled: false,
            checked: None,
            dark: false,
            rtl: false,
            scale: 1.,
            width: 280.,
            icon: None,
            contrast: DisplayContrast::Normal,
            hits: 0,
        }
    }
}

impl Application for Model {
    type Message = Message;
    fn update(&mut self, _: Message) {
        self.hits += 1;
    }
    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let direction = if self.rtl {
            LayoutDirection::RightToLeft
        } else {
            LayoutDirection::LeftToRight
        };
        let button = if self.baseline {
            let mut options = BaselineButtonOptions::new("button", "確認選擇", self.width);
            options.appearance = self.appearance;
            options.disabled = self.disabled;
            options.direction = direction;
            options.text_scale = self.scale;
            options.icon = self.icon;
            theme.baseline_button_with_display_contrast(options, Message::Press, self.contrast)
        } else {
            let mut options = ButtonOptions::new("button", "確認選擇", self.width);
            options.appearance = self.appearance;
            options.disabled = self.disabled;
            options.checked = self.checked;
            options.direction = direction;
            options.text_scale = self.scale;
            options.icon = self.icon;
            options.shape = ButtonShape::Square;
            theme.button_with_display_contrast(options, Message::Press, self.contrast)
        }
        .unwrap();
        View::new(
            Node::new(Role::Window, "Buttons")
                .styled(Style::column().align(Align::Start).padding(16.)),
        )
        .children([button])
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let natural = text.chars().count() as f32 * size;
        let w = width.unwrap_or(natural).min(natural).max(1.);
        (w, (natural / w).ceil().max(1.) * size * 1.5)
    }
}
fn draw(app: &mut Runtime<Model>) -> surface::DisplayList {
    app.render(320., 600., &mut Metrics).unwrap()
}
fn node<'a>(app: &'a Runtime<Model>, id: &str) -> &'a Node {
    app.dom().get(app.dom().by_id(id).unwrap()).unwrap()
}
fn rect(app: &Runtime<Model>, id: &str) -> Rect {
    app.computed().unwrap().nodes[app.dom().by_id(id).unwrap().index()].bounds
}
fn alpha(c: Color, a: u8) -> Color {
    Color(c.0, c.1, c.2, a)
}
const CANVAS: SystemColorPair = SystemColorPair {
    background: Color(1, 2, 3, 201),
    foreground: Color(10, 11, 12, 202),
};
const BUTTON: SystemColorPair = SystemColorPair {
    background: Color(30, 31, 32, 203),
    foreground: Color(40, 41, 42, 204),
};
const SELECT: SystemColorPair = SystemColorPair {
    background: Color(60, 61, 62, 205),
    foreground: Color(70, 71, 72, 206),
};
const GRAY: Color = Color(80, 81, 82, 207);
fn forced() -> DisplayContrast {
    DisplayContrast::Forced(
        SystemContrastColors::new(CANVAS, BUTTON, SELECT).with_disabled_text(GRAY),
    )
}

#[test]
fn baseline_five_appearances_follow_enabled_and_disabled_tokens() {
    use ButtonAppearance::*;
    for dark in [false, true] {
        for appearance in [Elevated, Filled, Tonal, Outlined, Text] {
            for disabled in [false, true] {
                let mut app = Runtime::new(Model {
                    appearance,
                    dark,
                    disabled,
                    ..Model::default()
                })
                .unwrap();
                draw(&mut app);
                let colors = if dark {
                    Theme::dark().colors
                } else {
                    Theme::light().colors
                };
                let (fill, ink, border) = if disabled {
                    (
                        if matches!(appearance, Outlined | Text) {
                            Color::TRANSPARENT
                        } else {
                            alpha(colors.on_surface, 31)
                        },
                        alpha(colors.on_surface, 97),
                        if appearance == Outlined {
                            alpha(colors.on_surface, 31)
                        } else {
                            Color::TRANSPARENT
                        },
                    )
                } else {
                    match appearance {
                        Elevated => (
                            colors.surface_container_low,
                            colors.primary,
                            Color::TRANSPARENT,
                        ),
                        Filled => (colors.primary, colors.on_primary, Color::TRANSPARENT),
                        Tonal => (
                            colors.secondary_container,
                            colors.on_secondary_container,
                            Color::TRANSPARENT,
                        ),
                        Outlined => (Color::TRANSPARENT, colors.primary, colors.outline),
                        Text => (Color::TRANSPARENT, colors.primary, Color::TRANSPARENT),
                    }
                };
                let face = node(&app, "button-face");
                assert_eq!(face.style().background, fill);
                assert_eq!(face.style().border_color, border);
                assert_eq!(node(&app, "button-label").style().foreground, ink);
                assert_eq!(
                    node(&app, "button-label").style().text_style(),
                    surface_material::typography::LABEL_LARGE
                );
                assert_eq!(rect(&app, "button-face").height, 40.);
                assert!(rect(&app, "button").height >= 48. && rect(&app, "button").width >= 48.);
                assert_eq!(face.style().corners, Some(Corners::full()));
                assert_eq!(node(&app, "button").is_disabled(), disabled);
            }
        }
    }
}

#[test]
fn baseline_outline_focus_and_press_keep_round_shape_and_one_action() {
    let mut app = Runtime::new(Model {
        appearance: ButtonAppearance::Outlined,
        ..Model::default()
    })
    .unwrap();
    let initial = draw(&mut app);
    let face = rect(&app, "button-face");
    let outline = Theme::light().colors.outline;
    assert!(initial.ops.iter().any(|op| matches!(op,PaintOp::Stroke { rect, color, width, .. } if *rect == face && *color == outline && *width == 1.)));
    app.dispatch(Event::FocusNext { reverse: false }).unwrap();
    let focused = draw(&mut app);
    let primary = Theme::light().colors.primary;
    assert!(focused.ops.iter().any(|op| matches!(op,PaintOp::Stroke { rect, color, width, .. } if *rect == face && *color == primary && *width == 1.)));
    let (x, y) = (face.x + face.width / 2., face.y + face.height / 2.);
    app.dispatch(Event::PointerDown { x, y }).unwrap();
    draw(&mut app);
    assert_eq!(
        node(&app, "button-face").style().corners,
        Some(Corners::full())
    );
    app.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(app.app().hits, 1);
    assert_eq!(app.focused(), Some("button"));
    draw(&mut app);
    let frame = app.accessibility_frame().unwrap();
    let target = frame
        .focus_target(app.dom().by_id("button").unwrap())
        .unwrap();
    let enter = KeyPress::new(Key::Enter, Modifiers::default());
    assert!(app
        .accessibility_key(&target, &enter, Event::Activate)
        .unwrap());
    assert_eq!(app.app().hits, 2);
}

#[test]
fn baseline_state_layers_use_eight_ten_ten_percent() {
    let mut app = Runtime::new(Model::default()).unwrap();
    draw(&mut app);
    let face = rect(&app, "button-face");
    let ink = Theme::light().colors.on_primary;
    let (x, y) = (face.x + face.width / 2., face.y + face.height / 2.);
    let has_layer = |frame: &surface::DisplayList, opacity| {
        frame.ops.iter().any(|op|
        matches!(op, PaintOp::Quad { rect, color, .. } if *rect == face && *color == alpha(ink, opacity)))
    };
    app.dispatch(Event::PointerMove { x, y }).unwrap();
    assert!(has_layer(&draw(&mut app), 20));
    app.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert!(has_layer(&draw(&mut app), 26));
    app.set_reduced_motion(true);
    app.dispatch(Event::PointerDown { x, y }).unwrap();
    assert!(has_layer(&draw(&mut app), 26));
}

#[test]
fn baseline_ripple_accepts_and_cancels_and_reduced_motion_is_static() {
    let mut app = Runtime::new(Model::default()).unwrap();
    app.set_time(0.);
    draw(&mut app);
    let face = rect(&app, "button-face");
    let (x, y) = (face.x + 4., face.y + face.height / 2.);
    app.dispatch(Event::PointerDown { x, y }).unwrap();
    draw(&mut app);
    app.set_time(100.);
    let frame = app.render_extended(320., 600., &mut Metrics).unwrap();
    let ink = alpha(Theme::light().colors.on_primary, 26);
    assert!(frame
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color() == ink)));
    assert_eq!(
        node(&app, "button-face").style().corners,
        Some(Corners::full())
    );
    assert!(app.cancel_pointer().unwrap());
    app.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(app.app().hits, 0);
    app.set_reduced_motion(true);
    app.dispatch(Event::PointerDown { x, y }).unwrap();
    let frame = app.render_extended(320., 600., &mut Metrics).unwrap();
    assert!(!frame
        .ops()
        .iter()
        .any(|op| matches!(op, ExtendedPaintOp::FillPath(_))));
    let static_frame = draw(&mut app);
    assert!(static_frame.ops.iter().any(
        |op| matches!(op, PaintOp::Quad { rect, color, .. } if *rect == face && *color == ink)
    ));
    app.dispatch(Event::PointerUp { x, y }).unwrap();
    assert_eq!(app.app().hits, 1);
}

#[test]
fn baseline_text_uses_twelve_dp_side_padding() {
    let mut text = Runtime::new(Model {
        appearance: ButtonAppearance::Text,
        ..Model::default()
    })
    .unwrap();
    let mut filled = Runtime::new(Model::default()).unwrap();
    draw(&mut text);
    draw(&mut filled);
    assert_eq!(
        rect(&filled, "button-face").width - rect(&text, "button-face").width,
        24.
    );
}

#[test]
fn baseline_icon_and_label_side_padding_follow_the_icon_in_both_directions() {
    use ButtonAppearance::*;
    let right = |r: Rect| r.x + r.width;
    for appearance in [Elevated, Filled, Tonal, Outlined, Text] {
        for rtl in [false, true] {
            for icon in [
                None,
                Some(ButtonIcon::Leading(&ICON)),
                Some(ButtonIcon::Trailing(&ICON)),
            ] {
                for scale in [1., 2.] {
                    // At 200% the label wraps while both intended insets still fit.
                    let mut app = Runtime::new(Model {
                        appearance,
                        rtl,
                        icon,
                        scale,
                        width: 132.,
                        ..Model::default()
                    })
                    .unwrap();
                    draw(&mut app);
                    let face = rect(&app, "button-face");
                    let label = rect(&app, "button-label");
                    assert_eq!(face.intersect(label), label);
                    if scale == 2. && icon.is_some() {
                        assert!(face.height > 60.);
                    }
                    if let Some(position) = icon {
                        let art = rect(&app, "button-icon");
                        let art_left = matches!(position, ButtonIcon::Leading(_)) != rtl;
                        let (icon_inset, label_inset, gap) = if art_left {
                            (
                                art.x - face.x,
                                right(face) - right(label),
                                label.x - right(art),
                            )
                        } else {
                            (
                                right(face) - right(art),
                                label.x - face.x,
                                art.x - right(label),
                            )
                        };
                        let expected = if appearance == Text {
                            (12., 16., 8.)
                        } else {
                            (16., 24., 8.)
                        };
                        assert_eq!((icon_inset, label_inset, gap), expected);
                    } else {
                        let padding = if appearance == Text { 12. } else { 24. };
                        assert_eq!(
                            (label.x - face.x, right(face) - right(label)),
                            (padding, padding)
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn system_pairs_apply_to_baseline_expressive_and_disabled_without_changing_geometry() {
    use ButtonAppearance::*;
    for baseline in [true, false] {
        for appearance in [Elevated, Filled, Tonal, Outlined, Text] {
            for checked in [None, Some(true)] {
                if baseline && checked.is_some() || appearance == Text && checked.is_some() {
                    continue;
                }
                for disabled in [false, true] {
                    let setup = || Model {
                        baseline,
                        appearance,
                        checked,
                        disabled,
                        ..Model::default()
                    };
                    let mut old = Runtime::new(setup()).unwrap();
                    let mut app = Runtime::new(Model {
                        contrast: forced(),
                        ..setup()
                    })
                    .unwrap();
                    draw(&mut old);
                    draw(&mut app);
                    assert_eq!(rect(&old, "button"), rect(&app, "button"));
                    assert_eq!(rect(&old, "button-face"), rect(&app, "button-face"));
                    let pair = if disabled {
                        (CANVAS.background, GRAY)
                    } else if checked == Some(true) {
                        (SELECT.background, SELECT.foreground)
                    } else if appearance == Text {
                        (CANVAS.background, CANVAS.foreground)
                    } else {
                        (BUTTON.background, BUTTON.foreground)
                    };
                    assert_eq!(node(&app, "button-face").style().background, pair.0);
                    assert_eq!(node(&app, "button-label").style().foreground, pair.1);
                    if !disabled {
                        app.dispatch(Event::FocusNext { reverse: false }).unwrap();
                        let frame = draw(&mut app);
                        let ring = rect(&app, "button-focus");
                        assert!(frame
                            .ops
                            .iter()
                            .any(|op| matches!(op,PaintOp::Stroke { rect,color,width,.. }
                        if *rect == ring && *color == CANVAS.foreground && *width == 3.)));
                    }
                }
            }
        }
    }
    let mut app = Runtime::new(Model {
        disabled: true,
        contrast: DisplayContrast::Forced(SystemContrastColors::new(CANVAS, BUTTON, SELECT)),
        ..Model::default()
    })
    .unwrap();
    draw(&mut app);
    assert_eq!(
        node(&app, "button-label").style().foreground,
        CANVAS.foreground
    );
}

#[test]
fn baseline_scaled_rtl_icon_keeps_target_and_reverses_logical_order() {
    for rtl in [false, true] {
        let mut app = Runtime::new(Model {
            rtl,
            scale: 2.,
            width: 100.,
            icon: Some(ButtonIcon::Leading(&ICON)),
            ..Model::default()
        })
        .unwrap();
        draw(&mut app);
        let face = rect(&app, "button-face");
        let icon = rect(&app, "button-icon");
        let label = rect(&app, "button-label");
        assert_eq!((icon.width, icon.height), (18., 18.));
        assert!(
            face.height >= 40.
                && rect(&app, "button").width >= 48.
                && rect(&app, "button").height >= 48.
        );
        assert_eq!(face.intersect(icon), icon);
        assert_eq!(face.intersect(label), label);
        if (icon.y - label.y).abs() < 8. {
            if rtl {
                assert!(icon.x > label.x);
            } else {
                assert!(icon.x < label.x);
            }
        }
    }
}

#[test]
fn system_pair_ink_keeps_its_alpha_in_vector_art() {
    let mut app = Runtime::new(Model {
        icon: Some(ButtonIcon::Leading(&ICON)),
        contrast: forced(),
        ..Model::default()
    })
    .unwrap();
    let paint = app.render_extended(320., 600., &mut Metrics).unwrap();
    assert!(paint.ops().iter().any(|op| matches!(op,
        surface::ExtendedPaintOp::FillPath(path) if path.color() == BUTTON.foreground)));
}

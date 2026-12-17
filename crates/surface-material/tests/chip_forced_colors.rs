use surface::{Color, ExtendedPaintOp, GridRole, Length, Node, PaintOp, Role, Style, TextMeasurer};
use surface_app::{
    Application, DisplayContrast, EditKey, Event, Runtime, SystemColorPair, SystemContrastColors,
    View,
};
use surface_material::{
    shape::LayoutDirection, ChipContent, ChipLeading, ChipOptions, ChipRemove, ChipStyle, Theme,
    VectorIcon,
};

const CANVAS: Color = Color(9, 21, 33, 255);
const CANVAS_TEXT: Color = Color(235, 225, 215, 255);
const BUTTON: Color = Color(70, 60, 50, 255);
const BUTTON_TEXT: Color = Color(210, 220, 230, 255);
const GRAY: Color = Color(101, 151, 111, 255);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Body,
    Remove,
}
#[derive(Clone, Copy)]
enum Kind {
    Assist,
    Filter,
    Input,
}

enum Builder {
    SystemAware,
    Authored,
    AuthoredWithForcedTheme,
}

struct Model {
    dark: bool,
    disabled: bool,
    selected: bool,
    kind: Kind,
    style: ChipStyle,
    contrast: DisplayContrast,
    old: bool,
    forced_base: bool,
    grid: bool,
    expressive: bool,
    calls: Vec<Action>,
    icon: VectorIcon,
}
impl Application for Model {
    type Message = Action;
    fn update(&mut self, message: Action) {
        self.calls.push(message);
    }
    fn view(&self) -> View<Action> {
        let base = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let theme = if self.forced_base {
            Theme::from_forced_colors((CANVAS, CANVAS_TEXT), (BUTTON, BUTTON_TEXT), self.dark)
        } else {
            base
        };
        let options = ChipOptions {
            id: "chip",
            label: "Example",
            accessible_name: Some("Example"),
            direction: LayoutDirection::RightToLeft,
            text_scale: 1.,
            max_width: 240.,
            disabled: self.disabled,
        };
        let content = match self.kind {
            Kind::Assist => ChipContent::Assist {
                style: self.style,
                leading: Some(ChipLeading::Icon(&self.icon)),
                message: Action::Body,
            },
            Kind::Filter => ChipContent::Filter {
                style: self.style,
                leading: None,
                selected: self.selected,
                show_checkmark: true,
                message: Action::Body,
                trailing: None,
            },
            Kind::Input => ChipContent::Input {
                leading: Some(ChipLeading::Icon(&self.icon)),
                selected: self.selected,
                body: Some(Action::Body),
                remove: ChipRemove {
                    accessible_name: "Remove",
                    message: Action::Remove,
                },
            },
        };
        let chip = if self.expressive && self.grid {
            theme.expressive_chip_in_grid_with_display_contrast(options, content, self.contrast)
        } else if self.expressive {
            theme.expressive_chip_with_options_and_display_contrast(options, content, self.contrast)
        } else if self.grid && self.old {
            theme.chip_in_grid(options, content)
        } else if self.grid {
            theme.chip_in_grid_with_display_contrast(options, content, self.contrast)
        } else if self.old {
            theme.chip_with_options(options, content)
        } else {
            theme.chip_with_options_and_display_contrast(options, content, self.contrast)
        }
        .unwrap();
        let chip = if self.grid {
            theme.chip_grid("grid", "grid", LayoutDirection::RightToLeft, [[chip]])
        } else {
            chip
        };
        View::new(
            Node::new(Role::Window, "test").styled(
                Style::column()
                    .width(Length::Percent(1.))
                    .height(Length::Percent(1.))
                    .padding(16.),
            ),
        )
        .children([chip])
    }
}
struct Fonts;
impl TextMeasurer for Fonts {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}
fn system(gray: bool) -> DisplayContrast {
    let canvas = SystemColorPair {
        background: CANVAS,
        foreground: CANVAS_TEXT,
    };
    let button = SystemColorPair {
        background: BUTTON,
        foreground: BUTTON_TEXT,
    };
    let colors = SystemContrastColors::new(canvas, button, canvas);
    DisplayContrast::Forced(if gray {
        colors.with_disabled_text(GRAY)
    } else {
        colors
    })
}
fn model(
    kind: Kind,
    style: ChipStyle,
    selected: bool,
    disabled: bool,
    contrast: DisplayContrast,
    dark: bool,
    builder: Builder,
) -> Model {
    Model {
        dark,
        disabled,
        selected,
        kind,
        style,
        contrast,
        old: !matches!(builder, Builder::SystemAware),
        forced_base: matches!(builder, Builder::AuthoredWithForcedTheme),
        grid: false,
        expressive: false,
        calls: vec![],
        icon: VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap(),
    }
}
fn render(model: Model) -> Runtime<Model> {
    let mut rt = Runtime::new(model).unwrap();
    rt.render_extended(320., 200., &mut Fonts).unwrap();
    rt
}
fn style(rt: &Runtime<Model>, id: &str) -> Style {
    rt.dom()
        .get(rt.dom().by_id(id).unwrap())
        .unwrap()
        .style()
        .clone()
}
type NodeSnapshot = (Option<String>, Role, String, Style, bool, Option<bool>);

fn nodes(rt: &Runtime<Model>) -> Vec<NodeSnapshot> {
    rt.dom()
        .iter()
        .map(|(_, n)| {
            (
                n.stable_id().map(str::to_owned),
                n.role(),
                n.name().to_owned(),
                n.style().clone(),
                n.is_disabled(),
                n.is_checked(),
            )
        })
        .collect()
}

#[test]
fn normal_increased_and_missing_gray_preserve_full_authored_nodes() {
    for dark in [false, true] {
        for contrast in [DisplayContrast::Normal, DisplayContrast::Increased] {
            let mut old = render(model(
                Kind::Input,
                ChipStyle::Flat,
                true,
                false,
                contrast,
                dark,
                Builder::Authored,
            ));
            let mut new = render(model(
                Kind::Input,
                ChipStyle::Flat,
                true,
                false,
                contrast,
                dark,
                Builder::SystemAware,
            ));
            assert_eq!(nodes(&old), nodes(&new));
            let old_paint = old.render_extended(320., 200., &mut Fonts).unwrap();
            let new_paint = new.render_extended(320., 200., &mut Fonts).unwrap();
            assert_eq!(old_paint.ops(), new_paint.ops());
        }
        let mut legacy = render(model(
            Kind::Filter,
            ChipStyle::Elevated,
            true,
            true,
            system(false),
            dark,
            Builder::AuthoredWithForcedTheme,
        ));
        let mut fallback = render(model(
            Kind::Filter,
            ChipStyle::Elevated,
            true,
            true,
            system(false),
            dark,
            Builder::SystemAware,
        ));
        assert_eq!(nodes(&legacy), nodes(&fallback));
        let old_paint = legacy.render_extended(320., 200., &mut Fonts).unwrap();
        let new_paint = fallback.render_extended(320., 200., &mut Fonts).unwrap();
        assert_eq!(old_paint.ops(), new_paint.ops());
    }
}

#[test]
fn forced_pairs_and_gray_cover_actual_face_text_art_and_actions() {
    for dark in [false, true] {
        for (kind, chip_style, selected, filled) in [
            (Kind::Assist, ChipStyle::Flat, false, false),
            (Kind::Assist, ChipStyle::Elevated, false, true),
            (Kind::Filter, ChipStyle::Flat, true, true),
            (Kind::Input, ChipStyle::Flat, false, false),
        ] {
            for disabled in [false, true] {
                let mut rt = render(model(
                    kind,
                    chip_style,
                    selected,
                    disabled,
                    system(true),
                    dark,
                    Builder::SystemAware,
                ));
                let paint = rt.render_extended(320., 200., &mut Fonts).unwrap();
                let face = style(&rt, "chip-face");
                let expected = if disabled {
                    GRAY
                } else if filled {
                    BUTTON_TEXT
                } else {
                    CANVAS_TEXT
                };
                assert_eq!(
                    face.background,
                    if disabled {
                        CANVAS
                    } else if filled {
                        BUTTON
                    } else {
                        Color::TRANSPARENT
                    }
                );
                assert_eq!(
                    face.border_color,
                    if disabled {
                        GRAY
                    } else if filled {
                        Color::TRANSPARENT
                    } else {
                        CANVAS_TEXT
                    }
                );
                assert_eq!(style(&rt, "chip-label").foreground, expected);
                let paths: Vec<_> = paint
                    .ops()
                    .iter()
                    .filter_map(|op| match op {
                        ExtendedPaintOp::FillPath(p) => Some(p.color()),
                        _ => None,
                    })
                    .collect();
                assert!(!paths.is_empty() && paths.iter().all(|c| *c == expected));
                let body = rt.dom().by_id("chip").unwrap();
                assert_eq!(rt.dom().get(body).unwrap().is_disabled(), disabled);
                if matches!(kind, Kind::Input) {
                    let remove = rt.dom().by_id("chip-remove").unwrap();
                    assert_eq!(rt.dom().get(remove).unwrap().name(), "Remove");
                    assert_eq!(rt.dom().get(remove).unwrap().is_disabled(), disabled);
                    if !disabled {
                        assert!(rt.activate("chip-remove").unwrap());
                        assert_eq!(rt.app().calls, vec![Action::Remove]);
                    } else {
                        assert!(rt.activate("chip-remove").is_err());
                    }
                }
                if disabled {
                    assert!(rt.activate("chip").is_err());
                } else {
                    assert!(rt.activate("chip").unwrap());
                    assert_eq!(rt.app().calls.last(), Some(&Action::Body));
                }
            }
        }
    }
}

#[test]
fn forced_focus_uses_canvas_text_and_rtl_action_keeps_geometry() {
    let mut rt = render(model(
        Kind::Input,
        ChipStyle::Flat,
        false,
        false,
        system(true),
        false,
        Builder::SystemAware,
    ));
    assert!(rt.dispatch(Event::FocusNext { reverse: false }).unwrap());
    let paint = rt.render_extended(320., 200., &mut Fonts).unwrap();
    assert!(paint.ops().iter().any(|op| matches!(op,ExtendedPaintOp::Legacy(PaintOp::Stroke {color,..}|PaintOp::ShapeStroke {color,..}) if *color==CANVAS_TEXT)));
    let layout = rt.computed().unwrap();
    let body = layout.nodes[rt.dom().by_id("chip").unwrap().index()].bounds;
    let remove = layout.nodes[rt.dom().by_id("chip-remove").unwrap().index()].bounds;
    assert!(remove.x < body.x && remove.width >= 48. && body.width >= 48.);
    assert!(rt.dispatch(Event::FocusNext { reverse: false }).unwrap());
    assert_eq!(rt.focused(), Some("chip-remove"));
    let paint = rt.render_extended(320., 200., &mut Fonts).unwrap();
    assert!(paint.ops().iter().any(|op| matches!(op,ExtendedPaintOp::Legacy(PaintOp::Stroke {color,..}|PaintOp::ShapeStroke {color,..}) if *color==CANVAS_TEXT)));
}

#[test]
fn grid_contrast_keeps_cells_roving_and_separate_actions() {
    for contrast in [DisplayContrast::Normal, DisplayContrast::Increased] {
        let mut old_model = model(
            Kind::Input,
            ChipStyle::Flat,
            true,
            false,
            contrast,
            false,
            Builder::Authored,
        );
        old_model.grid = true;
        let mut new_model = model(
            Kind::Input,
            ChipStyle::Flat,
            true,
            false,
            contrast,
            false,
            Builder::SystemAware,
        );
        new_model.grid = true;
        let mut old = render(old_model);
        let mut new = render(new_model);
        assert_eq!(nodes(&old), nodes(&new));
        assert_eq!(
            old.render_extended(320., 200., &mut Fonts).unwrap().ops(),
            new.render_extended(320., 200., &mut Fonts).unwrap().ops()
        );
    }
    let mut m = model(
        Kind::Input,
        ChipStyle::Flat,
        false,
        false,
        system(true),
        false,
        Builder::SystemAware,
    );
    m.grid = true;
    let mut rt = render(m);
    for id in ["chip", "chip-remove"] {
        let cell = rt.dom().by_id(&format!("{id}-cell")).unwrap();
        let action = rt.dom().by_id(id).unwrap();
        let ax = rt.accessibility_frame().unwrap();
        assert_eq!(
            ax.node(cell).unwrap().node.accessibility_grid_role(),
            Some(GridRole::GridCell)
        );
        assert_eq!(ax.children(cell).collect::<Vec<_>>(), [action]);
        let b = rt.computed().unwrap().nodes[action.index()].bounds;
        assert!(b.width >= 48. && b.height >= 48.);
    }
    assert!(rt.dispatch(Event::FocusNext { reverse: false }).unwrap());
    assert_eq!(rt.focused(), Some("chip"));
    assert!(rt
        .dispatch(Event::Edit {
            key: EditKey::Left,
            extend: false,
            by_word: false
        })
        .unwrap());
    assert_eq!(rt.focused(), Some("chip-remove"));
    assert!(rt.activate("chip-remove").unwrap());
    assert_eq!(rt.app().calls, vec![Action::Remove]);
    let mut disabled = model(
        Kind::Input,
        ChipStyle::Flat,
        false,
        true,
        system(true),
        false,
        Builder::SystemAware,
    );
    disabled.grid = true;
    let mut rt = render(disabled);
    assert!(rt.activate("chip").is_err() && rt.activate("chip-remove").is_err());
    rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_ne!(rt.focused(), Some("chip"));
    assert_ne!(rt.focused(), Some("chip-remove"));
    let mut selected = model(
        Kind::Filter,
        ChipStyle::Flat,
        true,
        false,
        system(true),
        false,
        Builder::SystemAware,
    );
    selected.grid = true;
    let rt = render(selected);
    assert_eq!(
        rt.dom()
            .get(rt.dom().by_id("chip").unwrap())
            .unwrap()
            .is_checked(),
        Some(true)
    );
    assert_eq!(style(&rt, "chip-face").background, BUTTON);
}

#[test]
fn expressive_chips_keep_their_authored_actions_independent_of_contrast_and_grid() {
    use surface_app::{Key, KeyPress, Modifiers};
    for grid in [false, true] {
        for contrast in [DisplayContrast::Normal, system(true)] {
            let mut input = model(
                Kind::Input,
                ChipStyle::Flat,
                false,
                false,
                contrast,
                false,
                Builder::SystemAware,
            );
            input.expressive = true;
            input.grid = grid;
            let mut rt = render(input);
            rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
            assert_eq!(rt.focused(), Some("chip"));
            let modified = KeyPress::new(
                Key::Delete,
                Modifiers {
                    meta: true,
                    ..Modifiers::default()
                },
            );
            assert!(!rt.key(&modified).unwrap());
            assert!(rt.app().calls.is_empty());
            assert!(rt.activate("chip-remove").unwrap());
            assert!(rt.activate("chip").unwrap());
            assert_eq!(rt.app().calls, [Action::Remove, Action::Body]);
            for disabled in [false, true] {
                let mut filter = model(
                    Kind::Filter,
                    ChipStyle::Flat,
                    true,
                    disabled,
                    contrast,
                    true,
                    Builder::SystemAware,
                );
                filter.expressive = true;
                filter.grid = grid;
                let mut rt = render(filter);
                let chip = rt.dom().get(rt.dom().by_id("chip").unwrap()).unwrap();
                assert_eq!(chip.name(), "Example");
                assert_eq!(chip.is_checked(), Some(true));
                assert_eq!(chip.is_disabled(), disabled);
                if disabled {
                    assert!(rt.activate("chip").is_err());
                    if let DisplayContrast::Forced(_) = contrast {
                        assert_eq!(style(&rt, "chip-label").foreground, GRAY);
                    }
                } else {
                    assert!(rt.activate("chip").unwrap());
                    assert_eq!(rt.app().calls, [Action::Body]);
                }
            }
        }
    }
}

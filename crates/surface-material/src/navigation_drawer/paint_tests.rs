use super::*;
use material_colors::{palette::Palette, scheme::variant::SchemeTonalSpot};
use surface::{ExtendedPaintOp, PaintOp, Rect, TextMeasurer};
use surface_app::{Application, Event, Runtime};

#[test]
fn scrim_uses_the_seed_neutral_variant_at_tone_ten_across_contrast_levels() {
    for seed in [0xff6750a4, 0xff006633, 0xff8a3417, 0xff007dad, 0xffe42155] {
        let source = Argb::from_u32(seed);
        let palette = SchemeTonalSpot::palette(&Hct::new(source), &Palette::NeutralVariant);
        let expected = palette.tone(10);
        let seed = Color::rgb(source.red, source.green, source.blue);
        for dark in [false, true] {
            for theme in [
                Theme::from_seed(seed, dark),
                Theme::from_seed_medium_contrast(seed, dark),
                Theme::from_seed_high_contrast(seed, dark),
            ] {
                // The public color scheme stores its palette roles as 8-bit RGB.
                let Color(r, g, b, a) = theme.navigation_drawer_scrim();
                assert!(r.abs_diff(expected.red) <= 1);
                assert!(g.abs_diff(expected.green) <= 1);
                assert!(b.abs_diff(expected.blue) <= 1);
                assert_eq!(a, 128);
            }
        }
    }
}

struct Row {
    theme: Theme,
    selected: bool,
    icon: VectorIcon,
}
impl Application for Row {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        let row = self
            .theme
            .navigation_drawer_item_with_icon(NavigationDrawerItem {
                id: "row",
                label: "Inbox",
                accessible_name: "Inbox",
                icon: &self.icon,
                direction: LayoutDirection::LeftToRight,
                state: ChoiceState {
                    selected: self.selected,
                    disabled: false,
                },
                message: (),
            });
        View::new(Node::new(Role::Window, "Drawer")).children([row])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (size * text.len() as f32 / 2., size)
    }
}

#[test]
fn destination_paints_its_label_icon_layers_and_inset_keyboard_outline() {
    for theme in [Theme::light(), Theme::dark()] {
        for selected in [false, true] {
            let mut runtime = Runtime::new(Row {
                theme,
                selected,
                icon: VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap(),
            })
            .unwrap();
            runtime.set_reduced_motion(true);
            let bounds = Rect::new(0., 0., 336., 56.);
            let active = theme.colors.on_secondary_container;
            let ink = if selected {
                active
            } else {
                theme.colors.on_surface
            };
            let idle = if selected {
                active
            } else {
                theme.colors.on_surface_variant
            };
            for (event, text, layer) in [
                (None, idle, None),
                (
                    Some(Event::PointerMove { x: 160., y: 28. }),
                    ink,
                    Some((ink, 20)),
                ),
                (
                    Some(Event::FocusNext { reverse: false }),
                    ink,
                    Some((ink, 26)),
                ),
                (
                    Some(Event::PointerDown { x: 160., y: 28. }),
                    ink,
                    Some((active, 26)),
                ),
            ] {
                let focus_visible = matches!(event, Some(Event::FocusNext { .. }));
                if let Some(event) = event {
                    runtime.dispatch(event).unwrap();
                }
                let paint = runtime.render_extended(336., 56., &mut Metrics).unwrap();
                let ops = paint.ops();
                assert!(ops.iter().any(|op| matches!(op,
                    ExtendedPaintOp::Legacy(PaintOp::StyledText { text: label, style, color, .. })
                    if label == "Inbox" && *color == text && style.weight == if selected { 700 } else { 500 }
                )));
                assert!(ops.iter().any(|op| matches!(op,
                    ExtendedPaintOp::FillPath(path) if path.color() == text
                )));
                if let Some((Color(r, g, b, _), a)) = layer {
                    assert!(ops.iter().any(|op| matches!(op,
                        ExtendedPaintOp::Legacy(PaintOp::Quad { color, rect, .. } | PaintOp::Shape { color, rect, .. })
                        if *color == Color(r,g,b,a) && *rect == bounds
                    )), "state layer {layer:?}, selected {selected}");
                }
                if focus_visible {
                    assert!(ops.iter().any(|op| matches!(op,
                        ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, width, color, .. } | PaintOp::ShapeStroke { rect, width, color,.. })
                        if *rect == bounds && *width == 3. && *color == theme.colors.secondary
                    )));
                }
            }
        }
    }
}

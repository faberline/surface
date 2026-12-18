use surface::{Color, ExtendedPaintOp, TextMeasurer};
use surface_app::{
    Application, DisplayContrast, Event, Runtime, SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    ExpressiveFabAppearance, ExpressiveFabContent, ExpressiveFabElevation, ExpressiveFabMotion,
    ExpressiveFabOptions, ExpressiveFabSize, FabColor, FabSize, Theme, VectorIcon,
};

const CANVAS: Color = Color(8, 16, 24, 255);
const INK: Color = Color(230, 240, 250, 255);
const DISABLED: Color = Color(120, 130, 140, 255);

fn colors() -> SystemContrastColors {
    let canvas = SystemColorPair {
        background: CANVAS,
        foreground: INK,
    };
    let button = SystemColorPair {
        background: CANVAS,
        foreground: Color(220, 210, 200, 255),
    };
    SystemContrastColors::new(canvas, button, canvas).with_disabled_text(DISABLED)
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}
struct App {
    disabled: bool,
    legacy: bool,
    hits: usize,
    palette: SystemContrastColors,
}
impl Application for App {
    type Message = ();
    fn update(&mut self, _: ()) {
        self.hits += 1;
    }
    fn view(&self) -> View<()> {
        let theme = Theme::light();
        let contrast = DisplayContrast::Forced(self.palette);
        let fab = if self.legacy {
            theme.fab_with_display_contrast(
                "fab",
                "Add",
                "+",
                FabSize::Regular,
                FabColor::Primary,
                self.disabled,
                (),
                contrast,
            )
        } else {
            theme.expressive_fab_with_display_contrast(
                ExpressiveFabOptions {
                    id: "fab",
                    name: "Add",
                    size: ExpressiveFabSize::Regular,
                    appearance: ExpressiveFabAppearance::Primary,
                    elevation: ExpressiveFabElevation::Standard,
                    visible: true,
                    disabled: self.disabled,
                    restore_focus_to: None,
                },
                ExpressiveFabContent {
                    icon: VectorIcon::new([[2., 2.], [22., 2.], [12., 22.]]).unwrap(),
                    on_press: (),
                },
                &ExpressiveFabMotion::new(),
                contrast,
            )
        };
        theme.page([fab])
    }
}

#[test]
fn forced_button_pair_edge_shadows_and_activation() {
    for legacy in [false, true] {
        for disabled in [false, true] {
            let mut runtime = Runtime::new(App {
                disabled,
                legacy,
                hits: 0,
                palette: colors(),
            })
            .unwrap();
            let display = runtime.render_extended(400., 400., &mut Metrics).unwrap();
            let id = runtime.dom().by_id("fab").unwrap();
            let face = if legacy {
                runtime.dom().children(id).next().unwrap()
            } else {
                runtime.dom().by_id("fab-face").unwrap()
            };
            let node = runtime.dom().get(face).unwrap();
            assert_eq!(node.style().background, CANVAS);
            assert_eq!(node.style().border_color, colors().button.foreground);
            assert_eq!(node.style().border_width, 2.);
            assert!(node.box_shadow_layers().iter().all(|s| s.color.3 == 0));
            assert_eq!(runtime.dom().get(id).unwrap().is_disabled(), disabled);
            if !legacy {
                let ink = if disabled {
                    DISABLED
                } else {
                    colors().button.foreground
                };
                assert!(display.ops().iter().any(
                    |op| matches!(op, ExtendedPaintOp::FillPath(fill) if fill.color() == ink)
                ));
            }
            let bounds = runtime.computed().unwrap().nodes[id.index()].bounds;
            let (x, y) = (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.);
            runtime.dispatch(Event::PointerDown { x, y }).unwrap();
            runtime.dispatch(Event::PointerUp { x, y }).unwrap();
            assert_eq!(runtime.app().hits, usize::from(!disabled));
        }
    }
}

#[test]
fn both_disabled_fab_glyphs_fall_back_to_the_host_button_ink() {
    let mut palette = colors();
    palette.disabled_text = None;
    let expected = Color(220, 210, 200, 97);
    for legacy in [true, false] {
        let mut rt = Runtime::new(App {
            palette,
            legacy,
            disabled: true,
            hits: 0,
        })
        .unwrap();
        let frame = rt.render_extended(400., 400., &mut Metrics).unwrap();
        let id = rt.dom().by_id("fab").unwrap();
        if legacy {
            let face = rt.dom().children(id).next().unwrap();
            let glyph = rt.dom().children(face).next().unwrap();
            assert_eq!(rt.dom().get(glyph).unwrap().style().foreground, expected);
        } else {
            assert!(frame
                .ops()
                .iter()
                .any(|op| matches!(op,ExtendedPaintOp::FillPath(fill) if fill.color()==expected)));
        }
        assert!(rt
            .accessibility_frame()
            .unwrap()
            .activation_target(id)
            .is_none());
        assert_eq!(rt.app().hits, 0);
    }
}

use surface::{Color, DisplayList, PaintOp, Rect, TextMeasurer};
use surface_app::{Application, Event, Runtime, View};
use surface_material::{Elevation, FabColor, FabSize, Theme};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}

struct Model {
    size: FabSize,
    color: FabColor,
    disabled: bool,
    hits: usize,
}

impl Application for Model {
    type Message = ();

    fn update(&mut self, _: ()) {
        self.hits += 1;
    }

    fn view(&self) -> View<()> {
        Theme::light().page([Theme::light().fab(
            "fab",
            "Add",
            "+",
            self.size,
            self.color,
            self.disabled,
            (),
        )])
    }
}

// Read only paint outside the face. State layers and glyphs cannot satisfy this.
fn shadow_left(list: &DisplayList, face: Rect, shadow: Color) -> Option<f32> {
    list.ops
        .iter()
        .filter_map(|op| match op {
            PaintOp::Quad { rect, color, .. } | PaintOp::Stroke { rect, color, .. }
                if color.0 == shadow.0
                    && color.1 == shadow.1
                    && color.2 == shadow.2
                    && color.3 > 0
                    && rect.x < face.x =>
            {
                Some(rect.x)
            }
            _ => None,
        })
        .reduce(f32::min)
}

#[test]
fn legacy_fab_elevation_tracks_parent_interaction() {
    for size in [FabSize::Small, FabSize::Regular, FabSize::Large] {
        for color in [
            FabColor::Surface,
            FabColor::Primary,
            FabColor::Secondary,
            FabColor::Tertiary,
        ] {
            for disabled in [false, true] {
                let mut runtime = Runtime::new(Model {
                    size,
                    color,
                    disabled,
                    hits: 0,
                })
                .unwrap();
                let idle = runtime.render(400., 400., &mut Metrics).unwrap();
                let action = runtime.dom().by_id("fab").unwrap();
                let face_id = runtime.dom().children(action).next().unwrap();
                let face = runtime.computed().unwrap().nodes[face_id.index()].bounds;
                let action_bounds = runtime.computed().unwrap().nodes[action.index()].bounds;
                let theme = Theme::light();
                assert_eq!(
                    runtime.dom().get(face_id).unwrap().box_shadow_layers(),
                    theme.elevation(if disabled {
                        Elevation::Level0
                    } else {
                        Elevation::Level3
                    })
                );
                let rest = shadow_left(&idle, face, theme.colors.shadow);
                let x = action_bounds.x + action_bounds.width / 2.;
                let y = action_bounds.y + action_bounds.height / 2.;
                runtime.dispatch(Event::PointerMove { x, y }).unwrap();
                let hover = runtime.render(400., 400., &mut Metrics).unwrap();
                let raised = shadow_left(&hover, face, theme.colors.shadow);
                if disabled {
                    assert!(rest.is_none() && raised.is_none());
                    continue;
                }
                assert!(
                    raised.unwrap() < rest.unwrap(),
                    "hover must raise the painted shadow"
                );
                runtime.dispatch(Event::PointerDown { x, y }).unwrap();
                let pressed = runtime.render(400., 400., &mut Metrics).unwrap();
                assert_eq!(shadow_left(&pressed, face, theme.colors.shadow), rest);
                runtime.dispatch(Event::PointerUp { x, y }).unwrap();
                assert_eq!(runtime.app().hits, 1);
                runtime.dispatch(Event::PointerLeave).unwrap();
                assert_eq!(runtime.focused(), Some("fab"));
                let focused = runtime.render(400., 400., &mut Metrics).unwrap();
                assert_eq!(shadow_left(&focused, face, theme.colors.shadow), rest);
            }
        }
    }
}

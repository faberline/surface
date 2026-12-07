use surface::{Color, ExtendedPaintOp, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{Application, Event, Runtime, SystemColorPair, SystemContrastColors, View};
use surface_material::{
    shape::LayoutDirection, RangeSliderOptions, RangeSliderThumb, SliderInsetIcon,
    StandardSliderMode, StandardSliderOptions, StandardSliderSize, Theme, VectorIcon,
    VerticalStandardSliderPlacement,
};

fn palette() -> SystemContrastColors {
    let pair = |background, foreground| SystemColorPair {
        background,
        foreground,
    };
    SystemContrastColors::new(
        pair(Color(1, 2, 3, 255), Color(4, 5, 6, 255)),
        pair(Color(7, 8, 9, 255), Color(10, 11, 12, 255)),
        pair(Color(13, 14, 15, 255), Color(16, 17, 18, 255)),
    )
    .with_disabled_text(Color(19, 20, 21, 255))
}
#[derive(Clone, Copy)]
enum Form {
    Standard,
    Centered,
    Vertical,
    VerticalCentered,
    Range,
    Inset,
    VerticalInset,
}
struct Demo {
    form: Form,
    forced: bool,
    disabled: bool,
    value: f64,
}
impl Application for Demo {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        let theme = Theme::light();
        let o = StandardSliderOptions {
            id: "slider",
            name: "Volume",
            min: 0.,
            max: 100.,
            value: self.value,
            mode: StandardSliderMode::Discrete { intervals: 4 },
            size: StandardSliderSize::Medium,
            direction: LayoutDirection::LeftToRight,
            disabled: self.disabled,
            engaged: true,
            value_label: Some("50%"),
        };
        let place = VerticalStandardSliderPlacement {
            height: 240.,
            label_room: 140.,
        };
        let icon = VectorIcon::new([[1., 1.], [23., 1.], [12., 23.]]).unwrap();
        let art = SliderInsetIcon {
            icon: &icon,
            at_minimum: None,
        };
        let range = RangeSliderOptions {
            id: "slider",
            name: "Range",
            lower_name: "Low",
            upper_name: "High",
            min: 0.,
            max: 100.,
            lower: 25.,
            upper: 75.,
            mode: o.mode,
            size: o.size,
            direction: o.direction,
            disabled: o.disabled,
            engaged: Some(RangeSliderThumb::Lower),
            lower_label: Some("25%"),
            upper_label: Some("75%"),
        };
        let s = match (self.form, self.forced) {
            (Form::Standard, false) => theme.standard_slider(o, |_| ()),
            (Form::Standard, true) => {
                theme.standard_slider_with_system_colors(o, palette(), |_| ())
            }
            (Form::Centered, false) => theme.centered_slider(o, 25., |_| ()),
            (Form::Centered, true) => {
                theme.centered_slider_with_system_colors(o, 25., palette(), |_| ())
            }
            (Form::Vertical, false) => theme.vertical_standard_slider(o, place, |_| ()),
            (Form::Vertical, true) => {
                theme.vertical_standard_slider_with_system_colors(o, place, palette(), |_| ())
            }
            (Form::VerticalCentered, false) => {
                theme.vertical_centered_slider(o, place, 25., |_| ())
            }
            (Form::VerticalCentered, true) => {
                theme.vertical_centered_slider_with_system_colors(o, place, 25., palette(), |_| ())
            }
            (Form::Range, false) => theme.range_slider(range, |_| ()),
            (Form::Range, true) => theme.range_slider_with_system_colors(range, palette(), |_| ()),
            (Form::Inset, false) => theme.standard_slider_with_inset_icon(o, art, |_| ()),
            (Form::Inset, true) => {
                theme.standard_slider_with_inset_icon_and_system_colors(o, art, palette(), |_| ())
            }
            (Form::VerticalInset, false) => {
                theme.vertical_standard_slider_with_inset_icon(o, place, art, |_| ())
            }
            (Form::VerticalInset, true) => theme
                .vertical_standard_slider_with_inset_icon_and_system_colors(
                    o,
                    place,
                    art,
                    palette(),
                    |_| (),
                ),
        }
        .unwrap();
        View::new(Node::new(Role::Window, "").styled(Style::column().padding(80.))).children([s])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, s: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (s.chars().count() as f32 * size * 0.6, size * 1.5)
    }
}
fn runtime(form: Form, forced: bool, disabled: bool, value: f64) -> Runtime<Demo> {
    let mut r = Runtime::new(Demo {
        form,
        forced,
        disabled,
        value,
    })
    .unwrap();
    r.render_extended(600., 600., &mut Metrics).unwrap();
    r
}
fn node<'a>(r: &'a Runtime<Demo>, name: &str) -> &'a Node {
    r.dom().get(r.dom().by_id(name).unwrap()).unwrap()
}
fn bounds(r: &Runtime<Demo>, name: &str) -> Rect {
    r.computed().unwrap().nodes[r.dom().by_id(name).unwrap().index()].bounds
}

#[test]
fn system_roles_apply_to_all_forms_without_geometry_change() {
    let c = palette();
    for form in [
        Form::Standard,
        Form::Centered,
        Form::Vertical,
        Form::VerticalCentered,
        Form::Range,
        Form::Inset,
        Form::VerticalInset,
    ] {
        let normal = runtime(form, false, false, 50.);
        let mut forced = runtime(form, true, false, 50.);
        for part in ["slider", "slider-active"] {
            assert_eq!(bounds(&normal, part), bounds(&forced, part));
        }
        assert_eq!(
            node(&forced, "slider-active").style().background,
            c.highlight.background
        );
        let inactive = if matches!(form, Form::Centered | Form::VerticalCentered | Form::Range) {
            "slider-inactive-max"
        } else {
            "slider-inactive"
        };
        assert_eq!(
            node(&forced, inactive).style().background,
            c.canvas.background
        );
        assert_eq!(node(&forced, inactive).style().border_width, 1.);
        assert_eq!(
            node(&forced, inactive).style().border_color,
            c.canvas.foreground
        );
        let label = if matches!(form, Form::Range) {
            "slider-lower-label"
        } else {
            "slider-label"
        };
        let label_text = if matches!(form, Form::Range) {
            "slider-lower-label-text"
        } else {
            "slider-label-text"
        };
        assert_eq!(node(&forced, label).style().background, c.button.background);
        assert_eq!(
            node(&forced, label_text).style().foreground,
            c.button.foreground
        );
        forced
            .dispatch(Event::FocusNext { reverse: false })
            .unwrap();
        let paint = forced.render_extended(600., 600., &mut Metrics).unwrap();
        assert!(paint.ops().iter().any(|op| matches!(op,ExtendedPaintOp::Legacy(surface::PaintOp::Stroke { color, width, .. } | surface::PaintOp::ShapeStroke { color, width, .. }) if *color == c.canvas.foreground && *width == 4.)));
    }
}

#[test]
fn disabled_uses_full_gray_and_canvas_backing() {
    let c = palette();
    for form in [
        Form::Standard,
        Form::Centered,
        Form::Vertical,
        Form::VerticalCentered,
        Form::Range,
        Form::Inset,
        Form::VerticalInset,
    ] {
        let r = runtime(form, true, true, 50.);
        assert_eq!(
            node(&r, "slider-active").style().background,
            c.disabled_text.unwrap()
        );
        let id = if matches!(form, Form::Centered | Form::VerticalCentered | Form::Range) {
            "slider-inactive-max"
        } else {
            "slider-inactive"
        };
        assert_eq!(node(&r, id).style().background, c.canvas.background);
        assert_eq!(node(&r, id).style().border_color, c.disabled_text.unwrap());
    }
}

#[test]
fn inset_ink_matches_the_track_it_is_painted_on() {
    let colors = palette();
    for form in [Form::Inset, Form::VerticalInset] {
        for (value, expected) in [
            (0., colors.canvas.foreground),
            (100., colors.highlight.foreground),
        ] {
            let mut r = runtime(form, true, false, value);
            let paint = r.render_extended(600., 600., &mut Metrics).unwrap();
            assert!(paint.ops().iter().any(
                |op| matches!(op, ExtendedPaintOp::FillPath(path) if path.color() == expected)
            ));
        }
    }
}

#[test]
fn discrete_ticks_follow_active_and_inactive_backings() {
    let colors = palette();
    for form in [Form::Standard, Form::Vertical, Form::Range] {
        let r = runtime(form, true, false, 50.);
        assert_eq!(
            node(&r, "slider-tick-1").style().background,
            colors.highlight.foreground
        );
        assert_eq!(
            node(&r, "slider-tick-3").style().background,
            colors.canvas.foreground
        );
    }
}

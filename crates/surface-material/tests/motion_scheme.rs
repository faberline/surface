use surface::{
    Color, Corners, ExtendedDisplayList, ExtendedPaintOp, Length, Node, PaintOp, Role, Style,
    TextMeasurer,
};
use surface_app::{Application, Event, Runtime, View};
use surface_material::motion::{MotionScheme, MotionSpeed, MotionTrack};

#[test]
fn all_twelve_tracks_match_the_pinned_androidx_motion_scheme() {
    use MotionScheme::{Expressive, Standard};
    use MotionSpeed::{Default, Fast, Slow};
    use MotionTrack::{Effects, Spatial};
    for (scheme, track, speed, stiffness, damping) in [
        (Standard, Spatial, Fast, 1400., 0.9),
        (Standard, Spatial, Default, 700., 0.9),
        (Standard, Spatial, Slow, 300., 0.9),
        (Expressive, Spatial, Fast, 800., 0.6),
        (Expressive, Spatial, Default, 380., 0.8),
        (Expressive, Spatial, Slow, 200., 0.8),
        (Standard, Effects, Fast, 3800., 1.),
        (Standard, Effects, Default, 1600., 1.),
        (Standard, Effects, Slow, 800., 1.),
        (Expressive, Effects, Fast, 3800., 1.),
        (Expressive, Effects, Default, 1600., 1.),
        (Expressive, Effects, Slow, 800., 1.),
    ] {
        let spring = scheme.spring(track, speed);
        assert_eq!(
            (spring.track(), spring.stiffness(), spring.damping_ratio()),
            (track, stiffness, damping)
        );
        let node = Node::new(Role::Button, "test");
        if track == Spatial {
            assert_eq!(
                spring
                    .interaction_corners(node)
                    .unwrap()
                    .interaction_corner_spring(),
                Some([stiffness, damping])
            );
        } else {
            assert!(spring.interaction_corners(node).is_none());
        }
    }
}

struct App;
impl Application for App {
    type Message = ();
    fn update(&mut self, _: ()) {}
    fn view(&self) -> View<()> {
        let node = Node::new(Role::Button, "Motion target")
            .id("target")
            .styled(
                Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(48.))
                    .corners(Corners::all(4.))
                    .background(Color::rgb(20, 40, 60)),
            )
            .interaction_corners(Some(Corners::all(16.)), None, None);
        let spring = MotionScheme::Expressive.spring(MotionTrack::Spatial, MotionSpeed::Default);
        View::new(Node::new(Role::Window, "test"))
            .children([View::new(spring.interaction_corners(node).unwrap()).on_press(())])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}
fn frame(r: &mut Runtime<App>, time: f64) -> ExtendedDisplayList {
    r.set_time(time);
    r.render_extended(200., 100., &mut Metrics).unwrap()
}
fn radius(frame: &ExtendedDisplayList) -> f32 {
    frame
        .ops()
        .iter()
        .find_map(|op| match op {
            ExtendedPaintOp::Legacy(PaintOp::Quad { color, radius, .. })
                if *color == Color::rgb(20, 40, 60) =>
            {
                Some(*radius)
            }
            ExtendedPaintOp::Legacy(PaintOp::Shape { color, corners, .. })
                if *color == Color::rgb(20, 40, 60) =>
            {
                Some(corners.top_left)
            }
            _ => None,
        })
        .expect("target paint")
}
#[test]
fn spatial_preset_retargets_without_a_jump_and_reduce_motion_snaps() {
    let mut r = Runtime::new(App).unwrap();
    assert_eq!(radius(&frame(&mut r, 0.)), 4.);
    r.dispatch(Event::PointerMove { x: 20., y: 20. }).unwrap();
    frame(&mut r, 0.);
    let middle = radius(&frame(&mut r, 40.));
    assert!(middle > 4. && middle < 16.);
    assert!(r.needs_frame());
    r.dispatch(Event::PointerLeave).unwrap();
    assert!((radius(&frame(&mut r, 40.)) - middle).abs() < 0.001);
    r.set_reduced_motion(true);
    assert_eq!(radius(&frame(&mut r, 41.)), 4.);
    assert!(!r.needs_frame());
    r.dispatch(Event::PointerMove { x: 20., y: 20. }).unwrap();
    assert_eq!(radius(&frame(&mut r, 42.)), 16.);
    assert!(!r.needs_frame());
}

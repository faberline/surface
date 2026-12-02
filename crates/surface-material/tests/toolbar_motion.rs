use surface::{Align, Length, Node, Role, Style, TextMeasurer};
use surface_app::{AnimationFrame, AnimationUpdate, Application, Event, Runtime, View};
use surface_material::{
    shape::LayoutDirection, Theme, ToolbarContent, ToolbarKind, ToolbarOptions, ToolbarPalette,
    ToolbarSlideEdge, ToolbarVisibility, ToolbarVisibilityMeasurement, ToolbarVisibilityMotion,
};

#[derive(Clone, Copy)]
enum Message {
    Hide,
    Show,
    Collapse,
    Press,
    Body,
}
struct Demo {
    target: ToolbarVisibility,
    motion: ToolbarVisibilityMotion,
    measurement: ToolbarVisibilityMeasurement,
    edge: ToolbarSlideEdge,
    presses: usize,
    fab: bool,
    extras: bool,
    direction: LayoutDirection,
    kind: ToolbarKind,
}
impl Application for Demo {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Hide => self.target = ToolbarVisibility::Hidden,
            Message::Show => self.target = ToolbarVisibility::Expanded,
            Message::Collapse => self.target = ToolbarVisibility::Collapsed,
            Message::Press => self.presses += 1,
            Message::Body => {}
        }
    }
    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let a = self.motion.advance(&frame, self.target);
        let b = self.measurement.advance("tools", &frame);
        AnimationUpdate {
            rebuild: a.rebuild || b.rebuild,
            request_next: a.request_next || b.request_next,
        }
    }
    fn view(&self) -> View<Message> {
        let button = |id| {
            View::new(
                Node::new(Role::Button, id).id(id).styled(
                    Style::row()
                        .width(Length::Px(if id == "action" {
                            70.
                        } else if id == "lead" {
                            75.
                        } else if id == "tail" {
                            63.
                        } else {
                            48.
                        }))
                        .height(Length::Px(48.)),
                ),
            )
            .on_press(if id == "body" {
                Message::Body
            } else {
                Message::Press
            })
            .accessible_activation()
        };
        let bar = Theme::light().toolbar_with_visibility_motion(
            ToolbarOptions {
                id: "tools",
                name: "Tools",
                kind: self.kind,
                palette: ToolbarPalette::Standard,
                direction: self.direction,
                visibility: self.target,
                restore_focus_to: "body",
            },
            ToolbarContent {
                leading: self.extras.then(|| button("lead")).into_iter().collect(),
                core: vec![button("action")],
                trailing: self.extras.then(|| button("tail")).into_iter().collect(),
                fab: self.fab.then(|| button("fab")),
            },
            self.edge,
            &self.motion,
            &self.measurement,
        );
        View::new(Node::new(Role::Window, "Window").styled(Style::column().align(Align::Start)))
            .children([button("body"), bar])
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, s: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (s.len() as f32 * size, size)
    }
}
fn render(r: &mut Runtime<Demo>) {
    r.render(400., 400., &mut Metrics).unwrap();
}
#[test]
fn four_edges_clip_and_remove_input_during_hide() {
    for edge in [
        ToolbarSlideEdge::Top,
        ToolbarSlideEdge::Bottom,
        ToolbarSlideEdge::Left,
        ToolbarSlideEdge::Right,
    ] {
        let mut r = Runtime::new(Demo {
            target: ToolbarVisibility::Expanded,
            motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
            measurement: ToolbarVisibilityMeasurement::default(),
            edge,
            presses: 0,
            fab: false,
            extras: false,
            direction: LayoutDirection::LeftToRight,
            kind: ToolbarKind::FloatingHorizontal,
        })
        .unwrap();
        r.set_time(0.);
        render(&mut r);
        render(&mut r);
        assert!(r.app().measurement.size().is_some());
        r.dispatch(Event::FocusNext { reverse: false }).unwrap();
        r.dispatch(Event::FocusNext { reverse: false }).unwrap();
        assert_eq!(r.focused(), Some("action"));
        r.apply(Message::Hide).unwrap();
        render(&mut r);
        r.set_time(50.);
        render(&mut r);
        assert!(r.app().motion.progress() > 0. && r.app().motion.progress() < 1.);
        let bounds =
            |name: &str| r.computed().unwrap().nodes[r.dom().by_id(name).unwrap().index()].bounds;
        let viewport = bounds("tools-visibility");
        let bar = bounds("tools-layout");
        let (width, height) = r.app().measurement.size().unwrap();
        let fraction = r.app().motion.progress();
        match edge {
            ToolbarSlideEdge::Top => {
                assert!((viewport.height - height * fraction).abs() < 1.);
                assert!(bar.y < viewport.y);
            }
            ToolbarSlideEdge::Bottom => {
                assert!((viewport.height - height * fraction).abs() < 1.);
                assert!((bar.y - viewport.y).abs() < 1.);
            }
            ToolbarSlideEdge::Left => {
                assert!((viewport.width - width * fraction).abs() < 1.);
                assert!(bar.x < viewport.x);
            }
            ToolbarSlideEdge::Right => {
                assert!((viewport.width - width * fraction).abs() < 1.);
                assert!((bar.x - viewport.x).abs() < 1.);
            }
        }
        assert_ne!(r.focused(), Some("action"));
        let action = r.dom().by_id("action").unwrap();
        assert!(r
            .accessibility_frame()
            .unwrap()
            .activation_target(action)
            .is_none());
        r.dispatch(Event::Activate).unwrap();
        r.dispatch(Event::PointerDown {
            x: viewport.x + viewport.width / 2.,
            y: viewport.y + viewport.height / 2.,
        })
        .unwrap();
        r.dispatch(Event::PointerUp {
            x: viewport.x + viewport.width / 2.,
            y: viewport.y + viewport.height / 2.,
        })
        .unwrap();
        assert_eq!(r.app().presses, 0);
        r.apply(Message::Show).unwrap();
        render(&mut r);
        r.set_time(500.);
        render(&mut r);
        assert_eq!(r.app().motion.progress(), 1.);
    }
}

#[test]
fn initially_hidden_has_no_descendants_and_reveals_without_measurement() {
    for edge in [
        ToolbarSlideEdge::Top,
        ToolbarSlideEdge::Bottom,
        ToolbarSlideEdge::Left,
        ToolbarSlideEdge::Right,
    ] {
        let mut r = Runtime::new(Demo {
            target: ToolbarVisibility::Hidden,
            motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Hidden),
            measurement: ToolbarVisibilityMeasurement::default(),
            edge,
            presses: 0,
            fab: false,
            extras: false,
            direction: LayoutDirection::LeftToRight,
            kind: ToolbarKind::FloatingHorizontal,
        })
        .unwrap();
        r.set_time(0.);
        render(&mut r);
        assert!(r.dom().by_id("tools-layout").is_none());
        assert!(r.dom().by_id("action").is_none());
        assert!(r.app().measurement.size().is_none());
        r.apply(Message::Show).unwrap();
        render(&mut r);
        render(&mut r);
        assert!(r.app().measurement.size().is_some());
        r.set_time(500.);
        render(&mut r);
        assert_eq!(r.app().motion.progress(), 1.);
        assert!(r.dom().by_id("action").is_some());
        assert!(
            !r.dom()
                .get(r.dom().by_id("tools-visibility").unwrap())
                .unwrap()
                .style()
                .clip
        );
        r.apply(Message::Hide).unwrap();
        render(&mut r);
        r.set_time(1000.);
        render(&mut r);
        assert!(r.dom().by_id("action").is_none());
    }
}

#[test]
fn collapsing_with_fab_keeps_its_focus_and_reverses_continuously() {
    let mut r = Runtime::new(Demo {
        target: ToolbarVisibility::Expanded,
        motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
        measurement: ToolbarVisibilityMeasurement::default(),
        edge: ToolbarSlideEdge::Bottom,
        presses: 0,
        fab: true,
        extras: false,
        direction: LayoutDirection::LeftToRight,
        kind: ToolbarKind::FloatingHorizontal,
    })
    .unwrap();
    r.set_time(0.);
    render(&mut r);
    render(&mut r);
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    assert_eq!(r.focused(), Some("fab"));
    let full = r.computed().unwrap().nodes[r.dom().by_id("tools-layout").unwrap().index()]
        .bounds
        .width;
    r.apply(Message::Collapse).unwrap();
    render(&mut r);
    r.set_time(50.);
    render(&mut r);
    let fraction = r.app().motion.expansion();
    assert!(fraction > 0. && fraction < 1.);
    let partial = r.computed().unwrap().nodes[r.dom().by_id("tools-layout").unwrap().index()]
        .bounds
        .width;
    assert!(partial < full && partial > 48.);
    assert_eq!(r.focused(), Some("fab"));
    assert!(r
        .accessibility_frame()
        .unwrap()
        .activation_target(r.dom().by_id("fab").unwrap())
        .is_some());
    assert!(r
        .accessibility_frame()
        .unwrap()
        .activation_target(r.dom().by_id("action").unwrap())
        .is_none());
    r.apply(Message::Show).unwrap();
    render(&mut r);
    assert!((r.app().motion.expansion() - fraction).abs() < 0.001);
    r.set_time(500.);
    render(&mut r);
    assert_eq!(r.app().motion.expansion(), 1.);
    assert_eq!(r.focused(), Some("fab"));
}

#[test]
fn collapsing_without_fab_retains_core_and_actual_sized_items() {
    let mut r = Runtime::new(Demo {
        target: ToolbarVisibility::Expanded,
        motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
        measurement: ToolbarVisibilityMeasurement::default(),
        edge: ToolbarSlideEdge::Bottom,
        presses: 0,
        fab: false,
        extras: true,
        direction: LayoutDirection::LeftToRight,
        kind: ToolbarKind::FloatingHorizontal,
    })
    .unwrap();
    r.set_time(0.);
    render(&mut r);
    render(&mut r);
    let bounds = |r: &Runtime<Demo>, id: &str| {
        r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds
    };
    assert_eq!(bounds(&r, "lead").width, 75.);
    assert_eq!(bounds(&r, "tail").width, 63.);
    let full = bounds(&r, "tools").width;
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::Edit {
        key: surface_app::EditKey::Right,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(r.focused(), Some("action"));
    r.apply(Message::Collapse).unwrap();
    render(&mut r);
    r.set_time(50.);
    render(&mut r);
    let partial = bounds(&r, "tools").width;
    assert!(partial < full && partial > 70.);
    assert_eq!(r.focused(), Some("action"));
    assert!(r
        .accessibility_frame()
        .unwrap()
        .activation_target(r.dom().by_id("lead").unwrap())
        .is_none());
    let progress = r.app().motion.expansion();
    r.apply(Message::Show).unwrap();
    render(&mut r);
    assert!((r.app().motion.expansion() - progress).abs() < 0.001);
    r.set_time(500.);
    render(&mut r);
    assert_eq!(r.focused(), Some("action"));
    assert_eq!(bounds(&r, "lead").width, 75.);
    r.apply(Message::Collapse).unwrap();
    render(&mut r);
    r.set_time(1000.);
    render(&mut r);
    assert!(r.dom().by_id("lead").is_none());
    assert!(r.dom().by_id("tail").is_none());
    assert_eq!(r.focused(), Some("action"));
}

#[test]
fn rtl_collapsing_respects_reduced_motion_and_keeps_core() {
    let mut r = Runtime::new(Demo {
        target: ToolbarVisibility::Expanded,
        motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
        measurement: ToolbarVisibilityMeasurement::default(),
        edge: ToolbarSlideEdge::Right,
        presses: 0,
        fab: false,
        extras: true,
        direction: LayoutDirection::RightToLeft,
        kind: ToolbarKind::FloatingHorizontal,
    })
    .unwrap();
    r.set_time(0.);
    render(&mut r);
    render(&mut r);
    let x = |r: &Runtime<Demo>, id: &str| {
        r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()]
            .bounds
            .x
    };
    assert!(x(&r, "lead") > x(&r, "action"));
    assert!(x(&r, "action") > x(&r, "tail"));
    r.set_reduced_motion(true);
    r.apply(Message::Collapse).unwrap();
    render(&mut r);
    assert_eq!(r.app().motion.expansion(), 0.);
    assert!(r.dom().by_id("lead").is_none());
    assert!(r.dom().by_id("tail").is_none());
    assert!(r.dom().by_id("action").is_some());
    r.apply(Message::Show).unwrap();
    render(&mut r);
    assert_eq!(r.app().motion.expansion(), 1.);
    assert!(x(&r, "lead") > x(&r, "action"));
}

#[test]
fn vertical_optional_items_collapse_without_losing_core_focus() {
    let mut r = Runtime::new(Demo {
        target: ToolbarVisibility::Expanded,
        motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Expanded),
        measurement: ToolbarVisibilityMeasurement::default(),
        edge: ToolbarSlideEdge::Right,
        presses: 0,
        fab: false,
        extras: true,
        direction: LayoutDirection::LeftToRight,
        kind: ToolbarKind::FloatingVertical,
    })
    .unwrap();
    r.set_time(0.);
    render(&mut r);
    render(&mut r);
    let bounds = |r: &Runtime<Demo>, id: &str| {
        r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds
    };
    let full = bounds(&r, "tools").height;
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::FocusNext { reverse: false }).unwrap();
    r.dispatch(Event::Edit {
        key: surface_app::EditKey::Down,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(r.focused(), Some("action"));
    r.apply(Message::Collapse).unwrap();
    render(&mut r);
    r.set_time(50.);
    render(&mut r);
    assert!(bounds(&r, "tools").height < full);
    assert_eq!(r.focused(), Some("action"));
    r.set_time(500.);
    render(&mut r);
    assert!(r.dom().by_id("lead").is_none());
    assert!(r.dom().by_id("tail").is_none());
    assert_eq!(r.focused(), Some("action"));
}

#[test]
fn initially_collapsed_reveals_unmeasured_optional_content() {
    for fab in [false, true] {
        let mut r = Runtime::new(Demo {
            target: ToolbarVisibility::Collapsed,
            motion: ToolbarVisibilityMotion::new(ToolbarVisibility::Collapsed),
            measurement: ToolbarVisibilityMeasurement::default(),
            edge: ToolbarSlideEdge::Bottom,
            presses: 0,
            fab,
            extras: true,
            direction: LayoutDirection::LeftToRight,
            kind: ToolbarKind::FloatingHorizontal,
        })
        .unwrap();
        r.set_time(0.);
        render(&mut r);
        render(&mut r);
        assert!(r.dom().by_id("lead").is_none());
        r.apply(Message::Show).unwrap();
        render(&mut r);
        render(&mut r);
        r.set_time(50.);
        render(&mut r);
        assert!(r.app().motion.expansion() > 0. && r.app().motion.expansion() < 1.);
        r.set_time(500.);
        render(&mut r);
        assert_eq!(r.app().motion.expansion(), 1.);
        let bounds =
            |id: &str| r.computed().unwrap().nodes[r.dom().by_id(id).unwrap().index()].bounds;
        assert_eq!(bounds("lead").width, 75.);
        assert_eq!(bounds("tail").width, 63.);
    }
}

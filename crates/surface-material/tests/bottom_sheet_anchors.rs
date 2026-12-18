use surface::{Length, Node, Role, Style, TextMeasurer};
use surface_app::{Application, Event, NestedSheetEvent, Runtime, VerticalDrag, View};
use surface_material::{
    shape::LayoutDirection, AnchoredBottomSheetMotion, BottomSheetAnchor, BottomSheetAnchors,
    BottomSheetContent, BottomSheetHeights, BottomSheetMotion, BottomSheetOptions,
    BottomSheetPresentation, BottomSheetState, Theme,
};

#[derive(Clone)]
enum Message {
    Open,
    Close,
    Toggle,
    Drag(VerticalDrag),
}
struct Demo {
    motion: AnchoredBottomSheetMotion,
    presentation: BottomSheetPresentation,
}
impl Application for Demo {
    type Message = Message;
    fn update(&mut self, message: Message) {
        match message {
            Message::Open => self.motion.set_state(BottomSheetAnchor::PartiallyExpanded),
            Message::Close => self.motion.set_state(BottomSheetAnchor::Closed),
            Message::Toggle => self.motion.set_state(BottomSheetAnchor::Expanded),
            Message::Drag(event) => self.motion.apply(event),
        }
        self.motion.advance(None, true);
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let body = View::new(
            Node::new(Role::Group, "").styled(Style::column().height(Length::Percent(1.))),
        )
        .children([theme.button("open", "Open", Message::Open)]);
        theme.bottom_sheet_with_anchors(
            BottomSheetOptions {
                id: "sheet",
                title: "Details",
                handle_label: "Expand details",
                close_label: "Close details",
                restore_focus_to: "open",
                presentation: self.presentation,
                heights: BottomSheetHeights::new(200., 500.),
            },
            &self.motion,
            BottomSheetContent {
                body,
                panel: theme.button("panel-action", "Apply", Message::Toggle),
                on_toggle: Message::Toggle,
                on_dismiss: Message::Close,
            },
            Message::Drag,
        )
    }
}
struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size * 1.5)
    }
}
#[test]
fn partial_sheet_named_close_and_focus_restore_in_both_presentations() {
    for presentation in [
        BottomSheetPresentation::Standard,
        BottomSheetPresentation::Modal,
    ] {
        let anchors = BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(350.));
        let mut runtime = Runtime::new(Demo {
            motion: AnchoredBottomSheetMotion::new(
                BottomSheetAnchor::Closed,
                anchors,
                presentation,
            ),
            presentation,
        })
        .unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        runtime.activate("open").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        let id = runtime.dom().by_id("sheet").unwrap();
        assert!((runtime.computed().unwrap().nodes[id.index()].bounds.height - 350.).abs() < 0.1);
        let close = runtime
            .dom()
            .get(runtime.dom().by_id("sheet-close").unwrap())
            .unwrap();
        assert_eq!(close.name(), "Close details");
        runtime.activate("sheet-handle").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Expanded);
        runtime.activate("sheet-close").unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Closed);
        assert_eq!(runtime.focused(), Some("open"));
        runtime.activate("open").unwrap();
        runtime.render(400., 600., &mut Metrics).unwrap();
        runtime.activate("sheet-handle").unwrap();
        runtime.dispatch(Event::Cancel).unwrap();
        assert_eq!(runtime.app().motion.state(), BottomSheetAnchor::Closed);
        assert_eq!(runtime.focused(), Some("open"));
    }
}

fn anchored(state: BottomSheetAnchor) -> AnchoredBottomSheetMotion {
    AnchoredBottomSheetMotion::new(
        state,
        BottomSheetAnchors::new(BottomSheetHeights::new(200., 500.), Some(350.)),
        BottomSheetPresentation::Modal,
    )
}

#[test]
fn the_handle_and_nested_content_cannot_steal_each_others_drag() {
    let mut motion = anchored(BottomSheetAnchor::PartiallyExpanded);
    let preview = |position| NestedSheetEvent::Preview {
        position,
        velocity_y: 0.,
    };
    motion.apply_nested_touch(preview(420.));
    motion.apply(VerticalDrag::Move { delta_y: 100. });
    motion.apply(VerticalDrag::Cancel);
    assert!(motion.is_dragging());
    assert_eq!(motion.visible_height(), 420.);
    motion.apply_nested_touch(NestedSheetEvent::Cancel);
    assert!(motion.is_settling());
    motion.apply_nested_touch(preview(100.));
    assert_eq!(motion.visible_height(), 420.);
    assert_eq!(motion.advance(None, true).1, None);

    motion.apply(VerticalDrag::Move { delta_y: 100. });
    motion.apply_nested_touch(preview(500.));
    motion.apply_nested_touch(NestedSheetEvent::Cancel);
    assert_eq!(motion.visible_height(), 250.);
    assert!(motion.is_dragging());
    motion.apply(VerticalDrag::Cancel);
    assert_eq!(motion.advance(None, true).1, None);
    assert_eq!(motion.visible_height(), 350.);
}

#[test]
fn invalid_drag_samples_do_not_corrupt_an_anchor_or_commit_a_new_state() {
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut motion = anchored(BottomSheetAnchor::Peek);
        motion.apply(VerticalDrag::Cancel);
        motion.apply_nested_touch(NestedSheetEvent::Cancel);
        motion.apply(VerticalDrag::Move { delta_y: invalid });
        motion.apply_nested_touch(NestedSheetEvent::Preview {
            position: invalid,
            velocity_y: 0.,
        });
        assert!(!motion.is_dragging());
        assert_eq!(motion.visible_height(), 200.);
        motion.apply(VerticalDrag::Move { delta_y: -110. });
        motion.apply(VerticalDrag::End {
            delta_y: invalid,
            velocity_y: -4.,
        });
        assert_eq!(motion.advance(Some(f64::NAN), false).1, None);
        assert_eq!(motion.visible_height(), 200.);
        motion.apply_nested_touch(NestedSheetEvent::Preview {
            position: 490.,
            velocity_y: -10.,
        });
        motion.apply_nested_touch(NestedSheetEvent::End {
            position: invalid,
            velocity_y: -10.,
        });
        assert_eq!(motion.advance(None, true).1, None);
        assert_eq!(motion.state(), BottomSheetAnchor::Peek);
        assert_eq!(motion.visible_height(), 200.);
    }
}

#[test]
fn anchor_ties_keep_the_original_state_and_closing_frames_do_not_rewind() {
    use BottomSheetAnchor::{Closed, Expanded, PartiallyExpanded};
    let mut motion = anchored(Expanded);
    motion.set_state(Expanded);
    assert!(!motion.is_settling());
    motion.apply(VerticalDrag::End {
        delta_y: 75.,
        velocity_y: f32::NAN,
    });
    assert_eq!(motion.advance(None, true).1, None);
    assert_eq!(motion.state(), Expanded);

    motion.set_state(PartiallyExpanded);
    assert!(motion.advance(Some(0.), false).0.request_next);
    motion.advance(Some(100.), false);
    let midway = motion.visible_height();
    assert!(midway > 350. && midway < 500.);
    motion.advance(Some(50.), false);
    assert_eq!(motion.visible_height(), midway);
    let (end, intent) = motion.advance(Some(1000.), false);
    assert!(end.rebuild && !end.request_next);
    assert_eq!(intent, None);
    assert_eq!(motion.visible_height(), 350.);

    // Landing exactly on a different anchor still sends one completion.
    motion.apply(VerticalDrag::End {
        delta_y: 350.,
        velocity_y: 0.,
    });
    assert_eq!(motion.advance(Some(1100.), false).1, Some(Closed));
    assert_eq!(motion.advance(Some(1100.), false).1, None);
    motion.apply(VerticalDrag::Move { delta_y: -80. });
    assert!(!motion.is_dragging());
    assert_eq!(motion.visible_height(), 0.);
}

#[test]
fn collapsed_anchors_have_no_invisible_intermediate_state() {
    let anchors = BottomSheetAnchors::new(BottomSheetHeights::new(300., 300.), None);
    let mut sheet = AnchoredBottomSheetMotion::new(
        BottomSheetAnchor::Expanded,
        anchors,
        BottomSheetPresentation::Standard,
    );
    sheet.apply(VerticalDrag::End {
        delta_y: 200.,
        velocity_y: 10.,
    });
    assert_eq!(sheet.advance(None, true).1, None);
    assert_eq!(sheet.state(), BottomSheetAnchor::Expanded);
    assert_eq!(sheet.visible_height(), 300.);
}

#[test]
fn a_two_state_sheet_rejects_drags_while_closed_or_settling() {
    use BottomSheetState::{Closed, Expanded, Peek};
    let mut sheet = BottomSheetMotion::new(
        Closed,
        BottomSheetHeights::new(200., 500.),
        BottomSheetPresentation::Modal,
    );
    sheet.apply(VerticalDrag::Move { delta_y: -80. });
    assert_eq!(sheet.visible_height(), 0.);
    sheet.set_state(Peek);
    sheet.set_state(Peek);
    sheet.apply(VerticalDrag::Move { delta_y: -80. });
    assert!(!sheet.is_dragging());
    assert_eq!(sheet.advance(Some(f64::INFINITY), false).1, None);
    assert_eq!(sheet.visible_height(), 200.);
    sheet.apply(VerticalDrag::Move { delta_y: f32::NAN });
    sheet.apply(VerticalDrag::Cancel);
    assert!(!sheet.is_dragging());
    sheet.apply(VerticalDrag::Move { delta_y: -120. });
    sheet.apply(VerticalDrag::End {
        delta_y: f32::INFINITY,
        velocity_y: 0.,
    });
    assert_eq!(sheet.advance(None, true).1, None);
    assert_eq!(sheet.visible_height(), 200.);
    sheet.apply(VerticalDrag::End {
        delta_y: -300.,
        velocity_y: 0.,
    });
    assert_eq!(sheet.advance(Some(1.), false).1, Some(Expanded));
    assert!(!sheet.is_settling());
}

struct MotionSheet {
    nested: bool,
    state: BottomSheetState,
}

impl Application for MotionSheet {
    type Message = ();
    fn update(&mut self, _: ()) {}

    fn view(&self) -> View<()> {
        let heights = BottomSheetHeights::new(200., 500.);
        let theme = Theme::light();
        let options = BottomSheetOptions {
            id: "sheet",
            title: "Details",
            handle_label: "Expand",
            close_label: "Close",
            restore_focus_to: "open",
            presentation: BottomSheetPresentation::Modal,
            heights,
        };
        let content = BottomSheetContent {
            body: theme.button("open", "Open", ()),
            panel: theme.button("apply", "Apply", ()),
            on_toggle: (),
            on_dismiss: (),
        };
        if self.nested {
            let mut motion = anchored(BottomSheetAnchor::Peek);
            motion.set_state(match self.state {
                BottomSheetState::Expanded => BottomSheetAnchor::Expanded,
                BottomSheetState::Closed => BottomSheetAnchor::Closed,
                _ => BottomSheetAnchor::Peek,
            });
            theme.bottom_sheet_with_nested_touch(
                options,
                &motion,
                LayoutDirection::LeftToRight,
                content,
                |_| (),
                |_| (),
            )
        } else {
            let mut motion =
                BottomSheetMotion::new(BottomSheetState::Peek, heights, options.presentation);
            motion.set_state(self.state);
            theme.bottom_sheet_with_motion(options, self.state, &motion, content, |_| ())
        }
    }
}

#[test]
fn nested_and_handle_only_builders_keep_the_current_height_until_the_first_tick() {
    use BottomSheetState::{Closed, Expanded, Peek};
    for nested in [false, true] {
        for state in [Peek, Expanded, Closed] {
            let mut runtime = Runtime::new(MotionSheet { nested, state }).unwrap();
            runtime.render(400., 600., &mut Metrics).unwrap();
            let id = runtime.dom().by_id("sheet").unwrap();
            assert_eq!(
                runtime.computed().unwrap().nodes[id.index()].bounds.height,
                200.
            );
        }
    }
}

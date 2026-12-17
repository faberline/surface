use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use surface::{Insets, Length, Node, Role, Style, TextMeasurer};
use surface_app::{
    AccessibilityFocusResult, Application, Event, NestedSheetBounds, NestedSheetEvent,
    NestedTouchOrder, NestedTouchSession, Runtime, ScrollTarget, VerticalDragSession,
    VerticalScroll, VerticalScrollResponse, View,
};

type ObservedScroll = (NestedSheetEvent, Option<VerticalScroll>, Option<String>);

#[derive(Default)]
struct App {
    session: NestedTouchSession,
    events: Vec<NestedSheetEvent>,
    replace: bool,
    fail_preview: bool,
    fail_end: bool,
    invalid: Rc<Cell<bool>>,
    horizontal: bool,
    button: bool,
    anonymous_content: bool,
    competitor: Rc<Cell<u8>>,
    drag_session: VerticalDragSession,
    expand_viewport: bool,
    modal: bool,
    order: NestedTouchOrder,
    child_custom: Rc<Cell<bool>>,
    observed: Option<Rc<RefCell<Vec<ObservedScroll>>>>,
    overlay_passthrough: Option<bool>,
}

impl Application for App {
    type Message = NestedSheetEvent;

    fn update(&mut self, event: Self::Message) {
        self.events.push(event);
        if self.fail_preview && matches!(event, NestedSheetEvent::Preview { .. }) {
            self.invalid.set(true);
        }
        if self.fail_end && matches!(event, NestedSheetEvent::End { .. }) {
            self.invalid.set(true);
        }
        if self.replace {
            self.session = NestedTouchSession::new();
        }
    }

    fn view(&self) -> View<Self::Message> {
        let expanded = self.expand_viewport
            && self
                .events
                .iter()
                .rev()
                .find_map(|event| match event {
                    NestedSheetEvent::Preview { position, .. }
                    | NestedSheetEvent::End { position, .. } => Some(*position >= 100.),
                    _ => None,
                })
                .unwrap_or(false);
        let content_node = Node::new(
            if self.button {
                Role::Button
            } else {
                Role::Group
            },
            "content",
        )
        .styled(
            Style::column()
                .height(Length::Px(300.))
                .width(Length::Px(if self.horizontal { 300. } else { 100. })),
        );
        let content_node = if self.anonymous_content {
            content_node
        } else {
            content_node.id("content")
        };
        let content = View::new(content_node);
        let content = if self.button {
            content.on_press(NestedSheetEvent::Cancel)
        } else {
            content
        };
        let child = View::new(
            Node::new(Role::Group, "scroll").id("scroll").styled(
                Style::column()
                    .height(Length::Px(if expanded { 300. } else { 100. }))
                    .width(Length::Px(100.))
                    .clip(true),
            ),
        )
        .children([content]);
        let child = if self.horizontal || self.competitor.get() == 1 {
            child.horizontal_touch_scroll()
        } else {
            child
        };
        let child = if self.child_custom.get() {
            child.on_vertical_scroll(|scroll| {
                Some(VerticalScrollResponse {
                    consumed: scroll.delta,
                    message: NestedSheetEvent::Cancel,
                })
            })
        } else {
            child
        };
        let duplicate = self
            .invalid
            .get()
            .then(|| View::new(Node::new(Role::Group, "duplicate").id("scroll")));
        let node = Node::new(
            if self.modal {
                Role::Dialog
            } else {
                Role::Window
            },
            "window",
        )
        .id("sheet")
        .styled(
            Style::column()
                .width(Length::Px(100.))
                .height(Length::Px(if self.expand_viewport { 300. } else { 100. })),
        );
        let node = if self.modal { node.tab_index(-1) } else { node };
        let bounds = NestedSheetBounds {
            position: 50.,
            min: 0.,
            max: 100.,
        };
        let focus_probe = self.observed.is_some().then(|| {
            View::new(
                Node::new(Role::Button, "focus probe")
                    .id("focus-probe")
                    .styled(
                        Style::column()
                            .absolute(Insets::all(0.))
                            .width(Length::Px(12.))
                            .height(Length::Px(12.)),
                    ),
            )
            .on_press(NestedSheetEvent::Cancel)
        });
        let overlay = self.overlay_passthrough.map(|passthrough| {
            let mut style = Style::column().absolute(Insets::all(0.));
            style.z_index = 10;
            let overlay = View::new(Node::new(Role::Group, "").id("overlay").styled(style))
                .children([View::new(
                    Node::new(Role::Button, "overlay action")
                        .id("overlay-action")
                        .styled(Style::row().width(Length::Px(24.)).height(Length::Px(24.))),
                )
                .on_press(NestedSheetEvent::Cancel)]);
            if passthrough {
                overlay.pass_nested_touch_through_layout()
            } else {
                overlay
            }
        });
        let sheet = match self.observed.clone() {
            Some(observed) => View::new(node).on_nested_vertical_touch_with_scroll(
                self.session.clone(),
                "scroll",
                bounds,
                self.order,
                move |event, scroll, focus| {
                    observed
                        .borrow_mut()
                        .push((event, scroll, focus.map(str::to_owned)));
                    event
                },
            ),
            None => View::new(node).on_nested_vertical_touch_with_order(
                self.session.clone(),
                "scroll",
                bounds,
                self.order,
                |event| event,
            ),
        }
        .children(
            std::iter::once(child)
                .chain(duplicate)
                .chain(focus_probe)
                .chain(overlay),
        );
        let sheet = if self.competitor.get() == 2 {
            sheet.on_vertical_drag(self.drag_session.clone(), |_| NestedSheetEvent::Cancel)
        } else {
            sheet
        };
        if self.modal {
            let backdrop = Node::new(Role::Group, "backdrop").id("backdrop").styled(
                Style::default()
                    .fixed(Default::default())
                    .width(Length::Percent(1.))
                    .height(Length::Percent(1.)),
            );
            View::new(Node::new(Role::Window, "root"))
                .children([sheet.modal_with_backdrop(backdrop, NestedSheetEvent::Cancel)])
        } else {
            sheet
        }
    }
}

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, _: &str, _: f32, _: Option<f32>) -> (f32, f32) {
        (0., 0.)
    }
}

fn render(runtime: &mut Runtime<App>) {
    runtime.render(100., 100., &mut Metrics).unwrap();
}
fn touch(runtime: &mut Runtime<App>, event: Event) {
    runtime.dispatch_touch(event).unwrap();
}

#[test]
fn one_contact_transfers_residual_and_reverses() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 10.);
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 100., .. })
    ));
    touch(&mut runtime, Event::PointerMove { x: 20., y: 95. });
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 0.);
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 35., .. })
    ));
    touch(&mut runtime, Event::PointerUp { x: 20., y: 95. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::End { position: 35., .. })
    ));
}

#[test]
fn replacement_session_receives_no_old_end_or_cancel() {
    let mut runtime = Runtime::new(App {
        replace: true,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    render(&mut runtime);
    touch(&mut runtime, Event::PointerUp { x: 20., y: 20. });
    assert_eq!(runtime.app().events.len(), 1);
}

#[test]
fn cancel_restores_owned_scroll_and_sends_one_cancel() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    runtime.cancel_pointer().unwrap();
    runtime.cancel_pointer().unwrap();
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 0.);
    assert_eq!(
        runtime
            .app()
            .events
            .iter()
            .filter(|event| matches!(event, NestedSheetEvent::Cancel))
            .count(),
        1
    );
}

#[test]
fn horizontal_motion_does_not_send_sheet_events() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 60. });
    touch(&mut runtime, Event::PointerMove { x: 70., y: 60. });
    touch(&mut runtime, Event::PointerUp { x: 70., y: 60. });
    assert!(runtime.app().events.is_empty());
}

#[test]
fn failed_rebuild_defers_cancel_until_same_session_recovers() {
    let invalid = Rc::new(Cell::new(false));
    let mut runtime = Runtime::new(App {
        fail_preview: true,
        invalid: invalid.clone(),
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    assert!(runtime
        .dispatch_touch(Event::PointerMove { x: 20., y: 20. })
        .is_err());
    assert_eq!(runtime.app().events.len(), 1);
    invalid.set(false);
    runtime.flush().unwrap();
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Cancel)
    ));
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 0.);
    runtime.flush().unwrap();
    assert_eq!(runtime.app().events.len(), 2);
}

#[test]
fn failed_rebuild_never_cancels_replacement_session() {
    let invalid = Rc::new(Cell::new(false));
    let mut runtime = Runtime::new(App {
        replace: true,
        fail_preview: true,
        invalid: invalid.clone(),
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    assert!(runtime
        .dispatch_touch(Event::PointerMove { x: 20., y: 20. })
        .is_err());
    invalid.set(false);
    runtime.flush().unwrap();
    assert_eq!(runtime.app().events.len(), 1);
}

#[test]
fn new_contact_discards_old_deferred_cancel() {
    let invalid = Rc::new(Cell::new(false));
    let mut runtime = Runtime::new(App {
        fail_preview: true,
        invalid: invalid.clone(),
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    assert!(runtime
        .dispatch_touch(Event::PointerMove { x: 20., y: 20. })
        .is_err());
    invalid.set(false);
    touch(&mut runtime, Event::PointerDown { x: 30., y: 80. });
    runtime.flush().unwrap();
    assert_eq!(runtime.app().events.len(), 1);
}

#[test]
fn horizontal_competitor_keeps_its_existing_touch_route() {
    let mut runtime = Runtime::new(App {
        horizontal: true,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 80., y: 50. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 50. });
    render(&mut runtime);
    assert!(runtime.scroll_metrics("scroll").unwrap().offset.0 > 0.);
    assert!(runtime.app().events.is_empty());
}

#[test]
fn pending_child_tap_activates_and_focuses_once() {
    let mut runtime = Runtime::new(App {
        button: true,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 50. });
    assert_ne!(runtime.focused(), Some("content"));
    touch(&mut runtime, Event::PointerUp { x: 20., y: 50. });
    assert_eq!(runtime.focused(), Some("content"));
    assert_eq!(runtime.app().events, [NestedSheetEvent::Cancel]);
}

#[test]
fn failed_terminal_rebuild_does_not_retry_end_or_send_cancel() {
    let invalid = Rc::new(Cell::new(false));
    let mut runtime = Runtime::new(App {
        fail_end: true,
        invalid: invalid.clone(),
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    assert!(runtime
        .dispatch_touch(Event::PointerUp { x: 20., y: 20. })
        .is_err());
    assert!(matches!(
        runtime.app().events.as_slice(),
        [NestedSheetEvent::End { .. }]
    ));
    invalid.set(false);
    runtime.flush().unwrap();
    assert_eq!(runtime.app().events.len(), 1);
}

#[test]
fn blank_touch_on_anonymous_content_uses_stable_scroller_ancestor() {
    let mut runtime = Runtime::new(App {
        anonymous_content: true,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { .. })
    ));
}

#[test]
fn rebuilt_competitors_retire_pending_and_claimed_routes() {
    for kind in [1, 2] {
        for claimed in [false, true] {
            let competitor = Rc::new(Cell::new(0));
            let mut runtime = Runtime::new(App {
                competitor: competitor.clone(),
                ..App::default()
            })
            .unwrap();
            render(&mut runtime);
            touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
            if claimed {
                touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
                assert!(matches!(
                    runtime.app().events.as_slice(),
                    [NestedSheetEvent::Preview { .. }]
                ));
            }
            competitor.set(kind);
            runtime.flush().unwrap();
            if claimed {
                assert!(matches!(
                    runtime.app().events.as_slice(),
                    [NestedSheetEvent::Preview { .. }, NestedSheetEvent::Cancel]
                ));
            } else {
                assert!(runtime.app().events.is_empty());
            }
            render(&mut runtime);
            touch(&mut runtime, Event::PointerUp { x: 20., y: 20. });
            assert_eq!(runtime.app().events.len(), if claimed { 2 } else { 0 });
        }
    }
}

#[test]
fn expanding_viewport_clamp_keeps_the_same_contact_through_reversal() {
    let mut runtime = Runtime::new(App {
        expand_viewport: true,
        ..App::default()
    })
    .unwrap();
    runtime.render(100., 300., &mut Metrics).unwrap();
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    runtime.render(100., 300., &mut Metrics).unwrap();
    let metrics = runtime.scroll_metrics("scroll").unwrap();
    assert_eq!(metrics.viewport.1, 300.);
    assert_eq!(metrics.offset.1, 0.);
    touch(&mut runtime, Event::PointerMove { x: 20., y: 30. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 100., .. })
    ));
    touch(&mut runtime, Event::PointerMove { x: 20., y: 40. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 90., .. })
    ));
    touch(&mut runtime, Event::PointerUp { x: 20., y: 40. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::End { position: 90., .. })
    ));
    assert!(!runtime
        .app()
        .events
        .iter()
        .any(|event| matches!(event, NestedSheetEvent::Cancel)));
}

#[test]
fn explicit_scroll_request_remains_an_external_writer() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    assert!(runtime.scroll_to("scroll", ScrollTarget::Offset { x: 0., y: 30. }));
    render(&mut runtime);
    touch(&mut runtime, Event::PointerMove { x: 20., y: 25. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Cancel)
    ));
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 30.);
}

#[test]
fn focusable_modal_sheet_routes_blank_content_touch() {
    let mut runtime = Runtime::new(App {
        modal: true,
        anonymous_content: true,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 100., .. })
    ));
    touch(&mut runtime, Event::PointerUp { x: 20., y: 20. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::End { position: 100., .. })
    ));
}

#[test]
fn sheet_first_with_wheel_hook_reveals_on_reversal_and_cancels_both() {
    let app = App {
        order: NestedTouchOrder::SheetFirst,
        ..App::default()
    };
    app.child_custom.set(true);
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 10.);
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 100., .. })
    ));
    touch(&mut runtime, Event::PointerMove { x: 20., y: 30. });
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 10.);
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 90., .. })
    ));
    assert!(!runtime
        .app()
        .events
        .iter()
        .any(|event| matches!(event, NestedSheetEvent::Cancel)));
    assert!(runtime.cancel_touch_scroll_capture().unwrap());
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 0.);
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Cancel)
    ));
}

#[test]
fn route_observes_applied_child_scroll_before_release_or_cancel() {
    let observed = Rc::new(RefCell::new(Vec::new()));
    let mut runtime = Runtime::new(App {
        observed: Some(observed.clone()),
        order: NestedTouchOrder::SheetFirst,
        ..App::default()
    })
    .unwrap();
    render(&mut runtime);
    let content = runtime.dom().by_id("focus-probe").unwrap();
    let focus = runtime
        .accessibility_frame()
        .unwrap()
        .focus_target(content)
        .unwrap();
    assert_eq!(
        runtime.accessibility_focus(&focus).unwrap(),
        AccessibilityFocusResult::Moved
    );
    render(&mut runtime);

    touch(&mut runtime, Event::PointerDown { x: 20., y: 90. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 15. });
    render(&mut runtime);
    touch(&mut runtime, Event::PointerUp { x: 20., y: 10. });
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 30.);
    {
        let records = observed.borrow();
        let [(preview, Some(movement), pointer_focus), (end, Some(release), _)] =
            records.as_slice()
        else {
            panic!("expected one preview and one end: {records:?}");
        };
        assert!(matches!(preview, NestedSheetEvent::Preview { .. }));
        assert!(matches!(end, NestedSheetEvent::End { .. }));
        assert_eq!(
            *movement,
            VerticalScroll {
                delta: 25.,
                offset: 0.,
                max_offset: 200.
            }
        );
        assert_eq!(
            *release,
            VerticalScroll {
                delta: 5.,
                offset: 25.,
                max_offset: 200.
            }
        );
        assert_eq!(pointer_focus.as_deref(), Some("focus-probe"));
    }

    touch(&mut runtime, Event::PointerDown { x: 20., y: 90. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 15. });
    assert!(runtime.cancel_touch_scroll_capture().unwrap());
    render(&mut runtime);
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 30.);
    assert!(matches!(
        observed.borrow().last(),
        Some((NestedSheetEvent::Cancel, None, _))
    ));
}

#[test]
fn opt_in_overlay_passes_blank_touch_without_stealing_its_action() {
    for passthrough in [false, true] {
        let mut runtime = Runtime::new(App {
            overlay_passthrough: Some(passthrough),
            order: NestedTouchOrder::SheetFirst,
            ..App::default()
        })
        .unwrap();
        render(&mut runtime);
        touch(&mut runtime, Event::PointerDown { x: 20., y: 90. });
        touch(&mut runtime, Event::PointerMove { x: 20., y: 25. });
        render(&mut runtime);
        assert_eq!(
            runtime.scroll_metrics("scroll").unwrap().offset.1,
            if passthrough { 15. } else { 0. }
        );
        touch(&mut runtime, Event::PointerUp { x: 20., y: 25. });
        render(&mut runtime);
        let count = runtime.app().events.len();
        touch(&mut runtime, Event::PointerDown { x: 12., y: 12. });
        touch(&mut runtime, Event::PointerUp { x: 12., y: 12. });
        assert_eq!(runtime.app().events.len(), count + 1);
        assert_eq!(runtime.app().events.last(), Some(&NestedSheetEvent::Cancel));
        assert_eq!(runtime.focused(), Some("overlay-action"));
    }
}

#[test]
fn sheet_first_retires_when_declared_wheel_owner_changes() {
    let app = App {
        order: NestedTouchOrder::SheetFirst,
        ..App::default()
    };
    let custom = app.child_custom.clone();
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    render(&mut runtime);
    custom.set(true);
    runtime
        .apply(NestedSheetEvent::Preview {
            position: 50.,
            velocity_y: 0.,
        })
        .unwrap();
    assert!(!runtime.has_touch_scroll_capture());
    let count = runtime.app().events.len();
    touch(&mut runtime, Event::PointerUp { x: 20., y: 20. });
    assert_eq!(runtime.app().events.len(), count);
}

#[test]
fn sheet_first_resize_clamp_reverses_immediately_and_releases() {
    let mut runtime = Runtime::new(App {
        order: NestedTouchOrder::SheetFirst,
        expand_viewport: true,
        ..App::default()
    })
    .unwrap();
    runtime.render(100., 300., &mut Metrics).unwrap();
    touch(&mut runtime, Event::PointerDown { x: 20., y: 80. });
    touch(&mut runtime, Event::PointerMove { x: 20., y: 20. });
    runtime.render(100., 300., &mut Metrics).unwrap();
    assert_eq!(runtime.scroll_metrics("scroll").unwrap().offset.1, 0.);
    touch(&mut runtime, Event::PointerMove { x: 20., y: 30. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::Preview { position: 90., .. })
    ));
    runtime.render(100., 300., &mut Metrics).unwrap();
    touch(&mut runtime, Event::PointerUp { x: 20., y: 30. });
    assert!(matches!(
        runtime.app().events.last(),
        Some(NestedSheetEvent::End { position: 90., .. })
    ));
}

// Rebuild the route while a contact is down. A different sheet must never
// inherit the old release, even if the same session value is reused.
mod rebuild {
    use super::*;

    #[derive(Default, Clone, Copy, Debug, PartialEq)]
    enum Change {
        #[default]
        Original,
        RemoveOwner,
        UnbindOwner,
        ReplaceOwner,
        ReplaceChild,
        DisableOwner,
        DisableChild,
        RemoveClip,
        SheetFirst,
        Retarget,
        RemoveChild,
        ReparentChild,
        ReparentHit,
        ClipAncestor,
        UnclippedHook,
        ScrollChild,
        ScrollHit,
    }

    #[derive(Clone)]
    enum Message {
        Rebuild(Change),
        Sheet(NestedSheetEvent),
    }

    #[derive(Default)]
    struct Example {
        session: NestedTouchSession,
        events: Vec<NestedSheetEvent>,
        change: Change,
    }

    impl Application for Example {
        type Message = Message;

        fn update(&mut self, message: Message) {
            match message {
                Message::Rebuild(change) => self.change = change,
                Message::Sheet(event) => self.events.push(event),
            }
        }

        fn view(&self) -> View<Message> {
            use Change::*;
            let change = self.change;
            let make = |key: &str, role, height, clip, disabled| {
                let style = Style::column()
                    .width(Length::Px(100.))
                    .height(Length::Px(height))
                    .clip(clip);
                View::new(
                    Node::new(role, key)
                        .id(key)
                        .disabled(disabled)
                        .styled(style),
                )
            };
            let root = make("root", Role::Window, 100., false, false);
            if change == RemoveOwner {
                return root;
            }
            let role = |replace| {
                if change == replace {
                    Role::List
                } else {
                    Role::Group
                }
            };
            let mut owner = make(
                "sheet",
                role(ReplaceOwner),
                100.,
                false,
                change == DisableOwner,
            );
            if change != UnbindOwner {
                let key = if change == Retarget {
                    "other"
                } else {
                    "scroll"
                };
                let order = if change == SheetFirst {
                    NestedTouchOrder::SheetFirst
                } else {
                    NestedTouchOrder::ContentFirstOnReveal
                };
                owner = owner.on_nested_vertical_touch_with_order(
                    self.session.clone(),
                    key,
                    NestedSheetBounds {
                        position: 50.,
                        min: 0.,
                        max: 100.,
                    },
                    order,
                    Message::Sheet,
                );
            }
            if change == RemoveChild {
                return root.children([owner]);
            }
            let hook = |view: View<Message>, choice| {
                if change == choice {
                    view.on_vertical_scroll(|_| None)
                } else {
                    view
                }
            };
            let hit = hook(
                make("hit", Role::Group, 300., change == ScrollHit, false),
                ScrollHit,
            );
            let child = hook(
                make(
                    "scroll",
                    role(ReplaceChild),
                    100.,
                    change != RemoveClip,
                    change == DisableChild,
                ),
                ScrollChild,
            );
            if change == ReparentHit {
                return root.children([owner.children([child, hit])]);
            }
            let child = child.children([hit]);
            if change == ReparentChild {
                return root.children([owner, child]);
            }
            let wrap = hook(
                make("wrap", Role::Group, 100., change == ClipAncestor, false),
                UnclippedHook,
            );
            root.children([owner.children([wrap.children([child])])])
        }
    }

    fn draw(rt: &mut Runtime<Example>) {
        rt.render(100., 100., &mut Metrics).unwrap();
    }

    #[test]
    fn incompatible_sheet_rebuilds_retire_contact_and_cancel_only_the_original_owner() {
        use Change::*;
        for change in [
            RemoveOwner,
            UnbindOwner,
            ReplaceOwner,
            ReplaceChild,
            DisableOwner,
            DisableChild,
            RemoveClip,
            SheetFirst,
            Retarget,
            RemoveChild,
            ReparentChild,
            ReparentHit,
            ClipAncestor,
            ScrollChild,
            ScrollHit,
        ] {
            for claimed in [false, true] {
                let mut rt = Runtime::new(Example::default()).unwrap();
                draw(&mut rt);
                rt.dispatch_touch(Event::PointerDown { x: 30., y: 80. })
                    .unwrap();
                if claimed {
                    rt.dispatch_touch(Event::PointerMove { x: 30., y: 20. })
                        .unwrap();
                    draw(&mut rt);
                    assert_eq!(rt.scroll_metrics("scroll").unwrap().offset.1, 10.);
                    assert!(matches!(
                        rt.app().events.as_slice(),
                        [NestedSheetEvent::Preview { .. }]
                    ));
                }
                rt.apply(Message::Rebuild(change)).unwrap();
                draw(&mut rt);
                rt.dispatch_touch(Event::PointerUp { x: 30., y: 15. })
                    .unwrap();
                let kept_owner = !matches!(
                    change,
                    RemoveOwner | ReplaceOwner | UnbindOwner | Retarget | SheetFirst
                );
                let events = &rt.app().events;
                let expected = if !claimed {
                    0
                } else if kept_owner {
                    2
                } else {
                    1
                };
                assert_eq!(
                    events.len(),
                    expected,
                    "{change:?} claimed={claimed} {events:?}"
                );
                if claimed && kept_owner {
                    assert_eq!(events[1], NestedSheetEvent::Cancel, "{change:?}");
                }
            }
        }
    }

    #[test]
    fn a_disabled_sheet_or_an_intervening_scroll_owner_cannot_start_a_sheet_drag() {
        use Change::*;
        for change in [
            DisableOwner,
            DisableChild,
            ScrollChild,
            ClipAncestor,
            ScrollHit,
        ] {
            let mut rt = Runtime::new(Example {
                change,
                ..Default::default()
            })
            .unwrap();
            draw(&mut rt);
            for event in [
                Event::PointerDown { x: 30., y: 80. },
                Event::PointerMove { x: 30., y: 20. },
                Event::PointerUp { x: 30., y: 20. },
            ] {
                rt.dispatch_touch(event).unwrap();
                draw(&mut rt);
            }
            assert!(
                rt.app().events.is_empty(),
                "{change:?}: {:?}",
                rt.app().events
            );
        }
    }

    #[test]
    fn a_scroll_hook_on_an_unclipped_group_does_not_own_the_contact() {
        let mut rt = Runtime::new(Example::default()).unwrap();
        draw(&mut rt);
        rt.dispatch_touch(Event::PointerDown { x: 30., y: 80. })
            .unwrap();
        rt.dispatch_touch(Event::PointerMove { x: 30., y: 20. })
            .unwrap();
        rt.apply(Message::Rebuild(Change::UnclippedHook)).unwrap();
        draw(&mut rt);
        rt.dispatch_touch(Event::PointerUp { x: 30., y: 10. })
            .unwrap();
        assert!(matches!(
            rt.app().events.as_slice(),
            [
                NestedSheetEvent::Preview { .. },
                NestedSheetEvent::End { .. }
            ]
        ));
    }
}

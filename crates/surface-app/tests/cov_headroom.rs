use surface::testing::FixedMetrics;
use surface::{Direction, Length, Node, Position, Role, Style};
use surface_app::{
    AccessibilityFocusResult, AnimationFrame, AnimationUpdate, Application, Event, FrameInput,
    FramePress, HorizontalDrag, HorizontalDragSession, ImeEvent, InputAnimationUpdate, Key,
    KeyPress, KeyboardScrollSession, Modifiers, Runtime, ScrollPage, ScrollTarget, TextOptions,
    View,
};

#[derive(Clone, Debug)]
enum HrMsg {
    Noop,
    Drag(#[allow(dead_code)] HorizontalDrag),
    Text(String),
    ToggleDialog(bool),
}

struct HeadroomApp {
    dialog_open: bool,
    text: String,
    drag_session: HorizontalDragSession,
    scroll_session: KeyboardScrollSession,
    touch_cancelled_seen: bool,
    cancelled_press_seen: bool,
}

impl HeadroomApp {
    fn new() -> Self {
        Self {
            dialog_open: false,
            text: "line1\nline2\nline3\nline4\nline5\nline6\nline7\nline8".into(),
            drag_session: HorizontalDragSession::new(),
            scroll_session: KeyboardScrollSession::new(),
            touch_cancelled_seen: false,
            cancelled_press_seen: false,
        }
    }
}

impl Application for HeadroomApp {
    type Message = HrMsg;

    fn observes_frame_input(&self) -> bool {
        true
    }

    fn animation_frame_with_press_detail(
        &mut self,
        _frame: AnimationFrame<'_>,
        input: FrameInput<'_>,
        _pressed: Option<&str>,
        press: Option<FramePress<'_>>,
        _hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        if input.touch_cancelled {
            self.touch_cancelled_seen = true;
        }
        if let Some(p) = press {
            if p.phase == surface_app::FramePressPhase::Cancelled {
                self.cancelled_press_seen = true;
            }
        }
        InputAnimationUpdate {
            animation: AnimationUpdate::default(),
            suppress_touch_activation: false,
        }
    }

    fn update(&mut self, msg: HrMsg) {
        match msg {
            HrMsg::Noop => {}
            HrMsg::Drag(_) => {}
            HrMsg::Text(v) => self.text = v,
            HrMsg::ToggleDialog(v) => self.dialog_open = v,
        }
    }

    fn view(&self) -> View<HrMsg> {
        let h_scroller = View::new(
            Node::new(Role::Group, "HScroll")
                .id("hscroll")
                .styled(Style {
                    direction: Direction::Row,
                    width: Length::Px(120.),
                    height: Length::Px(50.),
                    clip: true,
                    ..Default::default()
                }),
        )
        .horizontal_touch_scroll()
        .children([View::new(
            Node::new(Role::Button, "WideBtn")
                .id("wide-btn")
                .text("Wide")
                .styled(Style {
                    width: Length::Px(320.),
                    height: Length::Px(40.),
                    ..Default::default()
                }),
        )
        .on_press(HrMsg::Noop)]);

        let v_scroller = View::new(
            Node::new(Role::Group, "VScroll")
                .id("vscroll")
                .tab_index(0)
                .styled(Style {
                    direction: Direction::Column,
                    width: Length::Px(150.),
                    height: Length::Px(60.),
                    clip: true,
                    ..Default::default()
                }),
        )
        .vertical_touch_scroll()
        .keyboard_scroll(true)
        .keyboard_scroll_session(self.scroll_session.clone())
        .children([View::new(
            Node::new(Role::Group, "TallInner")
                .id("tall-inner")
                .styled(Style {
                    width: Length::Px(140.),
                    height: Length::Px(240.),
                    ..Default::default()
                }),
        )]);

        let drag_parent = View::new(
            Node::new(Role::Group, "DragParent")
                .id("drag-parent")
                .styled(Style {
                    direction: Direction::Column,
                    width: Length::Px(150.),
                    height: Length::Px(60.),
                    ..Default::default()
                }),
        )
        .on_horizontal_drag(self.drag_session.clone(), HrMsg::Drag)
        .horizontal_drag_vertical_touch(self.drag_session.clone(), "drag-child-scroll")
        .children([View::new(
            Node::new(Role::Group, "DragChildScroll")
                .id("drag-child-scroll")
                .styled(Style {
                    direction: Direction::Column,
                    width: Length::Px(150.),
                    height: Length::Px(60.),
                    clip: true,
                    ..Default::default()
                }),
        )
        .children([View::new(
            Node::new(Role::Group, "DragTall")
                .id("drag-tall")
                .styled(Style {
                    width: Length::Px(140.),
                    height: Length::Px(240.),
                    ..Default::default()
                }),
        )])]);

        let editor = View::new(
            Node::new(Role::TextInput, "Notes")
                .id("notes")
                .text(&self.text)
                .styled(Style {
                    width: Length::Px(150.),
                    height: Length::Px(50.),
                    ..Default::default()
                }),
        )
        .text_options(TextOptions {
            multiline: true,
            ..TextOptions::default()
        })
        .on_input(HrMsg::Text);

        let btn = View::new(
            Node::new(Role::Button, "ActBtn")
                .id("act-btn")
                .text("Act")
                .styled(Style {
                    width: Length::Px(100.),
                    height: Length::Px(30.),
                    ..Default::default()
                }),
        )
        .on_press(HrMsg::Noop);

        let mut children = vec![h_scroller, v_scroller, drag_parent, editor, btn];

        if self.dialog_open {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Fallback Title")
                        .id("dlg")
                        .dialog_labelled_by_heading("dlg-heading")
                        .styled(Style {
                            position: Position::Fixed,
                            width: Length::Px(220.),
                            height: Length::Px(120.),
                            ..Default::default()
                        }),
                )
                .modal(HrMsg::ToggleDialog(false))
                .children([
                    View::new(
                        Node::new(Role::Heading, "Dialog Heading")
                            .id("dlg-heading")
                            .text("Dialog Heading")
                            .styled(Style {
                                width: Length::Px(180.),
                                height: Length::Px(24.),
                                ..Default::default()
                            }),
                    ),
                    View::new(
                        Node::new(Role::Button, "Close")
                            .id("dlg-close")
                            .text("Close")
                            .styled(Style {
                                width: Length::Px(80.),
                                height: Length::Px(28.),
                                ..Default::default()
                            }),
                    )
                    .on_press(HrMsg::ToggleDialog(false)),
                ]),
            );
        }

        View::new(Node::new(Role::Main, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(320.),
            height: Length::Px(360.),
            ..Default::default()
        }))
        .children(children)
    }
}

#[test]
fn touch_scroll_frame_input_cancellation_and_scroll_control() {
    let mut rt = Runtime::new(HeadroomApp::new()).unwrap();
    let mut fm = FixedMetrics;
    rt.set_time(0.0);
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();

    // Non-pointer touch event & move/up without contact ignored
    assert!(!rt.dispatch_touch(Event::Blur).unwrap());
    assert!(!rt
        .dispatch_touch(Event::PointerMove { x: 10., y: 10. })
        .unwrap());
    assert!(!rt
        .dispatch_touch(Event::PointerUp { x: 10., y: 10. })
        .unwrap());

    // Horizontal touch scroll: pan then cancel via cancel_touch_scroll_capture
    let hb = rt.node_geometry("hscroll").unwrap().bounds;
    let hx = hb.x + 60.;
    let hy = hb.y + 20.;
    rt.dispatch_touch(Event::PointerDown { x: hx, y: hy })
        .unwrap();
    assert!(rt.has_touch_scroll_capture());
    rt.dispatch_touch(Event::PointerMove { x: hx - 40., y: hy })
        .unwrap();
    assert!(rt.cancel_touch_scroll_capture().unwrap());
    assert!(!rt.has_touch_scroll_capture());

    // Vertical touch scroll interrupted by mouse PointerDown -> cancels touch contact
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let vb = rt.node_geometry("vscroll").unwrap().bounds;
    rt.dispatch_touch(Event::PointerDown {
        x: vb.x + 20.,
        y: vb.y + 20.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerMove {
        x: vb.x + 20.,
        y: vb.y - 20.,
    })
    .unwrap();
    // Mouse move interrupts active touch -> sets touch_cancelled
    rt.dispatch(Event::PointerMove { x: 5., y: 5. }).unwrap();
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    assert!(rt.app().touch_cancelled_seen);

    // Non-finite touch PointerUp cancels active touch cleanly
    rt.dispatch_touch(Event::PointerDown {
        x: vb.x + 20.,
        y: vb.y + 20.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerUp { x: f32::NAN, y: 0. })
        .unwrap();

    // Drag-parent with horizontal_drag_vertical_touch: vertical pan vs horizontal handoff to drag
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let db = rt.node_geometry("drag-child-scroll").unwrap().bounds;
    rt.dispatch_touch(Event::PointerDown {
        x: db.x + 40.,
        y: db.y + 30.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerMove {
        x: db.x + 40.,
        y: db.y - 20.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerUp {
        x: db.x + 40.,
        y: db.y - 20.,
    })
    .unwrap();

    // Horizontal handoff on drag_parent
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    rt.dispatch_touch(Event::PointerDown {
        x: db.x + 40.,
        y: db.y + 30.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerMove {
        x: db.x + 90.,
        y: db.y + 30.,
    })
    .unwrap();
    rt.dispatch_touch(Event::PointerUp {
        x: db.x + 90.,
        y: db.y + 30.,
    })
    .unwrap();

    // Scroll control: Queue::scroll_to + scroll_to_child_top + scroll_page + Runtime::scroll_to
    assert!(rt.scroll_metrics("vscroll").is_some());
    rt.queue().scroll_to("vscroll", ScrollTarget::Bottom);
    rt.queue().scroll_to_child_top("vscroll", "tall-inner", 0.0);
    let session = rt.app().scroll_session.clone();
    rt.queue()
        .scroll_page("vscroll", "vscroll", &session, ScrollPage::PageDown);
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let _ = rt.scroll_to("vscroll", ScrollTarget::Top);
}

#[test]
fn accessibility_dialog_heading_focus_outcomes_and_key_guards() {
    let mut rt = Runtime::new(HeadroomApp::new()).unwrap();
    let mut fm = FixedMetrics;
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();

    // Collect accessibility targets for btn and notes
    let btn_id = rt.dom().by_id("act-btn").unwrap();
    let notes_id = rt.dom().by_id("notes").unwrap();
    let (btn_target, notes_target) = {
        let frame = rt.accessibility_frame().expect("a11y frame");
        assert!(frame.accepts_focus(btn_id));
        (
            frame.focus_target(btn_id).expect("btn focus target"),
            frame.focus_target(notes_id).expect("notes focus target"),
        )
    };

    // accessibility_key while nothing focused -> false
    assert!(!rt
        .accessibility_key(
            &btn_target,
            &KeyPress::new(Key::Enter, Modifiers::default()),
            None,
        )
        .unwrap());

    // Move focus to btn -> Moved; again -> Unchanged
    assert_eq!(
        rt.accessibility_focus(&btn_target).unwrap(),
        AccessibilityFocusResult::Moved
    );
    assert_eq!(
        rt.accessibility_focus(&btn_target).unwrap(),
        AccessibilityFocusResult::Unchanged
    );

    // Queued message -> Rebuilt
    rt.queue().post(HrMsg::Noop);
    assert_eq!(
        rt.accessibility_focus(&notes_target).unwrap(),
        AccessibilityFocusResult::Rebuilt
    );

    // Re-render & focus notes, then start IME preedit -> BlockedByComposition
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let (btn_t2, notes_t2) = {
        let frame = rt.accessibility_frame().unwrap();
        (
            frame.focus_target(btn_id).unwrap(),
            frame.focus_target(notes_id).unwrap(),
        )
    };
    assert_eq!(
        rt.accessibility_focus(&notes_t2).unwrap(),
        AccessibilityFocusResult::Moved
    );
    rt.dispatch(Event::Ime(ImeEvent::Preedit {
        text: "abc".into(),
        selection: None,
    }))
    .unwrap();
    assert_eq!(
        rt.accessibility_focus(&btn_t2).unwrap(),
        AccessibilityFocusResult::BlockedByComposition
    );
    assert!(!rt
        .accessibility_key(
            &notes_t2,
            &KeyPress::new(Key::Enter, Modifiers::default()),
            None,
        )
        .unwrap());
    rt.dispatch(Event::Ime(ImeEvent::Cancel)).unwrap();

    // Pointer press -> BlockedByPointer
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let bb = rt.node_geometry("act-btn").unwrap().bounds;
    let btn_t3 = rt
        .accessibility_frame()
        .unwrap()
        .focus_target(btn_id)
        .unwrap();
    let notes_t3 = rt
        .accessibility_frame()
        .unwrap()
        .focus_target(notes_id)
        .unwrap();
    rt.dispatch(Event::PointerDown {
        x: bb.x + 10.,
        y: bb.y + 10.,
    })
    .unwrap();
    assert_eq!(
        rt.accessibility_focus(&notes_t3).unwrap(),
        AccessibilityFocusResult::BlockedByPointer
    );
    rt.dispatch(Event::PointerUp {
        x: bb.x + 10.,
        y: bb.y + 10.,
    })
    .unwrap();

    // Stale target from previous generation -> Rejected
    assert_eq!(
        rt.accessibility_focus(&btn_target).unwrap(),
        AccessibilityFocusResult::Rejected
    );
    let _ = btn_t3;

    // Dialog heading target resolution
    rt.apply(HrMsg::ToggleDialog(true)).unwrap();
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    let dlg_id = rt.dom().by_id("dlg").unwrap();
    let heading_id = rt.dom().by_id("dlg-heading").unwrap();
    let frame = rt.accessibility_frame().unwrap();
    assert_eq!(frame.dialog_heading_target(dlg_id), Some(heading_id));
}

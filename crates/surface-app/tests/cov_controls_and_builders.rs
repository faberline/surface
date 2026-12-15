use surface::testing::FixedMetrics;
use surface::{
    Cell, CellGrid, Color, Direction, FillContour, Length, Node, PaintTransform, Position,
    RangeValue, Rect, Role, Style,
};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, CloseDecision, EditKey, Event, FocusNavigation,
    FrameInput, FramePress, InputAnimationUpdate, Key, KeyPress, Modifiers, NestedSheetBounds,
    NestedSheetEvent, NestedTouchSession, Roving, Runtime, SliderInputOptions, SliderScale, View,
};

#[derive(Clone, Debug)]
enum CtrlMsg {
    DismissModal,
    CancelWithin,
    NavFocus,
    SliderLow(f64),
    SliderHigh(f64),
    Nested(#[allow(dead_code)] NestedSheetEvent),
    Press,
}

struct ControlsCovApp {
    modal_open: bool,
    cancel_hits: usize,
    nav_hits: usize,
    low: f64,
    high: f64,
    nested: NestedTouchSession,
    observe_input: bool,
    cell_fits: usize,
    transient_cancelled: bool,
    presses_seen: usize,
    bad_scale: bool,
}

impl ControlsCovApp {
    fn new() -> Self {
        Self {
            modal_open: false,
            cancel_hits: 0,
            nav_hits: 0,
            low: 50.0,
            high: 50.0,
            nested: NestedTouchSession::new(),
            observe_input: true,
            cell_fits: 0,
            transient_cancelled: false,
            presses_seen: 0,
            bad_scale: false,
        }
    }
}

impl Application for ControlsCovApp {
    type Message = CtrlMsg;

    fn text_scale(&self) -> f32 {
        if self.bad_scale {
            f32::NAN
        } else {
            1.0
        }
    }

    fn observes_frame_input(&self) -> bool {
        self.observe_input
    }

    fn animation_frame_with_press_detail(
        &mut self,
        _frame: AnimationFrame<'_>,
        _input: FrameInput<'_>,
        _pressed: Option<&str>,
        press: Option<FramePress<'_>>,
        _hovered: Option<&str>,
    ) -> InputAnimationUpdate {
        if press.is_some() {
            self.presses_seen += 1;
        }
        InputAnimationUpdate {
            animation: AnimationUpdate::default(),
            suppress_touch_activation: false,
        }
    }

    fn cell_grid_fit_changed(&mut self, _id: &str, _fit: surface::CellGridFit) -> bool {
        self.cell_fits += 1;
        false
    }

    fn cancel_transient(&mut self) -> bool {
        self.transient_cancelled = true;
        false
    }

    fn update(&mut self, msg: CtrlMsg) {
        match msg {
            CtrlMsg::DismissModal => self.modal_open = false,
            CtrlMsg::CancelWithin => self.cancel_hits += 1,
            CtrlMsg::NavFocus => self.nav_hits += 1,
            CtrlMsg::SliderLow(v) => self.low = v,
            CtrlMsg::SliderHigh(v) => self.high = v,
            CtrlMsg::Nested(_) => {}
            CtrlMsg::Press => {}
        }
    }

    fn view(&self) -> View<CtrlMsg> {
        let slider_opts = SliderInputOptions {
            scale: SliderScale::Continuous,
            reverse_horizontal: false,
        };
        let slider_pair = View::new(Node::new(Role::Group, "Pair").id("pair").styled(Style {
            width: Length::Px(200.),
            height: Length::Px(32.),
            ..Default::default()
        }))
        .with_horizontal_slider_pair("pair-rail", "pair-low", "pair-high")
        .children([
            View::new(Node::new(Role::Group, "").id("pair-rail").styled(Style {
                width: Length::Px(200.),
                height: Length::Px(8.),
                ..Default::default()
            }))
            .without_interaction(None),
            View::new(
                Node::new(Role::Slider, "Low")
                    .id("pair-low")
                    .range(RangeValue {
                        min: 0.,
                        max: 100.,
                        step: 1.,
                        value: self.low,
                    })
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(24.),
                        ..Default::default()
                    }),
            )
            .with_slider_input(slider_opts)
            .on_value(CtrlMsg::SliderLow),
            View::new(
                Node::new(Role::Slider, "High")
                    .id("pair-high")
                    .range(RangeValue {
                        min: 0.,
                        max: 100.,
                        step: 1.,
                        value: self.high,
                    })
                    .styled(Style {
                        width: Length::Px(100.),
                        height: Length::Px(24.),
                        ..Default::default()
                    }),
            )
            .with_slider_input(slider_opts)
            .on_value(CtrlMsg::SliderHigh),
        ]);

        // Roving group exercising tab_through, roving_retained_layout, with_all_roving_arrows, on_cancel_within
        let roving_group = View::new(Node::new(Role::Group, "RovLayout").id("rov-layout").styled(
            Style {
                width: Length::Px(200.),
                height: Length::Px(40.),
                ..Default::default()
            },
        ))
        .roving_retained_layout(Roving::horizontal(false))
        .tab_through_roving_members()
        .with_all_roving_arrows()
        .on_cancel_within(CtrlMsg::CancelWithin)
        .children([
            View::new(
                Node::new(Role::Button, "B1")
                    .id("b1")
                    .text("B1")
                    .styled(Style {
                        width: Length::Px(60.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            )
            .disclosure_expanded(true)
            .menu_expanded(false)
            .press_layer_while_menu_open()
            .current_page(true)
            .on_focus_navigation(|key| {
                (key == EditKey::End).then(|| FocusNavigation {
                    target: "b2".into(),
                    message: CtrlMsg::NavFocus,
                })
            })
            .on_press(CtrlMsg::Press),
            View::new(
                Node::new(Role::Button, "B2")
                    .id("b2")
                    .text("B2")
                    .styled(Style {
                        width: Length::Px(60.),
                        height: Length::Px(28.),
                        ..Default::default()
                    }),
            )
            .on_press(CtrlMsg::Press),
        ]);

        // Text input with key navigation, focused placeholder, hover with action
        let input_row = View::new(Node::new(Role::Group, "InputRow").id("input-row").styled(
            Style {
                width: Length::Px(220.),
                height: Length::Px(32.),
                ..Default::default()
            },
        ))
        .children([
            View::new(
                Node::new(Role::TextInput, "Search")
                    .id("search")
                    .text("")
                    .styled(Style {
                        width: Length::Px(150.),
                        height: Length::Px(30.),
                        ..Default::default()
                    }),
            )
            .focused_text_input_placeholder("Type here", Color::rgb(120, 120, 120))
            .text_input_hover_with_action("search-clear")
            .on_input(|_| CtrlMsg::Press)
            .on_text_input_key_navigation(|press| {
                (press.key == Key::ArrowDown || press.key == Key::Enter).then(|| FocusNavigation {
                    target: "b1".into(),
                    message: CtrlMsg::NavFocus,
                })
            }),
            View::new(
                Node::new(Role::Button, "Clear")
                    .id("search-clear")
                    .text("X")
                    .styled(Style {
                        width: Length::Px(30.),
                        height: Length::Px(30.),
                        ..Default::default()
                    }),
            )
            .on_press(CtrlMsg::Press),
        ]);

        // Nested scroller for Queue::reveal / reveal_in_all_scroll_ancestors + observe_scroll_geometry
        let outer_scroll = View::new(
            Node::new(Role::Group, "OuterScroll")
                .id("outer-scroll")
                .styled(Style {
                    direction: Direction::Column,
                    width: Length::Px(200.),
                    height: Length::Px(60.),
                    clip: true,
                    ..Default::default()
                }),
        )
        .observe_scroll_geometry()
        .scroll_reveal_bottom_inset(4.0)
        .children([
            View::new(Node::new(Role::Group, "Spacer").id("spacer").styled(Style {
                width: Length::Px(180.),
                height: Length::Px(100.),
                ..Default::default()
            })),
            View::new(
                Node::new(Role::Group, "InnerScroll")
                    .id("inner-scroll")
                    .styled(Style {
                        direction: Direction::Column,
                        width: Length::Px(180.),
                        height: Length::Px(50.),
                        clip: true,
                        ..Default::default()
                    }),
            )
            .children([
                View::new(
                    Node::new(Role::Group, "InnerSpacer")
                        .id("inner-spacer")
                        .styled(Style {
                            width: Length::Px(160.),
                            height: Length::Px(80.),
                            ..Default::default()
                        }),
                ),
                View::new(
                    Node::new(Role::Button, "DeepTarget")
                        .id("deep-target")
                        .text("Deep")
                        .styled(Style {
                            width: Length::Px(100.),
                            height: Length::Px(24.),
                            ..Default::default()
                        }),
                )
                .on_press(CtrlMsg::Press),
            ]),
        ]);

        // Subtree transform + fill contour + cell grid + nested touch builder
        let grid = CellGrid::new(4, 2, vec![Cell::EMPTY; 8]).unwrap();
        let extras = View::new(
            Node::new(Role::Group, "Extras")
                .id("extras")
                .cell_grid(grid)
                .styled(Style {
                    width: Length::Px(100.),
                    height: Length::Px(40.),
                    ..Default::default()
                }),
        )
        .paint_fill_contour(|| {
            FillContour::new(
                vec![[0., 0.], [10., 0.], [10., 10.], [0., 10.]],
                Color::rgb(200, 100, 50),
            )
            .expect("valid contour")
        })
        .paint_subtree_transform(|| {
            Some(PaintTransform {
                source: Rect::new(0., 0., 100., 40.),
                destination: Rect::new(2., 0., 100., 40.),
                clip: Rect::new(0., 0., 320., 360.),
                radius: 0.,
                opacity: 1.,
            })
        })
        .on_nested_vertical_touch(
            self.nested.clone(),
            "outer-scroll",
            NestedSheetBounds {
                min: 0.,
                max: 100.,
                position: 50.,
            },
            CtrlMsg::Nested,
        );

        let mut children = vec![slider_pair, roving_group, input_row, outer_scroll, extras];

        if self.modal_open {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Overlay")
                        .id("overlay")
                        .styled(Style {
                            position: Position::Fixed,
                            width: Length::Px(220.),
                            height: Length::Px(120.),
                            ..Default::default()
                        }),
                )
                .modal_overlay_descendants(CtrlMsg::DismissModal)
                .modal_initial_focus_in("modal-grp")
                .children([View::new(
                    Node::new(Role::Group, "ModalGroup")
                        .id("modal-grp")
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(60.),
                            ..Default::default()
                        }),
                )
                .children([View::new(
                    Node::new(Role::Button, "ModalFirst")
                        .id("modal-first")
                        .text("ModalFirst")
                        .styled(Style {
                            width: Length::Px(100.),
                            height: Length::Px(30.),
                            ..Default::default()
                        }),
                )
                .on_press(CtrlMsg::Press)])]),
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
fn controls_builders_modal_initial_focus_in_reveal_and_slider_pair() {
    let mut rt = Runtime::new(ControlsCovApp::new()).unwrap();
    let mut fm = FixedMetrics;

    let mut probe_app = ControlsCovApp::new();
    assert_eq!(probe_app.close_requested(), CloseDecision::Allow);
    assert!(!probe_app.wake_on_redraw());
    assert!(!probe_app.wake_is_urgent());
    assert!(!rt.has_touch_scroll_capture());
    assert!(!rt.cancel_touch_scroll_capture().unwrap());

    let _ = rt.render_extended(320., 360., &mut fm).unwrap();
    assert!(rt.app().cell_fits >= 1);

    // Viewport resize with observe_scroll_geometry sets follow-up frame
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();

    // Queue::reveal and reveal_in_all_scroll_ancestors
    rt.queue().reveal("deep-target");
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();
    rt.queue().reveal_in_all_scroll_ancestors("deep-target");
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();
    assert!(
        rt.node_geometry("outer-scroll").unwrap().scroll_offset.1 > 0.0,
        "reveal_in_all_scroll_ancestors must scroll outer container"
    );

    // Cancel within roving group + on_focus_navigation
    rt.queue().focus("b1");
    rt.flush().unwrap();
    rt.dispatch(Event::Cancel).unwrap();
    assert_eq!(rt.app().cancel_hits, 1);
    rt.dispatch(Event::Edit {
        key: EditKey::End,
        extend: false,
        by_word: false,
    })
    .unwrap();
    assert_eq!(rt.focused(), Some("b2"));
    assert_eq!(rt.app().nav_hits, 1);
    assert_eq!(rt.previous_focus(), Some("b1"));

    // on_text_input_key_navigation on Enter & ArrowDown
    rt.queue().focus("search");
    rt.flush().unwrap();
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();
    rt.key(&KeyPress::new(Key::ArrowDown, Modifiers::default()))
        .unwrap();
    assert_eq!(rt.focused(), Some("b1"));

    // Horizontal slider pair: press at overlapping center (x=100), small move < slop, then release,
    // and also vertical cancel & non-finite cancel.
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();
    let rail = rt.node_geometry("pair-rail").unwrap().bounds;
    let cx = rail.x + rail.width * 0.5;
    let cy = rail.y + rail.height * 0.5;
    rt.dispatch(Event::PointerDown { x: cx, y: cy }).unwrap();
    // Small move (< PAIR_SLOP) leaves pair pending
    rt.dispatch(Event::PointerMove { x: cx + 1.0, y: cy })
        .unwrap();
    // Release claims the pending pair
    rt.dispatch(Event::PointerUp { x: cx + 1.0, y: cy })
        .unwrap();
    let _ = rt.render_extended(300., 340., &mut fm).unwrap();
    assert!(rt.app().presses_seen >= 1);

    // Non-finite pointer move during pair capture cancels cleanly
    rt.dispatch(Event::PointerDown { x: cx, y: cy }).unwrap();
    rt.dispatch(Event::PointerMove { x: f32::NAN, y: cy })
        .unwrap();
    rt.dispatch(Event::PointerUp { x: cx, y: cy }).unwrap();

    // Vertical drag beyond PAIR_SLOP cancels pending pair
    rt.dispatch(Event::PointerDown { x: cx, y: cy }).unwrap();
    rt.dispatch(Event::PointerMove {
        x: cx,
        y: cy + 30.0,
    })
    .unwrap();
    rt.dispatch(Event::PointerUp {
        x: cx,
        y: cy + 30.0,
    })
    .unwrap();

    // Escape outside modal triggers cancel_transient when no cancel_within matches
    rt.dispatch(Event::Blur).unwrap();
    rt.dispatch(Event::Cancel).unwrap();
    assert!(rt.app().transient_cancelled);

    // Open modal with modal_initial_focus_in("modal-grp") -> focuses "modal-first"
    let mut modal_app = ControlsCovApp::new();
    modal_app.modal_open = true;
    modal_app.bad_scale = true; // hits non-finite text_scale fallback -> 1.0
    let mut rt2 = Runtime::new(modal_app).unwrap();
    let _ = rt2.render_extended(320., 360., &mut fm).unwrap();
    assert_eq!(rt2.focused(), Some("modal-first"));
}

#[cfg(feature = "devtools")]
#[test]
fn devtools_and_replay_additional_error_paths() {
    use serde_json::json;
    use surface_app::replay::{self, ReplayError};
    use surface_devtools_protocol::{Request, VERSION};

    let mut rt = Runtime::new(ControlsCovApp::new()).unwrap();
    let mut fm = FixedMetrics;
    let _ = rt.render_extended(320., 360., &mut fm).unwrap();

    // Action.key Enter and ArrowDown on text input with on_text_input_key_navigation
    rt.queue().focus("search");
    rt.flush().unwrap();
    let r1 = rt.execute_devtools(Request {
        v: VERSION,
        id: 1,
        method: "Action.key".into(),
        params: json!({"key": "enter"}),
    });
    assert!(r1.ok);
    assert_eq!(rt.focused(), Some("b1"));

    rt.queue().focus("search");
    rt.flush().unwrap();
    let r2 = rt.execute_devtools(Request {
        v: VERSION,
        id: 2,
        method: "Action.key".into(),
        params: json!({"key": "down"}),
    });
    assert!(r2.ok);
    assert_eq!(rt.focused(), Some("b1"));

    // Replay: valid FNV-1a hash over a bad JSON step -> ReplayError::Parse,
    // and valid hash over invalid InputEvent step -> ReplayError::InvalidStep
    let header = r#"{"schema":"surface.replay.v1","viewport":{"width":320.0,"height":360.0},"scale":1.0,"app":"x","measurer":"fixed-metrics-v1","redacted":false}"#;
    let bad_step = "{not-valid-step";
    let prefix = format!("{header}\n{bad_step}\n");
    let hash = fnv1a_64_hex(prefix.as_bytes());
    let bad_step_replay = format!(
        "{prefix}{{\"type\":\"end\",\"hash\":\"{hash}\",\"complete\":true,\"dom\":\"{{}}\"}}\n"
    );
    assert!(matches!(
        replay::run(ControlsCovApp::new(), &bad_step_replay, &mut fm),
        Err(ReplayError::Parse { line: 2, .. })
    ));

    // Invalid step event (scroll delta > max) -> ReplayError::InvalidStep
    let invalid_step = r#"{"t_ms":0.0,"step":{"type":"event","event":{"type":"scroll","x":0.0,"y":0.0,"delta_x":999999.0,"delta_y":0.0}}}"#;
    let prefix2 = format!("{header}\n{invalid_step}\n");
    let hash2 = fnv1a_64_hex(prefix2.as_bytes());
    let invalid_step_replay = format!(
        "{prefix2}{{\"type\":\"end\",\"hash\":\"{hash2}\",\"complete\":true,\"dom\":\"{{}}\"}}\n"
    );
    assert!(matches!(
        replay::run(ControlsCovApp::new(), &invalid_step_replay, &mut fm),
        Err(ReplayError::InvalidStep { step: 1, .. })
    ));

    // Diverged with non-JSON / missing key / extra key / array length mismatch in end.dom
    let prefix3 = format!("{header}\n");
    let hash3 = fnv1a_64_hex(prefix3.as_bytes());
    let bad_dom_replay = format!(
        "{prefix3}{{\"type\":\"end\",\"hash\":\"{hash3}\",\"complete\":true,\"dom\":\"not-json\"}}\n"
    );
    assert!(matches!(
        replay::run(ControlsCovApp::new(), &bad_dom_replay, &mut fm),
        Err(ReplayError::Diverged { .. })
    ));
    let extra_key_replay = format!(
        "{prefix3}{{\"type\":\"end\",\"hash\":\"{hash3}\",\"complete\":true,\"dom\":\"{{\\\"extra_only\\\":1}}\"}}\n"
    );
    assert!(matches!(
        replay::run(ControlsCovApp::new(), &extra_key_replay, &mut fm),
        Err(ReplayError::Diverged { .. })
    ));
}

#[cfg(feature = "devtools")]
fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

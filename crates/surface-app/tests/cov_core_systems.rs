use surface::testing::FixedMetrics;
#[cfg(feature = "devtools")]
use surface::{Cell, CellCursor, CellCursorShape, CellGrid, Easing, RangeValue, Transition};
use surface::{Color, Direction, Length, Node, Position, Role, Style};
use surface_app::{
    Application, Event, HorizontalDrag, Key, KeyPress, Modifiers, Runtime, ScrollbarVisibility,
    SplitPane, SplitPaneState, VerticalDrag, View, VirtualList, VirtualListEvent,
    VirtualListOptions, VirtualListState,
};
#[cfg(feature = "devtools")]
use surface_app::{Roving, TextOptions};

#[derive(Clone, Debug)]
enum SplitMsg {
    Horiz(HorizontalDrag),
    Vert(VerticalDrag),
}

struct SplitApp {
    horiz: SplitPaneState,
    vert: SplitPaneState,
}

impl Application for SplitApp {
    type Message = SplitMsg;

    fn update(&mut self, msg: SplitMsg) {
        match msg {
            SplitMsg::Horiz(d) => {
                self.horiz.apply_horizontal(d);
            }
            SplitMsg::Vert(d) => {
                self.vert.apply_vertical(d);
            }
        }
    }

    fn view(&self) -> View<SplitMsg> {
        let top = SplitPane::horizontal(
            "hsplit",
            &self.horiz,
            View::new(Node::new(Role::Label, "Left").id("left").text("Left")),
            View::new(Node::new(Role::Label, "Right").id("right").text("Right")),
            SplitMsg::Horiz,
        )
        .divider_thickness(0.25) // clamped to 1.0
        .divider_color(Color::rgb(100, 100, 100))
        .divider_label("Resize columns")
        .style(Style {
            width: Length::Px(300.),
            height: Length::Px(120.),
            ..Default::default()
        })
        .build();

        let bottom = SplitPane::vertical(
            "vsplit",
            &self.vert,
            View::new(Node::new(Role::Label, "Top").id("top").text("Top")),
            View::new(Node::new(Role::Label, "Bottom").id("bottom").text("Bottom")),
            SplitMsg::Vert,
        )
        .divider_thickness(8.0)
        .divider_color(Color::rgb(80, 80, 80))
        .divider_label("Resize rows")
        .style(Style {
            width: Length::Px(300.),
            height: Length::Px(160.),
            ..Default::default()
        })
        .build();

        View::new(Node::new(Role::Group, "Root").id("root").styled(Style {
            direction: Direction::Column,
            width: Length::Px(300.),
            height: Length::Px(300.),
            ..Default::default()
        }))
        .children([top, bottom])
    }
}

#[test]
fn split_pane_state_and_runtime_horizontal_vertical_drag_and_cancel() {
    let mut state = SplitPaneState::new(10.0, -5.0, 200.0);
    assert_eq!(state.min_size(), 0.0);
    assert_eq!(state.max_size(), 200.0);
    assert_eq!(state.size(), 10.0);
    assert!(!state.is_dragging());
    assert_eq!(state.set_size(500.0), 200.0);
    state.set_limits(40.0, 100.0);
    assert_eq!(state.size(), 100.0);
    // Cancel when not dragging is a safe no-op
    assert_eq!(state.apply_horizontal(HorizontalDrag::Cancel), 100.0);
    assert_eq!(state.apply_vertical(VerticalDrag::Cancel), 100.0);

    // Move then cancel restores start
    assert_eq!(
        state.apply_horizontal(HorizontalDrag::Move { delta_x: -30.0 }),
        70.0
    );
    assert!(state.is_dragging());
    assert_eq!(state.apply_horizontal(HorizontalDrag::Cancel), 100.0);
    assert!(!state.is_dragging());

    // Vertical move + end
    assert_eq!(
        state.apply_vertical(VerticalDrag::Move { delta_y: -25.0 }),
        75.0
    );
    assert_eq!(
        state.apply_vertical(VerticalDrag::End {
            delta_y: -40.0,
            velocity_y: 0.0,
        }),
        60.0
    );
    assert!(!state.is_dragging());

    // Runtime horizontal & vertical split pane drag
    let app = SplitApp {
        horiz: SplitPaneState::new(100.0, 40.0, 240.0),
        vert: SplitPaneState::new(60.0, 20.0, 120.0),
    };
    let mut rt = Runtime::new(app).expect("runtime");
    let mut fm = FixedMetrics;
    let _ = rt.render_extended(300., 300., &mut fm).unwrap();

    // Drag vertical divider
    let div_bounds = rt
        .node_geometry("vsplit-divider")
        .expect("vsplit divider")
        .bounds;
    let cx = div_bounds.x + div_bounds.width * 0.5;
    let cy = div_bounds.y + div_bounds.height * 0.5;
    rt.dispatch(Event::PointerDown { x: cx, y: cy }).unwrap();
    rt.dispatch(Event::PointerMove {
        x: cx,
        y: cy + 20.0,
    })
    .unwrap();
    rt.dispatch(Event::PointerUp {
        x: cx,
        y: cy + 20.0,
    })
    .unwrap();
    assert!(rt.app().vert.size() > 60.0);
}

#[derive(Clone, Debug)]
enum VListMsg {
    List(VirtualListEvent),
}

struct VListApp {
    state: VirtualListState,
    options: VirtualListOptions,
}

impl Application for VListApp {
    type Message = VListMsg;

    fn update(&mut self, msg: VListMsg) {
        let VListMsg::List(ev) = msg;
        self.state.apply(ev, self.options);
    }

    fn view(&self) -> View<VListMsg> {
        let list = VirtualList::new("vlist", &self.state, self.options, VListMsg::List)
            .label("Items")
            .render(|index, focused| {
                View::new(
                    Node::new(Role::ListItem, format!("Item {index}"))
                        .id(format!("item-{index}"))
                        .selected(focused)
                        .text(format!("Item {index}"))
                        .styled(Style {
                            width: Length::Px(200.),
                            height: Length::Px(self.options.row_height),
                            ..Default::default()
                        }),
                )
            });

        View::new(Node::new(Role::Group, "Root").id("root").styled(Style {
            width: Length::Px(240.),
            height: Length::Px(200.),
            ..Default::default()
        }))
        .children([list])
    }
}

#[test]
fn virtual_list_options_state_keyboard_and_scroll_edge_cases() {
    // Non-finite / non-positive geometry falls back safely
    let bad = VirtualListOptions::new(10, -5.0, f32::NAN).with_overscan(1);
    assert_eq!(bad.total_height(), 10.0);
    assert_eq!(bad.max_scroll(), 10.0);
    assert_eq!(bad.page_rows(), 1);

    // Empty collection
    let empty_opts = VirtualListOptions::new(0, 20.0, 100.0);
    let mut state = VirtualListState::new();
    state.set_focused(Some(3), empty_opts);
    assert_eq!(state.focused(), None);
    let win = state.window(empty_opts);
    assert_eq!(win.range, 0..0);
    assert_eq!(win.total_height, 0.0);
    state.scroll_to(5, empty_opts);
    assert_eq!(state.scroll_offset(), 0.0);
    assert_eq!(
        state.handle_key(
            &KeyPress::new(Key::ArrowDown, Modifiers::default()),
            empty_opts
        ),
        None
    );

    // Non-empty collection keyboard navigation and scroll_by/scroll_to
    let opts = VirtualListOptions::new(50, 20.0, 100.0).with_overscan(2);
    state.scroll_by(f32::NAN, opts);
    assert_eq!(state.scroll_offset(), 0.0);
    state.scroll_by(60.0, opts);
    assert_eq!(state.scroll_offset(), 60.0);
    state.clamp(opts);

    // Control modifier ignored
    let ctrl = Modifiers {
        control: true,
        ..Default::default()
    };
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::ArrowDown, ctrl), opts),
        None
    );
    // Unhandled key ignored
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::Tab, Modifiers::default()), opts),
        None
    );

    // ArrowUp from None -> last item
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::ArrowUp, Modifiers::default()), opts),
        Some(49)
    );
    assert!(state.scroll_offset() > 0.0);
    // PageUp from Some
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::PageUp, Modifiers::default()), opts),
        Some(44)
    );
    // Home -> 0 (scrolls back up when row_top < current)
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::Home, Modifiers::default()), opts),
        Some(0)
    );
    assert_eq!(state.scroll_offset(), 0.0);
    // End -> 49
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::End, Modifiers::default()), opts),
        Some(49)
    );
    // PageDown from None
    state.set_focused(None, opts);
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::PageDown, Modifiers::default()), opts),
        Some(5)
    );
    // PageUp from None
    state.set_focused(None, opts);
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::PageUp, Modifiers::default()), opts),
        Some(0)
    );
    // ArrowDown from None
    state.set_focused(None, opts);
    assert_eq!(
        state.handle_key(&KeyPress::new(Key::ArrowDown, Modifiers::default()), opts),
        Some(0)
    );
    // scroll_to already visible row leaves offset unchanged
    let before = state.scroll_offset();
    state.scroll_to(1, opts);
    assert_eq!(state.scroll_offset(), before);

    // Runtime scroll + boundary no-op + key navigation
    let mut rt = Runtime::new(VListApp {
        state: VirtualListState::new(),
        options: opts,
    })
    .unwrap();
    let mut fm = FixedMetrics;
    let _ = rt.render_extended(240., 200., &mut fm).unwrap();
    // Scroll up at 0 -> consumed == 0 -> returns None
    rt.dispatch(Event::Scroll {
        x: 50.,
        y: 50.,
        delta_x: 0.,
        delta_y: -40.,
    })
    .unwrap();
    assert_eq!(rt.app().state.scroll_offset(), 0.0);
    // Scroll down -> updates state
    let _ = rt.render_extended(240., 200., &mut fm).unwrap();
    rt.dispatch(Event::Scroll {
        x: 50.,
        y: 50.,
        delta_x: 0.,
        delta_y: 80.,
    })
    .unwrap();
    assert_eq!(rt.app().state.scroll_offset(), 80.0);
    // Focus list & press End
    rt.queue().focus("vlist");
    rt.flush().unwrap();
    rt.key(&KeyPress::new(Key::End, Modifiers::default()))
        .unwrap();
    assert_eq!(rt.app().state.focused(), Some(49));
}

#[derive(Clone, Debug)]
enum ScrollMsg {
    ToggleScroller(bool),
    ToggleOverlay(bool),
}

struct ScrollbarApp {
    show_scroller: bool,
    show_overlay: bool,
}

impl Application for ScrollbarApp {
    type Message = ScrollMsg;

    fn update(&mut self, msg: ScrollMsg) {
        match msg {
            ScrollMsg::ToggleScroller(v) => self.show_scroller = v,
            ScrollMsg::ToggleOverlay(v) => self.show_overlay = v,
        }
    }

    fn view(&self) -> View<ScrollMsg> {
        let mut children = Vec::new();
        if self.show_scroller {
            children.push(
                View::new(
                    Node::new(Role::Group, "Both Axes")
                        .id("scroller")
                        .styled(Style {
                            width: Length::Px(120.),
                            height: Length::Px(100.),
                            clip: true,
                            ..Default::default()
                        }),
                )
                .children([View::new(
                    Node::new(Role::Group, "Big").id("big").styled(Style {
                        width: Length::Px(400.),
                        height: Length::Px(500.),
                        ..Default::default()
                    }),
                )]),
            );
        }
        if self.show_overlay {
            children.push(View::new(
                Node::new(Role::Dialog, "Overlay")
                    .id("overlay")
                    .styled(Style {
                        position: Position::Fixed,
                        width: Length::Px(200.),
                        height: Length::Px(200.),
                        ..Default::default()
                    }),
            ));
        }
        View::new(Node::new(Role::Main, "Root").id("root").styled(Style {
            width: Length::Px(200.),
            height: Length::Px(200.),
            ..Default::default()
        }))
        .children(children)
    }
}

#[test]
fn scrollbar_visibility_modes_horizontal_drag_paging_fade_and_reconcile() {
    let mut rt = Runtime::new(ScrollbarApp {
        show_scroller: true,
        show_overlay: false,
    })
    .unwrap();
    let mut fm = FixedMetrics;

    assert_eq!(rt.scrollbar_visibility(), ScrollbarVisibility::Auto);
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    assert_eq!(rt.scrollbar_visibility(), ScrollbarVisibility::Always);

    rt.set_time(0.0);
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();

    // Horizontal scrollbar track click (near bottom of 120x100 scroller, right of thumb)
    let _ = rt.dispatch(Event::PointerMove { x: 80., y: 96. }).unwrap();
    let _ = rt.dispatch(Event::PointerDown { x: 80., y: 96. }).unwrap();
    let _ = rt.dispatch(Event::PointerUp { x: 80., y: 96. }).unwrap();
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    let geom = rt.node_geometry("scroller").unwrap();
    assert!(
        geom.scroll_offset.0 > 0.0,
        "horizontal track click must page right"
    );

    // Hover horizontal thumb (now moved right), drag it back left, and test PointerLeave during drag
    let _ = rt.dispatch(Event::PointerMove { x: 5., y: 96. }).unwrap();
    let _ = rt.dispatch(Event::PointerDown { x: 5., y: 96. }).unwrap();
    let _ = rt.dispatch(Event::PointerUp { x: 5., y: 96. }).unwrap();
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();

    // Drag vertical thumb at top-right (x=116, y=10)
    let _ = rt.dispatch(Event::PointerMove { x: 116., y: 10. }).unwrap();
    let _ = rt.dispatch(Event::PointerDown { x: 116., y: 10. }).unwrap();
    let _ = rt.dispatch(Event::PointerMove { x: 116., y: 50. }).unwrap();
    let _ = rt.dispatch(Event::PointerLeave).unwrap();
    // Remove scroller while drag is active -> reconcile_scrollbars clears drag cleanly
    rt.apply(ScrollMsg::ToggleScroller(false)).unwrap();
    let _ = rt.dispatch(Event::PointerMove { x: 116., y: 60. }).unwrap();
    let _ = rt.dispatch(Event::PointerUp { x: 116., y: 60. }).unwrap();

    // Restore scroller and test Auto fade + reduced motion + Never + Fixed overlay
    rt.apply(ScrollMsg::ToggleScroller(true)).unwrap();
    rt.set_scrollbar_visibility(ScrollbarVisibility::Auto);
    rt.set_time(100.0);
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    rt.dispatch(Event::Scroll {
        x: 40.,
        y: 40.,
        delta_x: 0.,
        delta_y: 30.,
    })
    .unwrap();
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    assert!(rt.needs_frame());
    // Mid-fade (100 + 1100 = 1200ms)
    rt.set_time(1200.0);
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    assert!(rt.needs_frame());
    // Reduced motion hides immediately after hold (monotonic clock)
    rt.set_reduced_motion(true);
    rt.set_time(1500.0);
    rt.dispatch(Event::Scroll {
        x: 40.,
        y: 40.,
        delta_x: 0.,
        delta_y: -10.,
    })
    .unwrap();
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    rt.set_time(3000.0);
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    assert!(!rt.needs_frame());

    // Fixed overlay blocks scrollbar hit
    rt.set_scrollbar_visibility(ScrollbarVisibility::Always);
    rt.apply(ScrollMsg::ToggleOverlay(true)).unwrap();
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    let _ = rt.dispatch(Event::PointerDown { x: 116., y: 10. }).unwrap();
    let _ = rt.dispatch(Event::PointerUp { x: 116., y: 10. }).unwrap();

    // Never disables scrollbars completely
    rt.set_scrollbar_visibility(ScrollbarVisibility::Never);
    let _ = rt.render_extended(200., 200., &mut fm).unwrap();
    let _ = rt.dispatch(Event::PointerDown { x: 116., y: 10. }).unwrap();
}

#[cfg(feature = "devtools")]
mod devtools_suite {
    use super::*;
    use serde_json::json;
    use surface_app::devtools_input::{from_app_event, validate_and_convert};
    use surface_app::devtools_wait::{
        parse_wait_request, NodeWaitState, WaitCondition, WaitReason,
    };
    use surface_app::replay::{self, ReplayError, ReplayOptions, ReplayRecorder};
    use surface_app::trace::{Handler, LogSink, RecordKind, Recorder};

    static LOG_SINK_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    use surface_app::{EditKey, ImeEvent};
    use surface_devtools_protocol::{
        ErrorCode, ImeEvent as ProtoImeEvent, InputEvent, Request, INPUT_MAX_SCROLL_DELTA,
        INPUT_MAX_TEXT_BYTES, VERSION,
    };

    #[derive(Clone, Debug)]
    enum DevMsg {
        Press,
        Text(String),
        Slider(f64),
        Modal(bool),
        KeyHit,
        Context,
        Bg,
        CursorShape(CellCursorShape),
    }

    struct DevApp {
        clicks: usize,
        text: String,
        multiline: String,
        slider: f64,
        modal_open: bool,
        anim_on: bool,
        bg_count: usize,
        cursor_shape: CellCursorShape,
    }

    impl DevApp {
        fn new() -> Self {
            Self {
                clicks: 0,
                text: "hello".to_owned(),
                multiline: "line1\nline2".to_owned(),
                slider: 25.0,
                modal_open: false,
                anim_on: false,
                bg_count: 0,
                cursor_shape: CellCursorShape::Block,
            }
        }
    }

    impl Application for DevApp {
        type Message = DevMsg;

        fn title(&self) -> &str {
            "DevTestApp"
        }

        fn describe(&self, msg: &DevMsg) -> Option<String> {
            Some(format!("{msg:?}"))
        }

        fn update(&mut self, msg: DevMsg) {
            match msg {
                DevMsg::Press => {
                    self.clicks += 1;
                    self.anim_on = !self.anim_on;
                }
                DevMsg::Text(v) => self.text = v,
                DevMsg::Slider(v) => self.slider = v,
                DevMsg::Modal(v) => self.modal_open = v,
                DevMsg::KeyHit => self.clicks += 10,
                DevMsg::Context => self.clicks += 100,
                DevMsg::Bg => self.bg_count += 1,
                DevMsg::CursorShape(shape) => self.cursor_shape = shape,
            }
        }

        fn view(&self) -> View<DevMsg> {
            let grid = CellGrid::new(4, 2, vec![Cell::EMPTY; 8])
                .expect("valid grid")
                .cursor(Some(CellCursor {
                    column: 1,
                    row: 0,
                    shape: self.cursor_shape,
                    color: Color::rgb(255, 255, 255),
                    text_color: Color::rgb(0, 0, 0),
                }));

            let mut children = vec![
                View::new(
                    Node::new(Role::Button, "Act")
                        .id("btn")
                        .text("Act")
                        .styled(Style {
                            width: Length::Px(100.),
                            height: Length::Px(30.),
                            background: if self.anim_on {
                                Color::rgb(200, 10, 10)
                            } else {
                                Color::rgb(10, 10, 200)
                            },
                            transition: Some(Transition {
                                duration_ms: 200.0,
                                easing: Easing::Linear,
                            }),
                            ..Default::default()
                        }),
                )
                .on_press(DevMsg::Press)
                .on_context_menu(|_| DevMsg::Context)
                .on_key(|_| Some(DevMsg::KeyHit)),
                View::new(
                    Node::new(Role::Button, "Disabled")
                        .id("dis")
                        .disabled(true)
                        .styled(Style {
                            width: Length::Px(100.),
                            height: Length::Px(30.),
                            ..Default::default()
                        }),
                ),
                View::new(
                    Node::new(Role::TextInput, "Field")
                        .id("field")
                        .text(&self.text)
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(30.),
                            ..Default::default()
                        }),
                )
                .on_input(DevMsg::Text),
                View::new(
                    Node::new(Role::TextInput, "ReadOnly")
                        .id("ro")
                        .text("locked")
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(30.),
                            ..Default::default()
                        }),
                )
                .text_options(TextOptions {
                    read_only: true,
                    ..TextOptions::default()
                }),
                View::new(
                    Node::new(Role::TextInput, "Multi")
                        .id("multi")
                        .text(&self.multiline)
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(60.),
                            ..Default::default()
                        }),
                )
                .text_options(TextOptions {
                    multiline: true,
                    ..TextOptions::default()
                })
                .on_input(DevMsg::Text),
                View::new(
                    Node::new(Role::Slider, "Vol")
                        .id("slider")
                        .range(RangeValue {
                            min: 0.,
                            max: 100.,
                            step: 1.,
                            value: self.slider,
                        })
                        .styled(Style {
                            width: Length::Px(180.),
                            height: Length::Px(24.),
                            ..Default::default()
                        }),
                )
                .on_value(DevMsg::Slider),
                View::new(Node::new(Role::Group, "Roving").id("rov").styled(Style {
                    width: Length::Px(180.),
                    height: Length::Px(30.),
                    ..Default::default()
                }))
                .roving(Roving::horizontal(false))
                .children([View::new(Node::new(Role::Button, "R1").id("r1").text("R1"))]),
                View::new(
                    Node::new(Role::Group, "Term")
                        .id("term")
                        .cell_grid(grid)
                        .styled(Style {
                            width: Length::Px(120.),
                            height: Length::Px(40.),
                            ..Default::default()
                        }),
                ),
            ];

            if self.modal_open {
                children.push(
                    View::new(Node::new(Role::Dialog, "Modal").id("modal").styled(Style {
                        position: Position::Fixed,
                        width: Length::Px(200.),
                        height: Length::Px(120.),
                        ..Default::default()
                    }))
                    .modal(DevMsg::Modal(false))
                    .children([View::new(
                        Node::new(Role::Button, "Inside")
                            .id("inside")
                            .text("Inside"),
                    )
                    .on_press(DevMsg::Press)]),
                );
            }

            View::new(Node::new(Role::Main, "Root").id("root").styled(Style {
                direction: Direction::Column,
                width: Length::Px(400.),
                height: Length::Px(400.),
                ..Default::default()
            }))
            .children(children)
        }
    }

    fn req(id: u64, method: &str, params: serde_json::Value) -> Request {
        Request {
            v: VERSION,
            id,
            method: method.to_owned(),
            params,
        }
    }

    #[test]
    fn devtools_input_roundtrips_all_events_and_rejects_invalid_inputs() {
        let all_edit_keys = [
            EditKey::Left,
            EditKey::Right,
            EditKey::Home,
            EditKey::End,
            EditKey::PageUp,
            EditKey::PageDown,
            EditKey::Up,
            EditKey::Down,
            EditKey::Backspace,
            EditKey::Delete,
            EditKey::SelectAll,
            EditKey::Undo,
            EditKey::Redo,
        ];
        for key in all_edit_keys {
            let ev = Event::Edit {
                key,
                extend: true,
                by_word: false,
            };
            let proto = from_app_event(&ev);
            let back = validate_and_convert(&proto).expect("edit key roundtrip");
            assert!(matches!(back, Event::Edit { .. }));
        }

        let events = vec![
            Event::PointerDown { x: 1., y: 2. },
            Event::SecondaryDown { x: 3., y: 4. },
            Event::PointerUp { x: 5., y: 6. },
            Event::PointerMove { x: 7., y: 8. },
            Event::PointerLeave,
            Event::FocusNext { reverse: true },
            Event::Activate,
            Event::Text("hi".into()),
            Event::Backspace,
            Event::Ime(ImeEvent::Begin),
            Event::Ime(ImeEvent::Preedit {
                text: "ab".into(),
                selection: Some((0, 1)),
            }),
            Event::Ime(ImeEvent::Commit("ok".into())),
            Event::Ime(ImeEvent::Cancel),
            Event::ImeFor {
                id: "field".into(),
                event: ImeEvent::Preedit {
                    text: "xy".into(),
                    selection: Some((0, 2)),
                },
            },
            Event::InputValue {
                value: "abc".into(),
                anchor: 0,
                cursor: 3,
            },
            Event::Select {
                anchor: 1,
                cursor: 2,
            },
            Event::Blur,
            Event::Cancel,
            Event::Scroll {
                x: 1.,
                y: 2.,
                delta_x: 3.,
                delta_y: -4.,
            },
            Event::SetValue {
                id: "slider".into(),
                value: 42.0,
            },
        ];
        for ev in events {
            let proto = from_app_event(&ev);
            validate_and_convert(&proto).expect("event roundtrip");
        }

        // Validation errors
        assert!(validate_and_convert(&InputEvent::PointerDown { x: f32::NAN, y: 0. }).is_err());
        assert!(validate_and_convert(&InputEvent::SecondaryDown {
            x: 0.,
            y: f32::INFINITY
        })
        .is_err());
        assert!(validate_and_convert(&InputEvent::PointerUp { x: f32::NAN, y: 0. }).is_err());
        assert!(validate_and_convert(&InputEvent::PointerMove { x: 0., y: f32::NAN }).is_err());
        let big = "a".repeat(INPUT_MAX_TEXT_BYTES + 1);
        assert!(validate_and_convert(&InputEvent::Text { text: big.clone() }).is_err());
        assert!(validate_and_convert(&InputEvent::Ime {
            event: ProtoImeEvent::Preedit {
                text: "é".into(),
                selection: Some((1, 2)), // mid-UTF8 byte
            },
        })
        .is_err());
        assert!(validate_and_convert(&InputEvent::Ime {
            event: ProtoImeEvent::Commit { text: big.clone() },
        })
        .is_err());
        assert!(validate_and_convert(&InputEvent::InputValue {
            value: "e\u{0301}".into(), // combining grapheme cluster
            anchor: 1,
            cursor: 1,
        })
        .is_err());
        assert!(validate_and_convert(&InputEvent::Scroll {
            x: 0.,
            y: 0.,
            delta_x: INPUT_MAX_SCROLL_DELTA + 1.0,
            delta_y: 0.,
        })
        .is_err());
        assert!(validate_and_convert(&InputEvent::SetValue {
            id: "s".into(),
            value: f64::NAN,
        })
        .is_err());
    }

    #[test]
    fn devtools_wait_parses_all_variants_and_evaluates_all_conditions() {
        // parse_wait_request happy + error paths
        assert!(parse_wait_request("Wait.idle", &json!({})).is_ok());
        assert_eq!(
            parse_wait_request("Wait.idle", &json!({"timeout_ms": 0}))
                .unwrap_err()
                .0,
            ErrorCode::InvalidParams
        );
        assert_eq!(
            parse_wait_request("Wait.idle", &json!("bad"))
                .unwrap_err()
                .0,
            ErrorCode::InvalidParams
        );
        assert!(parse_wait_request(
            "Wait.node",
            &json!({"id": "btn", "state": "in_scope", "timeout_ms": 100})
        )
        .is_ok());
        assert_eq!(
            parse_wait_request("Wait.node", &json!({})).unwrap_err().0,
            ErrorCode::InvalidParams
        );
        assert!(parse_wait_request(
            "Wait.text",
            &json!({"id": "btn", "equals": "Act", "contains": "Ac"})
        )
        .is_ok());
        assert_eq!(
            parse_wait_request("Wait.text", &json!({})).unwrap_err().0,
            ErrorCode::InvalidParams
        );
        assert_eq!(
            parse_wait_request("Wait.unknown", &json!({}))
                .unwrap_err()
                .0,
            ErrorCode::UnknownMethod
        );

        let reason = WaitReason("test reason".into());
        assert_eq!(reason.as_str(), "test reason");
        assert_eq!(format!("{reason}"), "test reason");

        // Runtime::is_idle & wait_status
        let mut rt = Runtime::new(DevApp::new()).unwrap();
        // Before layout -> no layout
        assert!(rt.is_idle().unwrap_err().as_str().contains("no layout"));
        // Queued message -> queue has messages
        rt.queue().post(DevMsg::Bg);
        assert!(rt.is_idle().unwrap_err().as_str().contains("queue"));
        rt.wake().unwrap();

        let mut fm = FixedMetrics;
        let _ = rt.render_extended(400., 400., &mut fm).unwrap();
        assert!(rt.is_idle().is_ok());
        assert!(rt
            .wait_status(&WaitCondition::Idle, true)
            .unwrap_err()
            .as_str()
            .contains("redraw"));

        // Node states
        for (id, state, ok) in [
            ("btn", NodeWaitState::Present, true),
            ("missing", NodeWaitState::Present, false),
            ("missing", NodeWaitState::Absent, true),
            ("btn", NodeWaitState::Absent, false),
            ("btn", NodeWaitState::Enabled, true),
            ("dis", NodeWaitState::Enabled, false),
            ("missing", NodeWaitState::Enabled, false),
            ("dis", NodeWaitState::Disabled, true),
            ("btn", NodeWaitState::Disabled, false),
            ("missing", NodeWaitState::Disabled, false),
            ("btn", NodeWaitState::Focused, false),
            ("missing", NodeWaitState::Focused, false),
            ("btn", NodeWaitState::InScope, true),
            ("missing", NodeWaitState::InScope, false),
        ] {
            let res = rt.wait_status(
                &WaitCondition::Node {
                    id: id.into(),
                    state,
                },
                false,
            );
            assert_eq!(res.is_ok(), ok, "id={id} state={state:?}");
        }

        // Focused & outside-modal InScope
        rt.queue().focus("field");
        rt.flush().unwrap();
        assert!(rt
            .wait_status(
                &WaitCondition::Node {
                    id: "field".into(),
                    state: NodeWaitState::Focused,
                },
                false,
            )
            .is_ok());

        // Text conditions (by id: name, editor value, text value, mismatch, missing; and untargeted)
        assert!(rt
            .wait_status(
                &WaitCondition::Text {
                    id: Some("field".into()),
                    equals: Some("hello".into()),
                    contains: None,
                },
                false,
            )
            .is_ok());
        assert!(rt
            .wait_status(
                &WaitCondition::Text {
                    id: Some("field".into()),
                    equals: Some("nope".into()),
                    contains: None,
                },
                false,
            )
            .is_err());
        assert!(rt
            .wait_status(
                &WaitCondition::Text {
                    id: Some("missing".into()),
                    equals: Some("x".into()),
                    contains: None,
                },
                false,
            )
            .is_err());
        assert!(rt
            .wait_status(
                &WaitCondition::Text {
                    id: None,
                    equals: None,
                    contains: Some("line2".into()),
                },
                false,
            )
            .is_ok());
        assert!(rt
            .wait_status(
                &WaitCondition::Text {
                    id: None,
                    equals: Some("definitely-absent".into()),
                    contains: None,
                },
                false,
            )
            .is_err());

        // Modal open puts btn outside scope
        rt.apply(DevMsg::Modal(true)).unwrap();
        assert!(rt
            .wait_status(
                &WaitCondition::Node {
                    id: "btn".into(),
                    state: NodeWaitState::InScope,
                },
                false,
            )
            .is_err());
    }

    #[test]
    fn replay_records_all_keys_redacts_saves_and_detects_all_errors() {
        let mut rt = Runtime::new(DevApp::new()).unwrap();
        let mut fm = FixedMetrics;
        rt.attach_replay(ReplayRecorder::new("dev-app", (400., 400.), 1.0));
        assert!(rt.replay().unwrap().is_complete());
        assert_eq!(rt.replay_mut().unwrap().step_count(), 0);

        rt.set_time(10.0);
        let _ = rt.render_extended(400., 400., &mut fm).unwrap();
        let _ = rt.render_extended(320., 240., &mut fm).unwrap(); // resized frame
        rt.set_reduced_motion(true);
        rt.activate("btn").unwrap();
        let all_keys = [
            Key::Enter,
            Key::Escape,
            Key::Tab,
            Key::Backspace,
            Key::Delete,
            Key::ArrowUp,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowRight,
            Key::Home,
            Key::End,
            Key::PageUp,
            Key::PageDown,
            Key::Space,
            Key::Insert,
            Key::F1,
            Key::F2,
            Key::F3,
            Key::F4,
            Key::F5,
            Key::F6,
            Key::F7,
            Key::F8,
            Key::F9,
            Key::F10,
            Key::F11,
            Key::F12,
            Key::Character("z".into()),
        ];
        for key in all_keys {
            let _ = rt.key(&KeyPress::new(key, Modifiers::default())).unwrap();
        }
        let rec = rt.detach_replay().unwrap();
        assert!(rec.step_count() > 25);
        let jsonl = rec.finish(&rt).unwrap();

        // Successful replay
        let mut fm2 = FixedMetrics;
        let dom = replay::run(DevApp::new(), &jsonl, &mut fm2).expect("replay matches");
        assert!(!dom.dom.nodes.is_empty());

        // Save to file & refuse overwrite
        let path =
            std::env::temp_dir().join(format!("surface-replay-cov-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        rec.save_to_file(&rt, &path).expect("save replay");
        assert!(matches!(
            rec.save_to_file(&rt, &path),
            Err(ReplayError::Io(_))
        ));
        let _ = std::fs::remove_file(&path);

        // Redacted recording rejects replay
        let mut rt_red = Runtime::new(DevApp::new()).unwrap();
        rt_red.attach_replay(ReplayRecorder::new("dev-app", (400., 400.), 1.0).with_redact(true));
        rt_red.queue().focus("field");
        rt_red.flush().unwrap();
        rt_red.dispatch(Event::Text("secret".into())).unwrap();
        rt_red
            .dispatch(Event::InputValue {
                value: "secret2".into(),
                anchor: 7,
                cursor: 7,
            })
            .unwrap();
        let _ = rt_red
            .key(&KeyPress::new(
                Key::Character("s".into()),
                Modifiers::default(),
            ))
            .unwrap();
        let red_rec = rt_red.detach_replay().unwrap();
        let red_jsonl = red_rec.finish(&rt_red).unwrap();
        assert!(!red_jsonl.contains("secret"));
        assert!(matches!(
            replay::run(DevApp::new(), &red_jsonl, &mut fm2),
            Err(ReplayError::Redacted)
        ));

        // Incomplete recording rejected by default, allowed with allow_incomplete
        let mut rt_inc = Runtime::new(DevApp::new()).unwrap();
        rt_inc.attach_replay(ReplayRecorder::new("dev-app", (400., 400.), 1.0));
        rt_inc.queue().post(DevMsg::Bg);
        rt_inc.wake().unwrap();
        let inc_rec = rt_inc.detach_replay().unwrap();
        assert!(!inc_rec.is_complete());
        let inc_jsonl = inc_rec.finish(&rt_inc).unwrap();
        assert!(matches!(
            replay::run(DevApp::new(), &inc_jsonl, &mut fm2),
            Err(ReplayError::Incomplete)
        ));
        let _ = replay::run_with_options(
            DevApp::new(),
            &inc_jsonl,
            &mut fm2,
            ReplayOptions {
                allow_incomplete: true,
            },
        );

        // Diverged replay (different initial state, still valid for all steps)
        let mut diff_app = DevApp::new();
        diff_app.text = "different".into();
        assert!(matches!(
            replay::run(diff_app, &jsonl, &mut fm2),
            Err(ReplayError::Diverged { .. })
        ));

        // Parse / schema / edited / bad-end errors
        assert!(matches!(
            replay::run(DevApp::new(), "only-one-line\n", &mut fm2),
            Err(ReplayError::Parse { .. })
        ));
        assert!(matches!(
            replay::run(DevApp::new(), "not-json\n{}\n", &mut fm2),
            Err(ReplayError::Parse { .. })
        ));
        let wrong_schema = jsonl.replacen("surface.replay.v1", "surface.replay.v99", 1);
        assert!(matches!(
            replay::run(DevApp::new(), &wrong_schema, &mut fm2),
            Err(ReplayError::Schema(_))
        ));
        let tampered = jsonl.replacen("\"btn\"", "\"btn2\"", 1);
        assert!(matches!(
            replay::run(DevApp::new(), &tampered, &mut fm2),
            Err(ReplayError::Edited { .. })
        ));
        let bad_end = format!(
            "{}\n{{\"type\":\"not_end\",\"hash\":\"0\",\"complete\":true,\"dom\":\"\"}}\n",
            jsonl.lines().next().unwrap()
        );
        assert!(matches!(
            replay::run(DevApp::new(), &bad_end, &mut fm2),
            Err(ReplayError::Parse { .. })
        ));
    }

    #[test]
    fn devtools_executor_covers_all_methods_and_error_branches() {
        let mut rt = Runtime::new(DevApp::new()).unwrap();
        rt.set_host_methods(&["Page.screenshot", "Wait.idle"]);

        // Unsupported version & unknown method
        let bad_ver = rt.execute_devtools(Request {
            v: 99,
            id: 1,
            method: "Devtools.capabilities".into(),
            params: json!({}),
        });
        assert!(!bad_ver.ok);
        assert!(!rt.execute_devtools(req(2, "No.such", json!({}))).ok);

        // Capabilities & DOM.bindings & DOM.scopes
        assert!(
            rt.execute_devtools(req(3, "Devtools.capabilities", json!({})))
                .ok
        );
        assert!(rt.execute_devtools(req(4, "DOM.bindings", json!({}))).ok);
        assert!(rt.execute_devtools(req(5, "DOM.scopes", json!({}))).ok);

        // Before frame -> NotReady for Paint.displayList, DOM.style, Layout.textLines
        assert!(
            !rt.execute_devtools(req(6, "Paint.displayList", json!({})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(7, "DOM.style", json!({"id": "btn"})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(8, "Layout.textLines", json!({})))
                .ok
        );
        let mut fm = FixedMetrics;
        assert!(
            !rt.execute_devtools_measured(req(9, "Layout.textLines", json!({})), &mut fm)
                .ok
        );

        // Trace errors before clock installed / stopped
        assert!(!rt.execute_devtools(req(10, "Trace.start", json!({}))).ok);
        assert!(!rt.execute_devtools(req(11, "Trace.stop", json!({}))).ok);
        assert!(!rt.execute_devtools(req(12, "Trace.read", json!({}))).ok);
        assert!(
            !rt.execute_devtools(req(13, "Trace.start", json!({"capacity": 0})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(14, "Trace.read", json!({"limit": 0})))
                .ok
        );

        // Install trace clock, start, double-start error, render, read with kinds, stop
        let counter = std::rc::Rc::new(std::cell::Cell::new(0.0f64));
        let c_factory = counter.clone();
        rt.set_trace_clock(Box::new(move || {
            let c = c_factory.clone();
            Box::new(move || {
                let v = c.get();
                c.set(v + 1.0);
                v
            })
        }));
        let _log_sink_guard = LOG_SINK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert!(
            rt.execute_devtools(req(15, "Trace.start", json!({"capacity": 64})))
                .ok
        );
        assert!(!rt.execute_devtools(req(16, "Trace.start", json!({}))).ok);

        // Render frame
        let _ = rt.render_extended(400., 400., &mut fm).unwrap();

        // Snapshot + Query with all CellCursorShapes + invalid_role
        for shape in [
            CellCursorShape::Block,
            CellCursorShape::HollowBlock,
            CellCursorShape::Bar,
            CellCursorShape::Underline,
        ] {
            rt.apply(DevMsg::CursorShape(shape)).unwrap();
            let _ = rt.render_extended(400., 400., &mut fm).unwrap();
            assert!(rt.execute_devtools(req(17, "DOM.snapshot", json!({}))).ok);
            assert!(
                rt.execute_devtools(req(18, "DOM.query", json!({"id": "term"})))
                    .ok
            );
        }
        assert!(
            !rt.execute_devtools(req(19, "DOM.query", json!({"role": "Bogus"})))
                .ok
        );

        // Paint.displayList & DOM.style & Layout.textLines
        assert!(
            rt.execute_devtools(req(20, "Paint.displayList", json!({"owner": "btn"})))
                .ok
        );
        assert!(
            rt.execute_devtools(req(21, "DOM.style", json!({"id": "btn"})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(22, "DOM.style", json!({"id": "missing"})))
                .ok
        );
        assert!(
            rt.execute_devtools_measured(req(23, "Layout.textLines", json!({})), &mut fm)
                .ok
        );
        assert!(
            rt.execute_devtools_measured(
                req(24, "Layout.textLines", json!({"id": "field"})),
                &mut fm,
            )
            .ok
        );
        assert!(
            !rt.execute_devtools_measured(
                req(25, "Layout.textLines", json!({"id": "missing"})),
                &mut fm,
            )
            .ok
        );

        // Input.dispatch valid & invalid forms
        assert!(
            rt.execute_devtools(req(
                26,
                "Input.dispatch",
                json!({"event": {"type": "pointer_move", "x": 10.0, "y": 10.0}}),
            ))
            .ok
        );
        assert!(!rt.execute_devtools(req(27, "Input.dispatch", json!({}))).ok);
        assert!(
            !rt.execute_devtools(req(
                28,
                "Input.dispatch",
                json!({"event": {"type": "pointer_leave"}, "events": []}),
            ))
            .ok
        );
        assert!(
            !rt.execute_devtools(req(29, "Input.dispatch", json!({"events": []})))
                .ok
        );

        // Action.activate / fill / setValue / key error & success branches
        assert!(
            !rt.execute_devtools(req(30, "Action.activate", json!({"id": "missing"})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(31, "Action.activate", json!({"id": "dis"})))
                .ok
        );
        assert!(
            rt.execute_devtools(req(32, "Action.activate", json!({"id": "btn"})))
                .ok
        );

        assert!(
            !rt.execute_devtools(req(33, "Action.fill", json!({"id": "btn", "value": "x"})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(34, "Action.fill", json!({"id": "ro", "value": "x"})))
                .ok
        );
        assert!(
            rt.execute_devtools(req(
                35,
                "Action.fill",
                json!({"id": "field", "value": "abc"}),
            ))
            .ok
        );

        assert!(
            !rt.execute_devtools(req(
                36,
                "Action.setValue",
                json!({"id": "btn", "value": 10.0}),
            ))
            .ok
        );
        assert!(
            rt.execute_devtools(req(
                37,
                "Action.setValue",
                json!({"id": "slider", "value": 55.0}),
            ))
            .ok
        );

        // Action.key: no focused control, read_only, multiline, all edit keys
        rt.dispatch(Event::Blur).unwrap();
        assert!(
            !rt.execute_devtools(req(38, "Action.key", json!({"key": "enter"})))
                .ok
        );
        // Focus read-only input -> Backspace rejected
        rt.queue().focus("ro");
        rt.flush().unwrap();
        assert!(
            !rt.execute_devtools(req(39, "Action.key", json!({"key": "backspace"})))
                .ok
        );
        // Focus multiline -> Enter inserts newline, plus all edit keys
        rt.queue().focus("multi");
        rt.flush().unwrap();
        for key in [
            "enter",
            "space",
            "left",
            "right",
            "up",
            "down",
            "home",
            "end",
            "page_up",
            "page_down",
            "backspace",
            "delete",
            "select_all",
            "undo",
            "redo",
            "tab",
            "escape",
        ] {
            let _ = rt.execute_devtools(req(40, "Action.key", json!({"key": key})));
        }

        // Composition active blocks Action.fill and non-Escape Action.key
        rt.queue().focus("field");
        rt.flush().unwrap();
        rt.dispatch(Event::Ime(ImeEvent::Preedit {
            text: "nihao".into(),
            selection: None,
        }))
        .unwrap();
        assert!(
            !rt.execute_devtools(req(41, "Action.fill", json!({"id": "field", "value": "x"})))
                .ok
        );
        assert!(
            !rt.execute_devtools(req(42, "Action.key", json!({"key": "left"})))
                .ok
        );
        assert!(
            rt.execute_devtools(req(43, "Action.key", json!({"key": "escape"})))
                .ok
        );

        // Modal open -> outside_modal error
        rt.apply(DevMsg::Modal(true)).unwrap();
        assert!(
            !rt.execute_devtools(req(44, "Action.activate", json!({"id": "btn"})))
                .ok
        );
        assert!(rt.execute_devtools(req(45, "DOM.scopes", json!({}))).ok);

        // Trace.read with kinds filter covering all kinds + Trace.stop
        assert!(rt
            .execute_devtools(req(
                46,
                "Trace.read",
                json!({
                    "limit": 20,
                    "kinds": ["Input", "Message", "Update", "Rebuild", "Layout", "Paint", "Present", "Error", "Log"]
                }),
            ))
            .ok);
        assert!(rt.execute_devtools(req(47, "Trace.stop", json!({}))).ok);
    }

    #[test]
    fn trace_recorder_and_log_sink_cover_json_ring_and_levels() {
        for kind in [
            RecordKind::Input,
            RecordKind::Message,
            RecordKind::Update,
            RecordKind::Rebuild,
            RecordKind::Layout,
            RecordKind::Paint,
            RecordKind::Present,
            RecordKind::Error,
            RecordKind::Log,
        ] {
            assert!(!kind.as_str().is_empty());
        }
        for handler in [
            Handler::Press,
            Handler::Input,
            Handler::Value,
            Handler::Key,
            Handler::Dismiss,
        ] {
            assert!(!handler.as_str().is_empty());
        }

        let t = std::rc::Rc::new(std::cell::Cell::new(0.0f64));
        let t_in = t.clone();
        let mut rec = Recorder::with_capacity(
            0, // clamped to 1
            Box::new(move || {
                let v = t_in.get();
                t_in.set(v + 5.0);
                v
            }),
        );
        assert_eq!(rec.capacity(), 1);
        assert!(rec.is_empty());
        assert_eq!(rec.earliest_seq(), None);
        assert_eq!(rec.frame(), 0);
        assert!(format!("{rec:?}").contains("Recorder"));
        assert_eq!(rec.now_ms(), 0.0);

        // Non-finite t_ms and negative/non-finite dur_ms handled cleanly
        rec.record_present(f64::NAN, -10.0);
        rec.record_present(12.5, f64::INFINITY);
        assert_eq!(rec.len(), 1);
        assert_eq!(rec.next_seq(), 2);
        assert_eq!(rec.earliest_seq(), Some(1));
        let jsonl = rec.export_jsonl();
        assert!(jsonl.contains("\"kind\":\"Present\""));

        // Exercise LogSink across all 5 levels and overflow past LOG_SINK_CAPACITY
        let _log_sink_guard = LOG_SINK_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let sink = LogSink::global();
        let logger = LogSink::logger();
        log::set_max_level(log::LevelFilter::Trace);
        assert!(logger.enabled(&log::Metadata::builder().level(log::Level::Trace).build()));
        for level in [
            log::Level::Error,
            log::Level::Warn,
            log::Level::Info,
            log::Level::Debug,
            log::Level::Trace,
        ] {
            logger.log(
                &log::Record::builder()
                    .level(level)
                    .target("cov_test")
                    .args(format_args!("msg-{level}"))
                    .build(),
            );
        }
        logger.flush();
        let _ = sink.dropped();

        // Drain into a Runtime's attached recorder
        let mut rt = Runtime::new(DevApp::new()).unwrap();
        rt.attach_trace(Recorder::with_capacity(32, Box::new(|| 1.0)));
        let _ = rt.trace_mut();
        let mut fm = FixedMetrics;
        let _ = rt.render_extended(400., 400., &mut fm).unwrap();
        let exported = rt.trace().unwrap().export_jsonl();
        assert!(exported.contains("\"kind\":\"Log\""));
    }
}

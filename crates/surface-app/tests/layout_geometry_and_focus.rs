use surface::{Color, Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, Event, LayoutReport, ModalDismissal, NodeGeometry, Queue, Runtime, ScrollTarget,
    View,
};

struct Metrics;
impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.chars().count() as f32 * size * 0.5, size)
    }
}

#[test]
fn post_layout_hook_reports_bounds_scroll_content_size_and_resize_with_zero_extra_frames() {
    #[derive(Clone)]
    enum Msg {
        SetTabs(usize),
        ScrollTo(f32),
    }

    struct StripApp {
        tabs: usize,
        queue: Option<Queue<Msg>>,
        reports: Vec<(Option<NodeGeometry>, Option<NodeGeometry>)>,
        rebuild_once: bool,
    }

    impl Application for StripApp {
        type Message = Msg;

        fn attach_queue(&mut self, queue: Queue<Msg>) {
            self.queue = Some(queue);
        }

        fn update(&mut self, msg: Msg) {
            match msg {
                Msg::SetTabs(count) => self.tabs = count,
                Msg::ScrollTo(x) => {
                    if let Some(queue) = &self.queue {
                        queue.scroll_to("strip", ScrollTarget::Offset { x, y: 0. });
                    }
                }
            }
        }

        fn layout_changed(&mut self, layout: LayoutReport<'_>) -> bool {
            let strip = layout.node("strip");
            let tab = layout.node("tab-2");
            self.reports.push((strip, tab));
            if self.rebuild_once {
                self.rebuild_once = false;
                return true;
            }
            false
        }

        fn view(&self) -> View<Msg> {
            let tabs = (0..self.tabs).map(|i| {
                View::new(
                    Node::new(Role::Button, format!("Tab {i}"))
                        .id(format!("tab-{i}"))
                        .text(format!("Tab {i}"))
                        .styled(
                            Style::default()
                                .width(Length::Px(100.))
                                .height(Length::Px(32.)),
                        ),
                )
            });
            let strip = View::new(
                Node::new(Role::Group, "Tabs").id("strip").styled(
                    Style::row()
                        .width(Length::Percent(1.))
                        .height(Length::Px(40.))
                        .clip(true),
                ),
            )
            .on_horizontal_scroll(|_, _| None)
            .children(tabs);
            View::new(Node::new(Role::Window, "App").styled(Style::column())).children([strip])
        }
    }

    let mut runtime = Runtime::new(StripApp {
        tabs: 2,
        queue: None,
        reports: Vec::new(),
        rebuild_once: true,
    })
    .unwrap();

    // First layout: 2 tabs (200px total) in a 240px viewport. tab-2 is absent.
    runtime.render_extended(240., 120., &mut Metrics).unwrap();
    let (strip, tab2) = runtime.app().reports.last().copied().unwrap();
    let strip = strip.expect("strip geometry reported on first layout");
    assert_eq!(strip.bounds, Rect::new(0., 0., 240., 40.));
    assert_eq!(strip.viewport, Rect::new(0., 0., 240., 120.));
    assert_eq!(strip.scroll_offset, (0., 0.));
    assert_eq!(strip.content_size, Some((240., 40.)));
    assert!(tab2.is_none());
    assert_eq!(runtime.node_geometry("strip"), Some(strip));
    assert_eq!(runtime.node_geometry("tab-2"), None);
    // Returning true requested a rebuild/next frame.
    assert!(runtime.needs_frame());

    // Second render settles cleanly with no extra frame requested.
    runtime.render_extended(240., 120., &mut Metrics).unwrap();
    assert!(!runtime.needs_frame());

    // Content grows wider without user scroll input (5 tabs = 500px > 240px).
    runtime.queue().post(Msg::SetTabs(5));
    runtime.flush().unwrap();
    runtime.render_extended(240., 120., &mut Metrics).unwrap();
    let (strip, tab2) = runtime.app().reports.last().copied().unwrap();
    let strip = strip.unwrap();
    assert_eq!(strip.content_size, Some((500., 40.)));
    assert_eq!(strip.scroll_offset, (0., 0.));
    assert!(tab2.is_some(), "tab-2 reported once mounted");

    // Scroll by Queue::scroll_to updates scroll_offset immediately after layout.
    runtime.queue().post(Msg::ScrollTo(80.));
    runtime.flush().unwrap();
    runtime.render_extended(240., 120., &mut Metrics).unwrap();
    let strip = runtime.node_geometry("strip").unwrap();
    assert_eq!(strip.scroll_offset, (80., 0.));
    assert_eq!(runtime.app().reports.last().unwrap().0, Some(strip));

    // Scroll by wheel updates scroll_offset.
    runtime
        .dispatch(Event::Scroll {
            x: 120.,
            y: 20.,
            delta_x: 40.,
            delta_y: 0.,
        })
        .unwrap();
    runtime.render_extended(240., 120., &mut Metrics).unwrap();
    let strip = runtime.node_geometry("strip").unwrap();
    assert!(
        strip.scroll_offset.0 > 80.,
        "wheel scrolled right: {:?}",
        strip.scroll_offset
    );

    // Resize updates bounds & viewport.
    runtime.render_extended(320., 160., &mut Metrics).unwrap();
    let strip = runtime.node_geometry("strip").unwrap();
    assert_eq!(strip.bounds, Rect::new(0., 0., 320., 40.));
    assert_eq!(strip.viewport, Rect::new(0., 0., 320., 160.));
    assert_eq!(strip.content_size, Some((500., 40.)));

    // An app without layout_changed requests zero animation frames.
    struct PlainApp;
    impl Application for PlainApp {
        type Message = ();
        fn update(&mut self, _: ()) {}
        fn view(&self) -> View<()> {
            View::new(Node::new(Role::Window, "Plain").styled(Style::column()))
        }
    }
    let mut plain = Runtime::new(PlainApp).unwrap();
    plain.render_extended(200., 100., &mut Metrics).unwrap();
    assert!(!plain.needs_frame());
}

#[test]
fn editor_caret_rect_is_reported_after_layout_and_updates_on_typing_and_resize() {
    struct EditorApp {
        value: String,
        last_caret: Option<Rect>,
        focused_caret: Option<(String, Rect)>,
    }

    impl Application for EditorApp {
        type Message = String;

        fn update(&mut self, value: String) {
            self.value = value;
        }

        fn layout_changed(&mut self, layout: LayoutReport<'_>) -> bool {
            self.last_caret = layout.caret("input");
            self.focused_caret = layout
                .focused_caret()
                .map(|(id, rect)| (id.to_owned(), rect));
            false
        }

        fn view(&self) -> View<String> {
            let input = View::new(
                Node::new(Role::TextInput, "Command")
                    .id("input")
                    .text(&self.value)
                    .styled(
                        Style::column()
                            .width(Length::Percent(1.))
                            .height(Length::Px(36.))
                            .padding(6.)
                            .font_size(16.)
                            .line_height(24.),
                    ),
            )
            .on_input(|text| text);
            View::new(Node::new(Role::Window, "App").styled(Style::column().padding(10.)))
                .children([input])
        }
    }

    let mut runtime = Runtime::new(EditorApp {
        value: String::new(),
        last_caret: None,
        focused_caret: None,
    })
    .unwrap();
    runtime.render_extended(300., 120., &mut Metrics).unwrap();
    runtime.activate("input").unwrap();
    runtime.render_extended(300., 120., &mut Metrics).unwrap();

    let empty_caret = runtime
        .editor_caret("input")
        .expect("focused empty editor reports caret rect");
    assert_eq!(runtime.app().last_caret, Some(empty_caret));
    assert_eq!(
        runtime.node_geometry("input").and_then(|g| g.caret),
        Some(empty_caret)
    );
    assert_eq!(
        runtime.app().focused_caret.as_ref(),
        Some(&("input".to_owned(), empty_caret))
    );
    assert!(empty_caret.width > 0. && empty_caret.height > 0.);

    // Typing moves the caret rect horizontally to the right.
    runtime.dispatch(Event::Text("/help 台灣".into())).unwrap();
    runtime.render_extended(300., 120., &mut Metrics).unwrap();
    let typed_caret = runtime.editor_caret("input").unwrap();
    assert!(
        typed_caret.x > empty_caret.x,
        "caret moved right: {empty_caret:?} -> {typed_caret:?}"
    );
    assert_eq!(runtime.app().last_caret, Some(typed_caret));

    // Resizing the window updates the node geometry and keeps caret valid.
    runtime.render_extended(480., 200., &mut Metrics).unwrap();
    let geom = runtime.node_geometry("input").unwrap();
    assert_eq!(geom.viewport, Rect::new(0., 0., 480., 200.));
    assert_eq!(geom.caret, runtime.editor_caret("input"));
}

#[test]
fn prior_focus_is_exposed_before_pointer_press_on_button_steals_focus() {
    #[derive(Clone)]
    enum Msg {
        Filter(String),
        Folder(String),
        OpenModal,
        CloseModal,
    }

    struct ModalApp {
        filter: String,
        folder: String,
        open: bool,
        defer_focus: bool,
        queue: Option<Queue<Msg>>,
        current_focus: Option<String>,
        prior_focus: Option<String>,
        restore_target: Option<String>,
        transitions: Vec<(Option<String>, Option<String>)>,
    }

    impl Application for ModalApp {
        type Message = Msg;

        fn attach_queue(&mut self, queue: Queue<Msg>) {
            self.queue = Some(queue);
        }

        fn focus_changed(&mut self, previous: Option<&str>, current: Option<&str>) {
            self.prior_focus = previous.map(str::to_owned);
            self.current_focus = current.map(str::to_owned);
            self.transitions
                .push((previous.map(str::to_owned), current.map(str::to_owned)));
        }

        fn update(&mut self, msg: Msg) {
            match msg {
                Msg::Filter(text) => self.filter = text,
                Msg::Folder(text) => self.folder = text,
                Msg::OpenModal => {
                    // When the + button stole focus on press, prior_focus holds the pre-click target.
                    self.restore_target = if self.current_focus.as_deref() == Some("new-workspace")
                    {
                        self.prior_focus.clone()
                    } else {
                        self.current_focus.clone()
                    };
                    self.open = true;
                }
                Msg::CloseModal => {
                    self.open = false;
                    if let (Some(queue), Some(target)) = (&self.queue, self.restore_target.take()) {
                        queue.focus(&target);
                    }
                }
            }
        }

        fn view(&self) -> View<Msg> {
            let filter = View::new(
                Node::new(Role::TextInput, "Filter")
                    .id("workspace-filter")
                    .text(&self.filter)
                    .styled(
                        Style::default()
                            .width(Length::Px(180.))
                            .height(Length::Px(32.)),
                    ),
            )
            .on_input(Msg::Filter);

            let mut plus = View::new(
                Node::new(Role::Button, "New workspace")
                    .id("new-workspace")
                    .text("+")
                    .styled(
                        Style::default()
                            .width(Length::Px(36.))
                            .height(Length::Px(36.))
                            .background(Color::rgb(60, 60, 70)),
                    ),
            )
            .on_press(Msg::OpenModal);
            if self.defer_focus {
                plus = plus.focus_on_pointer_release();
            }

            let modal = self.open.then(|| {
                let folder = View::new(
                    Node::new(Role::TextInput, "Folder")
                        .id("folder")
                        .text(&self.folder)
                        .styled(
                            Style::default()
                                .width(Length::Px(180.))
                                .height(Length::Px(32.)),
                        ),
                )
                .on_input(Msg::Folder);
                let cancel = View::new(
                    Node::new(Role::Button, "Cancel")
                        .id("cancel")
                        .text("Cancel")
                        .styled(
                            Style::default()
                                .width(Length::Px(80.))
                                .height(Length::Px(32.)),
                        ),
                )
                .on_press(Msg::CloseModal);
                View::new(
                    Node::new(Role::Dialog, "New workspace")
                        .id("dialog")
                        .styled(
                            Style::column()
                                .width(Length::Px(240.))
                                .height(Length::Px(120.)),
                        ),
                )
                .modal(Msg::CloseModal)
                .modal_dismissal(ModalDismissal::Escape)
                .modal_initial_focus("folder")
                .children([folder, cancel])
            });

            View::new(Node::new(Role::Window, "Hangar").styled(Style::column().gap(8.)))
                .children([filter, plus].into_iter().chain(modal))
        }
    }

    for defer_focus in [false, true] {
        for close_by_escape in [true, false] {
            let mut runtime = Runtime::new(ModalApp {
                filter: String::new(),
                folder: String::new(),
                open: false,
                defer_focus,
                queue: None,
                current_focus: None,
                prior_focus: None,
                restore_target: None,
                transitions: Vec::new(),
            })
            .unwrap();
            runtime.render_extended(320., 240., &mut Metrics).unwrap();

            // Click into workspace-filter.
            let filter_rect = runtime.node_geometry("workspace-filter").unwrap().bounds;
            let fx = filter_rect.x + 10.;
            let fy = filter_rect.y + 10.;
            runtime
                .dispatch(Event::PointerDown { x: fx, y: fy })
                .unwrap();
            runtime.dispatch(Event::PointerUp { x: fx, y: fy }).unwrap();
            assert_eq!(runtime.focused(), Some("workspace-filter"));

            // Click the + button to open the modal.
            let plus_rect = runtime.node_geometry("new-workspace").unwrap().bounds;
            let px = plus_rect.x + 10.;
            let py = plus_rect.y + 10.;
            runtime
                .dispatch(Event::PointerDown { x: px, y: py })
                .unwrap();
            if !defer_focus {
                assert_eq!(runtime.focused(), Some("new-workspace"));
                assert_eq!(runtime.previous_focus(), Some("workspace-filter"));
                assert_eq!(
                    runtime.focus_before_pointer_press(),
                    Some("workspace-filter")
                );
            }
            runtime.dispatch(Event::PointerUp { x: px, y: py }).unwrap();
            assert_eq!(runtime.focused(), Some("folder"));
            assert_eq!(
                runtime.focus_before_pointer_press(),
                Some("workspace-filter"),
                "defer_focus={defer_focus}"
            );

            // Close via Escape or Cancel button: focus returns cleanly to workspace-filter!
            runtime.render_extended(320., 240., &mut Metrics).unwrap();
            if close_by_escape {
                runtime.dispatch(Event::Cancel).unwrap();
            } else {
                let cancel_rect = runtime.node_geometry("cancel").unwrap().bounds;
                let cx = cancel_rect.x + 10.;
                let cy = cancel_rect.y + 10.;
                runtime
                    .dispatch(Event::PointerDown { x: cx, y: cy })
                    .unwrap();
                runtime.dispatch(Event::PointerUp { x: cx, y: cy }).unwrap();
            }
            runtime.flush().unwrap();
            assert_eq!(
                runtime.focused(),
                Some("workspace-filter"),
                "defer_focus={defer_focus} close_by_escape={close_by_escape}"
            );

            // Keyboard focus movement clears focus_before_pointer_press and updates previous_focus.
            runtime
                .dispatch(Event::FocusNext { reverse: false })
                .unwrap();
            assert_eq!(runtime.focused(), Some("new-workspace"));
            assert_eq!(runtime.previous_focus(), Some("workspace-filter"));
            assert_eq!(runtime.focus_before_pointer_press(), None);
        }
    }
}

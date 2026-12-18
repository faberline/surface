use surface::{Color, DisplayList, Length, Node, NodeId, PaintOp, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, DisplayContrast, Event, ModalDismissal, Runtime, SystemColorPair,
    SystemContrastColors, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    BasicDialogConfirmOptions, BasicDialogConfirmStyle, BasicDialogContent, BasicDialogMotion,
    BasicDialogOptions, Theme,
};

#[derive(Clone, Debug, PartialEq, Eq)]
enum Message {
    Open,
    Confirm,
    Cancel,
    Dismiss,
    Extra,
}

struct DialogApp {
    open: bool,
    dark: bool,
    confirm_options: BasicDialogConfirmOptions,
    direction: LayoutDirection,
    contrast: DisplayContrast,
    text_scale: f32,
    preferred_width: f32,
    window_size: (f32, f32),
    initial_focus: Option<&'static str>,
    with_cancel: bool,
    with_extra_button: bool,
    use_motion: bool,
    motion: BasicDialogMotion,
    confirm_label: &'static str,
    cancel_label: &'static str,
    events: Vec<Message>,
}

impl DialogApp {
    fn new(confirm_options: BasicDialogConfirmOptions) -> Self {
        Self {
            open: true,
            dark: false,
            confirm_options,
            direction: LayoutDirection::LeftToRight,
            contrast: DisplayContrast::default(),
            text_scale: 1.,
            preferred_width: 360.,
            window_size: (640., 480.),
            initial_focus: None,
            with_cancel: true,
            with_extra_button: false,
            use_motion: false,
            motion: BasicDialogMotion::new(true),
            confirm_label: "Delete",
            cancel_label: "Cancel",
            events: Vec::new(),
        }
    }
}

impl Application for DialogApp {
    type Message = Message;

    fn update(&mut self, message: Message) {
        self.events.push(message);
    }

    fn text_scale(&self) -> f32 {
        self.text_scale
    }

    fn view(&self) -> View<Message> {
        let theme = if self.dark {
            Theme::dark()
        } else {
            Theme::light()
        };
        let mut extra = Vec::new();
        if self.with_extra_button {
            extra.push(
                View::new(
                    Node::new(Role::Button, "Details")
                        .id("extra-btn")
                        .styled(Style::row().height(Length::Px(36.))),
                )
                .on_press(Message::Extra),
            );
        }
        let options = BasicDialogOptions {
            id: "dlg",
            label: "Confirm action",
            heading: Some("Delete file?"),
            supporting: Some("This removes the file permanently."),
            icon: None,
            window_size: self.window_size,
            preferred_width: self.preferred_width,
            direction: self.direction,
            dismissal: ModalDismissal::default(),
            alert: false,
            initial_focus: self.initial_focus,
            restore_focus_to: Some("trigger"),
        };
        let content = BasicDialogContent {
            extra,
            confirm: (self.confirm_label, Message::Confirm),
            cancel: self
                .with_cancel
                .then_some((self.cancel_label, Message::Cancel)),
            on_dismiss: Message::Dismiss,
        };
        let dialog = if !self.open && !self.use_motion {
            None
        } else if self.use_motion {
            if self.contrast != DisplayContrast::default() {
                theme.basic_dialog_with_confirm_motion_and_display_contrast(
                    options,
                    content,
                    self.confirm_options,
                    self.open,
                    &self.motion,
                    self.contrast,
                )
            } else {
                theme.basic_dialog_with_confirm_and_motion(
                    options,
                    content,
                    self.confirm_options,
                    self.open,
                    &self.motion,
                )
            }
        } else if self.contrast != DisplayContrast::default() {
            theme.basic_dialog_with_confirm_and_display_contrast(
                options,
                content,
                self.confirm_options,
                self.contrast,
            )
        } else {
            theme.basic_dialog_with_confirm(options, content, self.confirm_options)
        };
        let trigger = View::new(
            Node::new(Role::Button, "Open")
                .id("trigger")
                .styled(Style::row().height(Length::Px(40.))),
        )
        .on_press(Message::Open);
        View::new(Node::new(Role::Window, "").styled(Style::column().width(Length::Percent(1.))))
            .children(std::iter::once(trigger).chain(dialog))
    }
}

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, value: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        let natural = value.chars().count() as f32 * size * 0.6;
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, size * 1.4 * count)
    }

    fn measure_text(
        &mut self,
        value: &str,
        style: &surface::TextStyle,
        width: Option<f32>,
    ) -> (f32, f32) {
        let natural = value.chars().count() as f32 * (style.font_size * 0.6 + style.letter_spacing);
        let line_width = width.map_or(natural, |w| w.min(natural));
        let count = if natural <= line_width + 1e-3 {
            1.
        } else {
            (natural / line_width.max(1.)).ceil().max(1.)
        };
        (line_width, style.line_height_px() * count)
    }
}

fn render(runtime: &mut Runtime<DialogApp>) -> DisplayList {
    let (w, h) = runtime.app().window_size;
    runtime.render(w, h, &mut Metrics).unwrap()
}

fn id(runtime: &Runtime<DialogApp>, key: &str) -> NodeId {
    runtime
        .dom()
        .by_id(key)
        .unwrap_or_else(|| panic!("missing node {key}"))
}

fn node<'a>(runtime: &'a Runtime<DialogApp>, key: &str) -> &'a Node {
    runtime.dom().get(id(runtime, key)).unwrap()
}

fn bounds(runtime: &Runtime<DialogApp>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[id(runtime, key).index()].bounds
}

fn child_face<'a>(runtime: &'a Runtime<DialogApp>, button_id: &str) -> (NodeId, &'a Node) {
    let parent = id(runtime, button_id);
    let face_id = runtime.dom().children(parent).next().unwrap();
    (face_id, runtime.dom().get(face_id).unwrap())
}

fn action_label<'a>(runtime: &'a Runtime<DialogApp>, button_id: &str) -> &'a Node {
    let actions = id(runtime, "dlg-actions");
    let target = id(runtime, button_id);
    let mut children = runtime.dom().children(actions);
    while let Some(child) = children.next() {
        if child == target {
            let label_id = children.next().unwrap();
            return runtime.dom().get(label_id).unwrap();
        }
    }
    panic!("missing label sibling for {button_id}");
}

#[test]
fn filled_confirm_uses_filled_button_colors_height_and_corners_in_light_and_dark() {
    for dark in [false, true] {
        let mut app = DialogApp::new(BasicDialogConfirmOptions {
            style: BasicDialogConfirmStyle::Filled,
            disabled: false,
        });
        app.dark = dark;
        let mut runtime = Runtime::new(app).unwrap();
        render(&mut runtime);

        let theme = if dark { Theme::dark() } else { Theme::light() };
        let (face_id, face) = child_face(&runtime, "dlg-confirm");
        let face_rect = runtime.computed().unwrap().nodes[face_id.index()].bounds;
        let label = action_label(&runtime, "dlg-confirm");

        assert_eq!(face.style().background, theme.colors.primary);
        assert_eq!(label.style().foreground, theme.colors.on_primary);
        assert_eq!(face.style().corner_radii(), shape::FULL);
        assert_eq!(face_rect.height, 40.);

        // Cancel stays a text button.
        let (_, cancel_face) = child_face(&runtime, "dlg-cancel");
        let cancel_label = action_label(&runtime, "dlg-cancel");
        assert_eq!(cancel_face.style().background, Color::TRANSPARENT);
        assert_eq!(cancel_label.style().foreground, theme.colors.primary);
    }
}

#[test]
fn disabled_confirm_blocks_input_skips_tab_and_exposes_disabled_a11y() {
    let app = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: true,
    });
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    let theme = Theme::light();
    let Color(r, g, b, _) = theme.colors.on_surface;
    let (_, face) = child_face(&runtime, "dlg-confirm");
    let label = action_label(&runtime, "dlg-confirm");
    assert_eq!(face.style().background, Color(r, g, b, 31));
    assert_eq!(label.style().foreground, Color(r, g, b, 97));

    // Disabled in DOM and accessibility.
    assert!(node(&runtime, "dlg-confirm").is_disabled());
    assert!(!node(&runtime, "dlg-confirm").is_focusable());
    let frame = runtime.accessibility_frame().unwrap();
    assert!(frame
        .activation_target(id(&runtime, "dlg-confirm"))
        .is_none());
    assert!(frame.focus_target(id(&runtime, "dlg-confirm")).is_none());

    // Pointer click on disabled confirm sends nothing.
    let rect = bounds(&runtime, "dlg-confirm");
    let (x, y) = (rect.x + rect.width / 2., rect.y + rect.height / 2.);
    runtime.dispatch(Event::PointerMove { x, y }).unwrap();
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(&mut runtime);
    assert!(runtime.app().events.is_empty());

    // Tab stays on cancel (never visits disabled confirm).
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("dlg-cancel"));
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("dlg-cancel"));
}

#[test]
fn initial_focus_on_disabled_confirm_falls_back_to_focusable_control() {
    let mut app = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: true,
    });
    app.initial_focus = Some("dlg-confirm");
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);
    assert_eq!(runtime.focused(), Some("dlg-cancel"));

    // Also works when there is no cancel button and an extra focusable control exists.
    let mut app_no_cancel = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: true,
    });
    app_no_cancel.with_cancel = false;
    app_no_cancel.with_extra_button = true;
    app_no_cancel.initial_focus = Some("dlg-confirm");
    let mut runtime2 = Runtime::new(app_no_cancel).unwrap();
    render(&mut runtime2);
    assert_eq!(runtime2.focused(), Some("extra-btn"));
}

#[test]
fn filled_confirm_works_with_forced_colors_rtl_large_text_stacked_and_motion() {
    let system = SystemContrastColors::new(
        SystemColorPair {
            background: Color(0, 0, 0, 255),
            foreground: Color(255, 255, 255, 255),
        },
        SystemColorPair {
            background: Color(16, 16, 16, 255),
            foreground: Color(240, 240, 0, 255),
        },
        SystemColorPair {
            background: Color(0, 120, 215, 255),
            foreground: Color(255, 255, 255, 255),
        },
    )
    .with_disabled_text(Color(150, 150, 150, 255));

    // Forced colors + RTL + motion (enabled).
    let mut app = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: false,
    });
    app.contrast = DisplayContrast::Forced(system);
    app.direction = LayoutDirection::RightToLeft;
    app.use_motion = true;
    let mut runtime = Runtime::new(app).unwrap();
    render(&mut runtime);

    let (_, face) = child_face(&runtime, "dlg-confirm");
    let label = action_label(&runtime, "dlg-confirm");
    assert_eq!(face.style().background, system.button.background);
    assert_eq!(label.style().foreground, system.button.foreground);
    assert!(face.style().border_width > 0.);
    // RTL places confirm to the left of cancel when side by side.
    assert!(bounds(&runtime, "dlg-confirm").x < bounds(&runtime, "dlg-cancel").x);

    // Forced colors disabled confirm uses disabled_text.
    let mut disabled_app = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: true,
    });
    disabled_app.contrast = DisplayContrast::Forced(system);
    let mut runtime_disabled = Runtime::new(disabled_app).unwrap();
    render(&mut runtime_disabled);
    let (_, d_face) = child_face(&runtime_disabled, "dlg-confirm");
    let d_label = action_label(&runtime_disabled, "dlg-confirm");
    assert_eq!(d_face.style().background, system.canvas.background);
    assert_eq!(d_label.style().foreground, system.disabled_text.unwrap());

    // Stacked layout with narrow width + large text.
    let mut stacked = DialogApp::new(BasicDialogConfirmOptions {
        style: BasicDialogConfirmStyle::Filled,
        disabled: false,
    });
    stacked.preferred_width = 280.;
    stacked.text_scale = 2.;
    stacked.confirm_label = "Confirm deletion";
    stacked.cancel_label = "Keep existing file";
    let mut runtime_stacked = Runtime::new(stacked).unwrap();
    render(&mut runtime_stacked);
    let confirm_rect = bounds(&runtime_stacked, "dlg-confirm");
    let cancel_rect = bounds(&runtime_stacked, "dlg-cancel");
    assert!(
        confirm_rect.y + confirm_rect.height <= cancel_rect.y + 0.5,
        "narrow large-text actions should stack with confirm above cancel: {confirm_rect:?} vs {cancel_rect:?}"
    );
}

#[test]
fn default_confirm_options_match_existing_basic_dialog_exactly() {
    struct CompareApp {
        explicit: bool,
    }
    impl Application for CompareApp {
        type Message = Message;
        fn update(&mut self, _: Message) {}
        fn view(&self) -> View<Message> {
            let theme = Theme::light();
            let options = BasicDialogOptions {
                id: "dlg",
                label: "Dialog",
                heading: Some("Title"),
                supporting: Some("Body text"),
                icon: None,
                window_size: (640., 480.),
                preferred_width: 360.,
                direction: LayoutDirection::LeftToRight,
                dismissal: ModalDismissal::default(),
                alert: false,
                initial_focus: None,
                restore_focus_to: None,
            };
            let content = BasicDialogContent {
                extra: Vec::new(),
                confirm: ("OK", Message::Confirm),
                cancel: Some(("Cancel", Message::Cancel)),
                on_dismiss: Message::Dismiss,
            };
            let dialog = if self.explicit {
                theme
                    .basic_dialog_with_confirm(
                        options,
                        content,
                        BasicDialogConfirmOptions::default(),
                    )
                    .unwrap()
            } else {
                theme.basic_dialog(options, content).unwrap()
            };
            View::new(Node::new(Role::Window, "").styled(Style::column())).children([dialog])
        }
    }

    let mut legacy = Runtime::new(CompareApp { explicit: false }).unwrap();
    let mut explicit = Runtime::new(CompareApp { explicit: true }).unwrap();
    let dl_a = legacy.render(640., 480., &mut Metrics).unwrap();
    let dl_b = explicit.render(640., 480., &mut Metrics).unwrap();

    assert_eq!(legacy.dom().len(), explicit.dom().len());
    assert_eq!(dl_a.ops.len(), dl_b.ops.len());
    for (a, b) in dl_a.ops.iter().zip(dl_b.ops.iter()) {
        match (a, b) {
            (
                PaintOp::Quad {
                    rect: ra,
                    color: ca,
                    ..
                },
                PaintOp::Quad {
                    rect: rb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ca, cb);
            }
            (
                PaintOp::StyledText {
                    rect: ra,
                    text: ta,
                    color: ca,
                    ..
                },
                PaintOp::StyledText {
                    rect: rb,
                    text: tb,
                    color: cb,
                    ..
                },
            ) => {
                assert_eq!(ra, rb);
                assert_eq!(ta, tb);
                assert_eq!(ca, cb);
            }
            _ => {}
        }
    }
}

fn prompt_options() -> BasicDialogOptions<'static> {
    BasicDialogOptions {
        id: "notice",
        label: "Session expiry",
        heading: None,
        supporting: None,
        icon: None,
        window_size: (420., 320.),
        preferred_width: 320.,
        direction: LayoutDirection::LeftToRight,
        dismissal: ModalDismissal::default(),
        alert: false,
        initial_focus: Some("notice-confirm"),
        restore_focus_to: None,
    }
}

fn acknowledgement() -> BasicDialogContent<'static, Message> {
    BasicDialogContent {
        extra: vec![],
        confirm: ("OK", Message::Confirm),
        cancel: None,
        on_dismiss: Message::Dismiss,
    }
}

#[test]
fn dialogs_reject_unusable_viewports_and_do_not_mount_finished_exits() {
    let theme = Theme::light();
    for bad in [f32::NAN, f32::INFINITY, 0., -1.] {
        let options = prompt_options();
        for invalid in [
            BasicDialogOptions {
                window_size: (bad, 320.),
                ..options
            },
            BasicDialogOptions {
                window_size: (420., bad),
                ..options
            },
            BasicDialogOptions {
                preferred_width: bad,
                ..options
            },
        ] {
            assert!(theme.basic_dialog(invalid, acknowledgement()).is_none());
        }
    }
    assert!(theme
        .basic_dialog_with_motion(
            prompt_options(),
            acknowledgement(),
            false,
            &BasicDialogMotion::new(false)
        )
        .is_none());
}

#[derive(Clone, Copy)]
enum Prompt {
    Bare,
    Icon,
    CustomFont,
    DefaultFont,
    DisabledConfirm,
}

struct PromptApp(Prompt, Vec<Message>);
impl Application for PromptApp {
    type Message = Message;
    fn update(&mut self, message: Message) {
        self.1.push(message);
    }
    fn view(&self) -> View<Message> {
        let theme = Theme::light();
        let mut options = prompt_options();
        let mut content = acknowledgement();
        let motion = BasicDialogMotion::new(true);
        let dialog = match self.0 {
            Prompt::Bare => theme.basic_dialog_with_motion(options, content, true, &motion),
            Prompt::Icon => {
                options.icon = Some("!");
                options.supporting = Some("");
                theme.basic_dialog_with_motion_and_display_contrast(
                    options,
                    content,
                    true,
                    &motion,
                    DisplayContrast::Increased,
                )
            }
            Prompt::CustomFont => {
                options.supporting = Some("Session expired");
                theme.basic_dialog_with_supporting_font_and_motion(
                    options,
                    content,
                    &surface::FontFamily::Named("Notice".into()),
                    true,
                    &motion,
                )
            }
            Prompt::DefaultFont => {
                options.supporting = Some("Session expired");
                theme.basic_dialog_with_supporting_font_and_display_contrast(
                    options,
                    content,
                    &surface::FontFamily::Default,
                    DisplayContrast::Increased,
                )
            }
            Prompt::DisabledConfirm => {
                options.initial_focus = Some("notice-cancel");
                content.cancel = Some(("Later", Message::Cancel));
                theme.basic_dialog_with_confirm_and_motion(
                    options,
                    content,
                    BasicDialogConfirmOptions {
                        disabled: true,
                        ..Default::default()
                    },
                    true,
                    &motion,
                )
            }
        };
        theme.page(dialog)
    }
}

#[test]
fn compact_prompts_keep_their_accessible_label_supporting_font_and_enabled_action() {
    for case in [
        Prompt::Bare,
        Prompt::Icon,
        Prompt::CustomFont,
        Prompt::DefaultFont,
        Prompt::DisabledConfirm,
    ] {
        let mut runtime = Runtime::new(PromptApp(case, vec![])).unwrap();
        runtime.render_extended(420., 320., &mut Metrics).unwrap();
        let dom = runtime.dom();
        assert_eq!(
            dom.get(dom.by_id("notice").unwrap()).unwrap().name(),
            "Session expiry"
        );
        assert!(dom.by_id("notice-heading").is_none());
        assert_eq!(
            dom.by_id("notice-icon").is_some(),
            matches!(case, Prompt::Icon)
        );
        let text = dom.by_id("notice-supporting");
        match case {
            Prompt::CustomFont | Prompt::DefaultFont => {
                let supporting = dom.get(text.unwrap()).unwrap();
                let family = supporting.style().text_style().family;
                let expected = if matches!(case, Prompt::CustomFont) {
                    surface::FontFamily::Named("Notice".into())
                } else {
                    surface::FontFamily::Default
                };
                assert_eq!(supporting.text_value(), Some("Session expired"));
                assert_eq!(family, expected);
            }
            _ => assert!(text.is_none()),
        }
        let (target, message) = if matches!(case, Prompt::DisabledConfirm) {
            ("notice-cancel", Message::Cancel)
        } else {
            ("notice-confirm", Message::Confirm)
        };
        assert_eq!(runtime.focused(), Some(target));
        runtime.dispatch(Event::Activate).unwrap();
        assert_eq!(runtime.app().1, [message]);
    }
}

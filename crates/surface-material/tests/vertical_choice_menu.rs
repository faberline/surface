use surface::{Color, ExtendedPaintOp, Node, Rect, Role, Style};
use surface_app::{
    AccessibilityActivationResult, AnimationFrame, AnimationUpdate, Application, EditKey, Event,
    Key, KeyPress, Modifiers, Runtime, SystemColorPair, View,
};
use surface_material::{
    shape::{self, LayoutDirection},
    typography, CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions, Theme,
    VerticalChoiceMenuAppearance, VerticalChoiceMenuGroup, VerticalMenuPalette,
    VerticalMenuSelection,
};
use surface_wgpu::TextSystem;

#[derive(Clone, Copy)]
enum Message {
    Open,
    Dismiss,
    Choose(&'static str),
}

struct Fixture {
    open: bool,
    rtl: bool,
    large: bool,
    mode: VerticalMenuPalette,
    selected_item: Option<SystemColorPair>,
    commands: bool,
    missing_name: bool,
    sort: &'static str,
    view: &'static str,
    checked: Vec<&'static str>,
    choices: Vec<&'static str>,
    measurement: CommandMenuMeasurement,
}

impl Default for Fixture {
    fn default() -> Self {
        Self {
            open: false,
            rtl: false,
            large: false,
            mode: VerticalMenuPalette::Standard,
            selected_item: None,
            commands: false,
            missing_name: false,
            sort: "sort-old",
            view: "view-grid",
            checked: vec!["check-disabled"],
            choices: Vec::new(),
            measurement: CommandMenuMeasurement::default(),
        }
    }
}

impl Fixture {
    fn theme(&self) -> Theme {
        if self.rtl {
            Theme::dark()
        } else {
            Theme::light()
        }
    }
}

impl Application for Fixture {
    type Message = Message;

    fn update(&mut self, message: Message) {
        match message {
            Message::Open => self.open = true,
            Message::Dismiss => self.open = false,
            Message::Choose(id) => {
                self.choices.push(id);
                match id {
                    "sort-new" | "sort-old" => {
                        self.sort = id;
                        self.open = false;
                    }
                    "view-list" | "view-grid" => {
                        self.view = id;
                        self.open = false;
                    }
                    "report" => self.open = false,
                    _ => {
                        if let Some(index) = self.checked.iter().position(|choice| *choice == id) {
                            self.checked.remove(index);
                        } else {
                            self.checked.push(id);
                        }
                    }
                }
            }
        }
    }

    fn text_scale(&self) -> f32 {
        if self.large {
            2.
        } else {
            1.
        }
    }

    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        self.measurement.advance("choices", "trigger", &frame)
    }

    fn view(&self) -> View<Message> {
        let theme = self.theme();
        let item = |id, label, disabled| CommandMenuItem {
            id,
            label,
            disabled,
            leading_icon: None,
            trailing_icon: None,
            on_press: Message::Choose(id),
        };
        let middle = if self.commands {
            VerticalChoiceMenuGroup {
                id: "view-group",
                label: "動作",
                mode: VerticalMenuSelection::Commands,
                items: vec![item("report", "報告", false)],
            }
        } else {
            VerticalChoiceMenuGroup {
                id: "view-group",
                label: "版面",
                mode: VerticalMenuSelection::Single {
                    selected_id: Some(self.view),
                },
                items: vec![
                    item("view-list", "清單", false),
                    item("view-grid", "格線", true),
                ],
            }
        };
        let options = CommandMenuOptions {
            id: "choices",
            label: "視圖設定",
            trigger_id: "trigger",
            open: self.open,
            direction: if self.rtl {
                LayoutDirection::RightToLeft
            } else {
                LayoutDirection::LeftToRight
            },
            preferred_width: 240.,
            restore_focus_to: None,
        };
        let groups = [
            VerticalChoiceMenuGroup {
                id: "sort-group",
                label: if self.missing_name { " " } else { "排序" },
                mode: VerticalMenuSelection::Single {
                    selected_id: Some(self.sort),
                },
                items: vec![
                    item("sort-new", "最新", false),
                    item("sort-old", "最舊", false),
                    item("sort-disabled", "停用的完整檔案名稱", true),
                ],
            },
            middle,
            VerticalChoiceMenuGroup {
                id: "check-group",
                label: "篩選",
                mode: VerticalMenuSelection::Multiple {
                    checked_ids: &self.checked,
                },
                items: vec![
                    item("check-pins", "釘選", false),
                    item("check-recent", "最近", false),
                    item("check-disabled", "停用的篩選", true),
                ],
            },
        ];
        let trigger = theme.button("trigger", "開啟", Message::Open);
        let menu = if let Some(selected) = self.selected_item {
            theme.vertical_choice_menu_with_appearance(
                options,
                VerticalChoiceMenuAppearance {
                    palette: self.mode,
                    selected_item: Some(selected),
                },
                trigger,
                groups,
                Message::Dismiss,
                &self.measurement,
            )
        } else {
            theme.vertical_choice_menu(
                options,
                self.mode,
                trigger,
                groups,
                Message::Dismiss,
                &self.measurement,
            )
        };
        View::new(Node::new(Role::Window, "Gallery").styled(Style::column().padding(20.)))
            .children([menu, theme.button("outside", "關於", Message::Dismiss)])
    }
}

fn render(runtime: &mut Runtime<Fixture>, width: f32, height: f32) {
    let mut fonts = TextSystem::default();
    for _ in 0..8 {
        runtime.render_extended(width, height, &mut fonts).unwrap();
        if !runtime.needs_frame() {
            return;
        }
    }
    panic!("menu did not settle");
}

fn open(runtime: &mut Runtime<Fixture>, width: f32, height: f32) {
    render(runtime, width, height);
    assert!(runtime.activate("trigger").unwrap());
    render(runtime, width, height);
}

fn node<'a>(runtime: &'a Runtime<Fixture>, key: &str) -> &'a Node {
    runtime
        .dom()
        .get(runtime.dom().by_id(key).unwrap())
        .unwrap()
}

fn bounds(runtime: &Runtime<Fixture>, key: &str) -> Rect {
    runtime.computed().unwrap().nodes[runtime.dom().by_id(key).unwrap().index()].bounds
}

fn key(runtime: &mut Runtime<Fixture>, key: EditKey) {
    assert!(runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false,
        })
        .unwrap());
}

#[test]
fn single_choice_uses_named_independent_groups_and_one_change() {
    let mut runtime = Runtime::new(Fixture::default()).unwrap();
    open(&mut runtime, 720., 760.);
    assert_eq!(runtime.focused(), Some("sort-new"));
    assert_eq!(node(&runtime, "choices").role(), Role::Menu);
    assert_eq!(node(&runtime, "sort-group").name(), "排序");
    assert_eq!(node(&runtime, "view-group").name(), "版面");
    assert_eq!(node(&runtime, "check-group").name(), "篩選");
    assert_eq!(node(&runtime, "sort-new").role(), Role::MenuItem);
    assert_eq!(
        node(&runtime, "sort-new").menu_radio_checked_state(),
        Some(false)
    );
    assert_eq!(
        node(&runtime, "sort-old").menu_radio_checked_state(),
        Some(true)
    );
    assert_eq!(
        node(&runtime, "view-grid").menu_radio_checked_state(),
        Some(true)
    );
    assert_eq!(node(&runtime, "check-pins").is_checked(), Some(false));
    assert_eq!(
        node(&runtime, "check-pins").menu_radio_checked_state(),
        None
    );

    key(&mut runtime, EditKey::Down);
    assert_eq!(runtime.focused(), Some("sort-old"));
    assert!(!runtime.dispatch(Event::Activate).unwrap());
    key(&mut runtime, EditKey::Down);
    assert_eq!(runtime.focused(), Some("sort-disabled"));
    runtime.dispatch(Event::Activate).unwrap();
    assert!(runtime.app().choices.is_empty());

    let frame = runtime.accessibility_frame().unwrap();
    let checked = runtime.dom().by_id("sort-old").unwrap();
    let disabled = runtime.dom().by_id("sort-disabled").unwrap();
    assert!(frame.focus_target(checked).is_some());
    assert!(frame.focus_target(disabled).is_some());
    assert!(frame.activation_target(checked).is_none());
    assert!(frame.activation_target(disabled).is_none());
    let target = frame
        .activation_target(runtime.dom().by_id("sort-new").unwrap())
        .unwrap();
    assert_eq!(
        runtime.accessibility_activate(&target).unwrap(),
        AccessibilityActivationResult::Activated
    );
    render(&mut runtime, 720., 760.);
    assert_eq!(runtime.app().choices, ["sort-new"]);
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("trigger"));

    open(&mut runtime, 720., 760.);
    assert_eq!(
        node(&runtime, "sort-new").menu_radio_checked_state(),
        Some(true)
    );
    assert_eq!(
        node(&runtime, "sort-old").menu_radio_checked_state(),
        Some(false)
    );
    assert_eq!(
        node(&runtime, "view-grid").menu_radio_checked_state(),
        Some(true)
    );
    assert!(!runtime.dispatch(Event::Activate).unwrap());
    assert_eq!(runtime.app().choices, ["sort-new"]);
}

#[test]
fn independent_checks_stay_open_and_keep_stable_art_and_focus() {
    let mut runtime = Runtime::new(Fixture::default()).unwrap();
    open(&mut runtime, 720., 760.);
    key(&mut runtime, EditKey::End);
    assert_eq!(runtime.focused(), Some("check-disabled"));
    runtime.dispatch(Event::Activate).unwrap();
    key(&mut runtime, EditKey::Up);
    assert_eq!(runtime.focused(), Some("check-recent"));
    let geometry = bounds(&runtime, "check-recent-leading");
    let label = bounds(&runtime, "check-recent-label");
    let frame = runtime.accessibility_frame().unwrap();
    let focus = frame
        .focus_target(runtime.dom().by_id("check-recent").unwrap())
        .unwrap();
    let space = KeyPress::new(Key::Space, Modifiers::default());
    assert!(runtime
        .accessibility_key(&focus, &space, Some(Event::Activate))
        .unwrap());
    runtime.key_released(&Key::Space);
    render(&mut runtime, 720., 760.);
    assert!(runtime.app().open);
    assert_eq!(runtime.focused(), Some("check-recent"));
    assert_eq!(node(&runtime, "check-recent").is_checked(), Some(true));
    assert_eq!(bounds(&runtime, "check-recent-leading"), geometry);
    assert_eq!(bounds(&runtime, "check-recent-label"), label);

    let tap = bounds(&runtime, "check-pins");
    let (x, y) = (tap.x + tap.width / 2., tap.y + tap.height / 2.);
    runtime.dispatch_touch(Event::PointerDown { x, y }).unwrap();
    runtime.cancel_pointer().unwrap();
    assert!(!runtime.dispatch_touch(Event::PointerUp { x, y }).unwrap());
    assert_eq!(runtime.app().choices, ["check-recent"]);
    runtime.dispatch(Event::PointerDown { x, y }).unwrap();
    runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    render(&mut runtime, 720., 760.);
    assert_eq!(runtime.app().choices, ["check-recent", "check-pins"]);
    assert_eq!(node(&runtime, "check-pins").is_checked(), Some(true));
    assert_eq!(node(&runtime, "check-recent").is_checked(), Some(true));
    let repeat = KeyPress::new(Key::Enter, Modifiers::default()).with_repeat(true);
    assert!(runtime.key(&repeat).unwrap());
    assert_eq!(runtime.app().choices.len(), 2);
    assert!(runtime.dispatch(Event::Activate).unwrap());
    render(&mut runtime, 720., 760.);
    assert_eq!(node(&runtime, "check-pins").is_checked(), Some(false));
    assert_eq!(node(&runtime, "check-recent").is_checked(), Some(true));
    assert!(runtime.app().open);

    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .unwrap();
    render(&mut runtime, 720., 760.);
    assert!(!runtime.app().open);
    assert_eq!(runtime.focused(), Some("outside"));
    assert_eq!(runtime.app().checked, ["check-disabled", "check-recent"]);
}

#[test]
fn both_palettes_paint_a_stable_logical_leading_check() {
    for (rtl, mode) in [
        (false, VerticalMenuPalette::Standard),
        (true, VerticalMenuPalette::Vibrant),
    ] {
        let mut runtime = Runtime::new(Fixture {
            rtl,
            large: rtl,
            mode,
            ..Fixture::default()
        })
        .unwrap();
        let (w, h) = if rtl { (320., 480.) } else { (720., 760.) };
        open(&mut runtime, w, h);
        let theme = runtime.app().theme();
        let (fill, ink) = if rtl {
            (theme.colors.tertiary, theme.colors.on_tertiary)
        } else {
            (
                theme.colors.tertiary_container,
                theme.colors.on_tertiary_container,
            )
        };
        let face = bounds(&runtime, "sort-old-face");
        let row = bounds(&runtime, "sort-old");
        let mark = bounds(&runtime, "sort-old-leading");
        let unchecked = bounds(&runtime, "sort-new-leading");
        assert_eq!(node(&runtime, "sort-old-face").style().background, fill);
        assert_eq!(node(&runtime, "sort-old-face").style().state_layer, ink);
        assert_eq!(
            node(&runtime, "sort-old-face").style().corner_radii(),
            shape::MEDIUM
        );
        assert_eq!(node(&runtime, "sort-old-label").style().foreground, ink);
        assert_eq!(
            node(&runtime, "sort-old-label").style().text_style(),
            typography::LABEL_LARGE
        );
        assert_eq!(
            (mark.width, mark.height, unchecked.width, unchecked.height),
            (20., 20., 20., 20.)
        );
        assert!(!node(&runtime, "sort-old-leading").is_focusable());
        assert_eq!(
            if rtl {
                face.x + face.width - mark.x - mark.width
            } else {
                mark.x - face.x
            },
            12.
        );
        assert!(row.height >= 48. && face.height >= 44.);
        if rtl {
            assert!(bounds(&runtime, "sort-disabled-label").height >= 80.);
        } else {
            assert_eq!((row.height, face.height), (48., 44.));
        }
        let Color(r, g, b, _) = theme.colors.tertiary_container;
        assert_eq!(
            node(&runtime, "view-grid-face").style().background,
            if rtl {
                Color::TRANSPARENT
            } else {
                Color(r, g, b, 97)
            }
        );
        assert_eq!(node(&runtime, "view-grid-label").style().foreground.3, 97);

        let mut fonts = TextSystem::default();
        let paint = runtime.render_extended(w, h, &mut fonts).unwrap();
        assert!(paint.ops().iter().any(|op| {
            matches!(op, ExtendedPaintOp::FillPath(path)
                if path.color() == ink && path.rect().intersect(mark) == path.rect())
        }));
    }
}

#[test]
fn host_selection_colors_only_paint_enabled_checked_rows() {
    let pair = SystemColorPair {
        background: Color::rgb(41, 16, 93),
        foreground: Color::rgb(248, 215, 173),
    };
    for palette in [VerticalMenuPalette::Standard, VerticalMenuPalette::Vibrant] {
        let mut runtime = Runtime::new(Fixture {
            mode: palette,
            selected_item: Some(pair),
            commands: true,
            checked: vec!["check-disabled", "check-pins"],
            ..Fixture::default()
        })
        .unwrap();
        open(&mut runtime, 720., 760.);
        for id in ["sort-old", "check-pins"] {
            let face = format!("{id}-face");
            let label = format!("{id}-label");
            assert_eq!(node(&runtime, &face).style().background, pair.background);
            assert_eq!(node(&runtime, &label).style().foreground, pair.foreground);
        }
        let theme = runtime.app().theme();
        let normal = match palette {
            VerticalMenuPalette::Standard => theme.colors.on_surface,
            VerticalMenuPalette::Vibrant => theme.colors.on_tertiary_container,
        };
        for id in ["sort-new", "report", "check-recent"] {
            assert_eq!(
                node(&runtime, &format!("{id}-face")).style().background,
                Color::TRANSPARENT
            );
            assert_eq!(
                node(&runtime, &format!("{id}-label")).style().foreground,
                normal
            );
        }
        assert_ne!(
            node(&runtime, "check-disabled-face").style().background,
            pair.background
        );
        assert_eq!(
            node(&runtime, "check-disabled-label").style().foreground.3,
            97
        );
    }
}

#[test]
fn named_command_group_remains_ordinary_and_blank_radio_group_is_rejected() {
    let mut runtime = Runtime::new(Fixture {
        commands: true,
        ..Fixture::default()
    })
    .unwrap();
    open(&mut runtime, 720., 760.);
    let command = node(&runtime, "report");
    assert_eq!(command.role(), Role::MenuItem);
    assert_eq!(command.is_checked(), None);
    assert_eq!(command.menu_radio_checked_state(), None);
    assert!(runtime.dom().by_id("report-leading").is_none());
    assert!(runtime.activate("report").unwrap());
    assert_eq!(runtime.app().choices, ["report"]);

    let mut invalid = Runtime::new(Fixture {
        missing_name: true,
        ..Fixture::default()
    })
    .unwrap();
    open(&mut invalid, 720., 760.);
    assert!(invalid.dom().by_id("choices").is_none());
    assert_eq!(node(&invalid, "trigger").expanded_state(), Some(false));
}

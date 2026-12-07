use surface::{Color, Corners, ExtendedPaintOp, Node, Rect, Role, Style};
use surface_app::{
    AccessibilityScrollDirection, AccessibilityScrollResult, AnimationFrame, AnimationUpdate,
    Application, EditKey, Event, Runtime, View,
};
use surface_material::{
    shape::LayoutDirection, CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions, Theme,
    VectorIcon, VerticalCommandMenuGroup, VerticalMenuPalette,
};
use surface_wgpu::TextSystem;

#[derive(Clone, Copy)]
enum Message {
    Open,
    Dismiss,
    Choose(&'static str),
}

#[derive(Default)]
struct Fixture {
    open: bool,
    chosen: Vec<&'static str>,
    rtl: bool,
    large: bool,
    palette: VerticalMenuPalette,
    many: bool,
    measurement: CommandMenuMeasurement,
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

    fn update(&mut self, message: Self::Message) {
        match message {
            Message::Open => self.open = true,
            Message::Dismiss => self.open = false,
            Message::Choose(id) => {
                self.chosen.push(id);
                self.open = false;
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
        self.measurement.advance("vertical", "trigger", &frame)
    }

    fn view(&self) -> View<Self::Message> {
        let theme = self.theme();
        let icon = || VectorIcon::new([[2., 2.], [22., 2.], [22., 22.], [2., 22.]]);
        let command = |id: &'static str, label, disabled, icons| CommandMenuItem {
            id,
            label,
            leading_icon: if icons { icon() } else { None },
            trailing_icon: if icons { icon() } else { None },
            disabled,
            on_press: Message::Choose(id),
        };
        let mut next = vec![command("archive", "封存", false, false)];
        if self.many {
            next.extend([
                command("load", "載入已儲存的工作區與標籤", false, false),
                command("clear", "清除", false, false),
                command("sort", "排序", false, false),
                command("report", "列出工作區中的完整報告", false, false),
                command("last", "結束", false, false),
            ]);
        }
        let menu = theme.vertical_command_menu(
            CommandMenuOptions {
                id: "vertical",
                label: "報告操作",
                trigger_id: "trigger",
                open: self.open,
                direction: if self.rtl {
                    LayoutDirection::RightToLeft
                } else {
                    LayoutDirection::LeftToRight
                },
                preferred_width: 240.,
                restore_focus_to: None,
            },
            self.palette,
            theme.button("trigger", "開啟", Message::Open),
            [
                VerticalCommandMenuGroup {
                    id: "documents",
                    label: Some("文件"),
                    items: vec![
                        command("disabled", "停用", true, false),
                        command("save", "儲存", false, true),
                    ],
                },
                VerticalCommandMenuGroup {
                    id: "other",
                    label: Some("其他動作"),
                    items: next,
                },
                VerticalCommandMenuGroup {
                    id: "empty",
                    label: Some("沒有可用的動作"),
                    items: Vec::new(),
                },
            ],
            Message::Dismiss,
            &self.measurement,
        );
        View::new(Node::new(Role::Window, "Gallery").styled(Style::column().padding(20.)))
            .children([menu])
    }
}

fn settle(runtime: &mut Runtime<Fixture>, width: f32, height: f32) {
    let mut fonts = TextSystem::default();
    for _ in 0..7 {
        runtime.render_extended(width, height, &mut fonts).unwrap();
    }
}

fn render_until_idle(runtime: &mut Runtime<Fixture>, width: f32, height: f32) -> usize {
    let mut fonts = TextSystem::default();
    for count in 1..=8 {
        runtime.render_extended(width, height, &mut fonts).unwrap();
        if !runtime.needs_frame() {
            return count;
        }
    }
    panic!("menu still needs frames after layout settled");
}

fn get<'a>(runtime: &'a Runtime<Fixture>, id: &str) -> &'a Node {
    runtime.dom().get(runtime.dom().by_id(id).unwrap()).unwrap()
}

fn bounds(runtime: &Runtime<Fixture>, id: &str) -> Rect {
    runtime.computed().unwrap().nodes[runtime.dom().by_id(id).unwrap().index()].bounds
}

fn right(bounds: Rect) -> f32 {
    bounds.x + bounds.width
}

fn bottom(bounds: Rect) -> f32 {
    bounds.y + bounds.height
}

fn key(runtime: &mut Runtime<Fixture>, key: EditKey) {
    assert!(runtime
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false
        })
        .unwrap());
}

fn open(runtime: &mut Runtime<Fixture>, width: f32, height: f32) {
    settle(runtime, width, height);
    assert!(runtime.activate("trigger").unwrap());
    settle(runtime, width, height);
}

#[test]
fn grouped_commands_use_two_token_palettes_and_one_keyboard_scope() {
    for (rtl, palette) in [
        (false, VerticalMenuPalette::Standard),
        (true, VerticalMenuPalette::Vibrant),
    ] {
        let mut runtime = Runtime::new(Fixture {
            rtl,
            palette,
            ..Fixture::default()
        })
        .unwrap();
        open(&mut runtime, 720., 640.);
        let group = bounds(&runtime, "documents");
        assert_eq!(bounds(&runtime, "other").y - bottom(group), 2.);
        assert_eq!(get(&runtime, "documents").name(), "文件");
        assert_eq!(get(&runtime, "documents-header").text_value(), Some("文件"));
        assert_eq!(get(&runtime, "vertical").role(), Role::Menu);
        assert_eq!(get(&runtime, "vertical").name(), "報告操作");
        assert_eq!(get(&runtime, "trigger").expanded_state(), Some(true));
        assert_eq!(
            get(&runtime, "documents").style().corner_radii(),
            Corners::new(16., 16., 8., 8.)
        );
        assert_eq!(
            get(&runtime, "other").style().corner_radii(),
            Corners::new(8., 8., 16., 16.)
        );
        assert_eq!(
            get(&runtime, "vertical").style().background,
            Color::TRANSPARENT
        );
        let theme = runtime.app().theme();
        let (surface, ink, icon) = if rtl {
            (
                theme.colors.tertiary_container,
                theme.colors.on_tertiary_container,
                theme.colors.on_tertiary_container,
            )
        } else {
            (
                theme.colors.surface_container_low,
                theme.colors.on_surface,
                theme.colors.on_surface_variant,
            )
        };
        assert_eq!(get(&runtime, "documents").style().background, surface);
        assert_eq!(get(&runtime, "save-label").style().foreground, ink);
        let target = bounds(&runtime, "save");
        let face = bounds(&runtime, "save-face");
        let leading = bounds(&runtime, "save-leading");
        let trailing = bounds(&runtime, "save-trailing");
        assert_eq!(
            (target.height, face.height, face.y - target.y),
            (48., 44., 2.)
        );
        assert_eq!((leading.width, leading.height), (20., 20.));
        let (left, right_icon) = if rtl {
            (trailing, leading)
        } else {
            (leading, trailing)
        };
        assert_eq!(face.x - bounds(&runtime, "documents").x, 4.);
        assert_eq!(left.x - face.x, 12.);
        assert_eq!(right(face) - right(right_icon), 12.);
        let mut fonts = TextSystem::default();
        let paint = runtime.render_extended(720., 640., &mut fonts).unwrap();
        assert!(paint
            .ops()
            .iter()
            .any(|op| matches!(op, ExtendedPaintOp::FillPath(path)
            if path.color() == icon && path.rect().intersect(leading) == path.rect())));
        assert!(runtime.dom().by_id("empty").is_none());
        assert!(runtime.dom().by_id("vertical-scroll-thumb").is_none());

        assert_eq!(runtime.focused(), Some("disabled"));
        runtime.dispatch(Event::Activate).unwrap();
        assert!(runtime.app().chosen.is_empty());
        key(&mut runtime, EditKey::Down);
        assert_eq!(runtime.focused(), Some("save"));
        key(&mut runtime, EditKey::Down);
        assert_eq!(runtime.focused(), Some("archive"));
        runtime.dispatch(Event::Activate).unwrap();
        settle(&mut runtime, 720., 640.);
        assert_eq!(runtime.app().chosen, vec!["archive"]);
        assert_eq!(runtime.focused(), Some("trigger"));
        assert!(runtime.dom().by_id("vertical").is_none());

        open(&mut runtime, 720., 640.);
        let target = bounds(&runtime, "save");
        let x = target.x + target.width / 2.;
        let y = target.y + target.height / 2.;
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        assert_eq!(runtime.focused(), Some("save"));
        runtime.dispatch(Event::PointerUp { x, y }).unwrap();
        render_until_idle(&mut runtime, 720., 640.);
        assert_eq!(runtime.app().chosen, vec!["archive", "save"]);
        assert_eq!(runtime.focused(), Some("trigger"));
        assert!(runtime.dom().by_id("vertical").is_none());
    }
}

#[test]
fn disabled_click_stays_in_a_separated_menu_and_outside_click_dismisses() {
    let mut runtime = Runtime::new(Fixture::default()).unwrap();
    open(&mut runtime, 720., 640.);

    let panel = bounds(&runtime, "vertical");
    let group = bounds(&runtime, "documents");
    let gap = bounds(&runtime, "other").y - bottom(group);
    let row = bounds(&runtime, "disabled");
    let (x, y) = (row.x + row.width / 2., row.y + row.height / 2.);
    assert_eq!(gap, 2.);
    assert_eq!(
        get(&runtime, "vertical").style().background,
        Color::TRANSPARENT
    );
    assert!(!get(&runtime, "vertical").style().clip);
    assert_eq!(get(&runtime, "documents").style().background.3, 255);
    assert!(panel.contains(x, y) && group.contains(x, y));
    assert!(get(&runtime, "disabled").is_disabled());
    assert_eq!(runtime.focused(), Some("disabled"));

    let click = |runtime: &mut Runtime<Fixture>, x, y| {
        runtime.dispatch(Event::PointerDown { x, y }).unwrap();
        runtime.dispatch(Event::PointerUp { x, y }).unwrap();
    };
    click(&mut runtime, x, y);
    assert!(runtime.app().open, "a disabled row is inside the popup");
    assert!(runtime.app().chosen.is_empty());
    assert_eq!(runtime.focused(), Some("disabled"));

    assert!(!panel.contains(700., 620.));
    click(&mut runtime, 700., 620.);
    assert!(!runtime.app().open);
    assert!(runtime.app().chosen.is_empty());
    assert_eq!(runtime.focused(), Some("trigger"));

    open(&mut runtime, 720., 640.);
    let group = bounds(&runtime, "documents");
    let next = bounds(&runtime, "other");
    let gap_y = (bottom(group) + next.y) / 2.;
    assert!(bounds(&runtime, "vertical").contains(x, gap_y));
    assert!(!group.contains(x, gap_y) && !next.contains(x, gap_y));
    click(&mut runtime, x, gap_y);
    assert!(!runtime.app().open);
    assert!(runtime.app().chosen.is_empty());
    assert_eq!(runtime.focused(), Some("trigger"));
}

#[test]
fn overflow_has_real_mirrored_thumb_and_retains_group_and_focus_on_resize() {
    for rtl in [false, true] {
        let mut runtime = Runtime::new(Fixture {
            rtl,
            large: true,
            many: true,
            ..Fixture::default()
        })
        .unwrap();
        open(&mut runtime, 320., 270.);
        let viewport = bounds(&runtime, "vertical-viewport");
        let group = bounds(&runtime, "documents");
        assert_eq!(bounds(&runtime, "other").y, bottom(group));
        assert!(bounds(&runtime, "vertical-content").height > viewport.height);
        assert!(bounds(&runtime, "report-label").height >= 48.);
        let start = bounds(&runtime, "vertical-scroll-thumb");
        assert_eq!((start.width, start.y - viewport.y), (4., 4.));
        assert_eq!(
            if rtl {
                start.x - viewport.x
            } else {
                right(viewport) - right(start)
            },
            2.
        );
        assert!(!get(&runtime, "vertical-scroll-thumb").is_focusable());
        runtime
            .dispatch(Event::Scroll {
                x: viewport.x + viewport.width / 2.,
                y: viewport.y + viewport.height / 2.,
                delta_x: 0.,
                delta_y: 38.,
            })
            .unwrap();
        assert!(render_until_idle(&mut runtime, 320., 270.) > 1);
        let wheel = bounds(&runtime, "vertical-scroll-thumb");
        assert!(
            runtime
                .scroll_metrics("vertical-viewport")
                .unwrap()
                .offset
                .1
                > 0.
        );
        assert!(wheel.y > start.y);
        assert_eq!(runtime.focused(), Some("disabled"));
        let viewport_id = runtime.dom().by_id("vertical-viewport").unwrap();
        let page_down = runtime
            .accessibility_frame()
            .unwrap()
            .scroll_page_target(viewport_id, AccessibilityScrollDirection::Down)
            .unwrap();
        assert_eq!(
            runtime.accessibility_scroll_page(&page_down).unwrap(),
            AccessibilityScrollResult::Scheduled
        );
        assert!(render_until_idle(&mut runtime, 320., 270.) > 1);
        let page = bounds(&runtime, "vertical-scroll-thumb");
        assert!(page.y > wheel.y);
        assert_eq!(runtime.focused(), Some("disabled"));

        let tail_unrevealed = bounds(&runtime, "last");
        key(&mut runtime, EditKey::End);
        assert!(render_until_idle(&mut runtime, 320., 270.) > 1);
        assert_eq!(runtime.focused(), Some("last"));
        let tail_revealed = bounds(&runtime, "last");
        let end = bounds(&runtime, "vertical-scroll-thumb");
        assert!(tail_revealed.y < tail_unrevealed.y);
        assert!(bottom(tail_revealed) <= bottom(viewport));
        assert!(end.y > page.y);
        assert!(bottom(end) <= bottom(viewport) - 3.5);
        assert!(render_until_idle(&mut runtime, 720., 900.) > 1);
        let anchor = runtime.app().measurement.anchor().unwrap();
        assert_eq!(anchor.viewport, Rect::new(0., 0., 720., 900.));
        assert_eq!(anchor.trigger, bounds(&runtime, "trigger"));
        assert!(bounds(&runtime, "vertical").height > viewport.height);
        assert_eq!(runtime.focused(), Some("last"));
        assert!(runtime.dom().by_id("vertical-scroll-thumb").is_none());
        assert_eq!(
            bounds(&runtime, "other").y - bottom(bounds(&runtime, "documents")),
            2.
        );
        assert_eq!(
            bounds(&runtime, "vertical-content").y,
            bounds(&runtime, "vertical-viewport").y,
            "Fitted groups must clear the old scroll offset"
        );
        assert_eq!(get(&runtime, "other").name(), "其他動作");
    }
}

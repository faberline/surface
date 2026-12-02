use surface::{Color, ExtendedPaintOp, Node, PaintOp, Role, Style};
use surface_app::{
    AnimationFrame, AnimationUpdate, Application, DisplayContrast, EditKey, Event, Runtime,
    SystemColorPair, SystemContrastColors, View,
};
use surface_material::{
    shape::LayoutDirection, CommandMenuEntry, CommandMenuItem, CommandMenuMeasurement,
    CommandMenuOptions, CommandMenuRow, CommandMenuSubmenu, CommandMenuWithSubmenusOptions, Theme,
};
use surface_wgpu::TextSystem;

#[derive(Clone, Copy)]
enum Msg {
    Open,
    Dismiss,
    OpenChild,
    CloseChild,
    Pick,
}
struct Fixture {
    open: bool,
    child: bool,
    submenus: bool,
    contrast: DisplayContrast,
    main: CommandMenuMeasurement,
    sub: CommandMenuMeasurement,
}
impl Application for Fixture {
    type Message = Msg;
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Open => self.open = true,
            Msg::Dismiss => {
                self.open = false;
                self.child = false
            }
            Msg::OpenChild => self.child = true,
            Msg::CloseChild => self.child = false,
            Msg::Pick => {}
        }
    }
    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let a = self.main.advance("menu", "trigger", &frame);
        let b = self.sub.advance("child", "parent", &frame);
        AnimationUpdate {
            rebuild: a.rebuild || b.rebuild,
            request_next: a.request_next || b.request_next,
        }
    }
    fn view(&self) -> View<Msg> {
        let theme = Theme::light();
        let item = |id, disabled| {
            CommandMenuEntry::Item(CommandMenuItem {
                id,
                label: id,
                leading_icon: None,
                trailing_icon: None,
                disabled,
                on_press: Msg::Pick,
            })
        };
        let options = CommandMenuOptions {
            id: "menu",
            label: "Menu",
            trigger_id: "trigger",
            open: self.open,
            direction: LayoutDirection::LeftToRight,
            preferred_width: 220.,
            restore_focus_to: None,
        };
        let trigger = theme.button("trigger", "Open", Msg::Open);
        let menu = if self.submenus {
            theme.command_menu_with_submenus_and_display_contrast(
                CommandMenuWithSubmenusOptions {
                    menu: options,
                    active_submenu: self.child.then_some("parent"),
                },
                self.contrast,
                trigger,
                [
                    CommandMenuRow::Entry(item("enabled", false)),
                    CommandMenuRow::Submenu(CommandMenuSubmenu {
                        id: "parent",
                        panel_id: "child",
                        label: "Child",
                        leading_icon: None,
                        preferred_width: 160.,
                        entries: vec![item("child-enabled", false), item("child-disabled", true)],
                        measurement: &self.sub,
                        on_open: Msg::OpenChild,
                        on_close: Msg::CloseChild,
                    }),
                ],
                Msg::Dismiss,
                &self.main,
            )
        } else {
            theme.command_menu_with_display_contrast(
                options,
                self.contrast,
                trigger,
                [
                    item("enabled", false),
                    item("disabled", true),
                    CommandMenuEntry::Separator { id: "separator" },
                ],
                Msg::Dismiss,
                &self.main,
            )
        };
        View::new(Node::new(Role::Window, "Window").styled(Style::column().padding(20.)))
            .children([menu])
    }
}
fn settle(rt: &mut Runtime<Fixture>) {
    let mut fonts = TextSystem::default();
    for _ in 0..12 {
        rt.render_extended(720., 760., &mut fonts).unwrap();
        if !rt.needs_frame() {
            return;
        }
    }
    panic!("did not settle")
}
fn node<'a>(rt: &'a Runtime<Fixture>, id: &str) -> &'a Node {
    rt.dom().get(rt.dom().by_id(id).unwrap()).unwrap()
}
fn colors(gray: bool) -> SystemContrastColors {
    let pair = |n| SystemColorPair {
        background: Color::rgb(n, 0, 0),
        foreground: Color::rgb(0, n, 0),
    };
    let colors = SystemContrastColors::new(pair(20), pair(40), pair(60));
    if gray {
        colors.with_disabled_text(Color::rgb(0, 0, 80))
    } else {
        colors
    }
}
fn open(submenus: bool, contrast: DisplayContrast) -> Runtime<Fixture> {
    let mut rt = Runtime::new(Fixture {
        open: false,
        child: false,
        submenus,
        contrast,
        main: Default::default(),
        sub: Default::default(),
    })
    .unwrap();
    settle(&mut rt);
    assert!(rt.activate("trigger").unwrap());
    settle(&mut rt);
    rt
}
#[test]
fn flat_forced_colors_preserve_disabled_and_visible_boundary_and_focus() {
    for gray in [false, true] {
        let c = colors(gray);
        let mut rt = open(false, DisplayContrast::Forced(c));
        assert_eq!(node(&rt, "menu").style().background, c.canvas.background);
        assert_eq!(node(&rt, "menu").style().border_color, c.canvas.foreground);
        assert_eq!(
            node(&rt, "separator").style().background,
            c.canvas.foreground
        );
        assert_eq!(
            node(&rt, "enabled-label").style().foreground,
            c.canvas.foreground
        );
        let Color(r, g, b, _) = c.canvas.foreground;
        assert_eq!(
            node(&rt, "disabled-label").style().foreground,
            c.disabled_text.unwrap_or(Color(r, g, b, 97))
        );
        assert!(node(&rt, "disabled").is_disabled());
        assert_eq!(node(&rt, "separator").role(), Role::Separator);
        let frame = rt.accessibility_frame().unwrap();
        assert!(frame
            .focus_target(rt.dom().by_id("disabled").unwrap())
            .is_some());
        assert!(frame
            .activation_target(rt.dom().by_id("disabled").unwrap())
            .is_none());
        let bounds =
            rt.computed().unwrap().nodes[rt.dom().by_id("enabled").unwrap().index()].bounds;
        let mut fonts = TextSystem::default();
        let paint = rt.render_extended(720., 760., &mut fonts).unwrap();
        assert!(paint.ops().iter().any(|op| matches!(op, ExtendedPaintOp::Legacy(PaintOp::Stroke { rect, color, .. } | PaintOp::ShapeStroke { rect, color, .. }) if *color == c.canvas.foreground && rect.intersect(bounds) == bounds)));
    }
}
#[test]
fn child_uses_same_forced_palette_and_existing_navigation() {
    let c = colors(true);
    let mut rt = open(true, DisplayContrast::Forced(c));
    rt.dispatch(Event::Edit {
        key: EditKey::Down,
        extend: false,
        by_word: false,
    })
    .unwrap();
    rt.dispatch(Event::Edit {
        key: EditKey::Right,
        extend: false,
        by_word: false,
    })
    .unwrap();
    settle(&mut rt);
    assert_eq!(rt.focused(), Some("child-enabled"));
    for id in ["menu", "child"] {
        assert_eq!(node(&rt, id).style().background, c.canvas.background);
        assert_eq!(node(&rt, id).style().border_color, c.canvas.foreground);
    }
    assert_eq!(
        node(&rt, "child-disabled-label").style().foreground,
        c.disabled_text.unwrap()
    );
    assert!(node(&rt, "child-disabled").is_disabled());
    rt.dispatch(Event::Cancel).unwrap();
    settle(&mut rt);
    assert!(rt.app().open);
    assert!(!rt.app().child);
    assert_eq!(rt.focused(), Some("parent"));
}

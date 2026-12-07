use surface::{Color, ExtendedPaintOp, Node, Role, Style};
use surface_app::{AnimationFrame, AnimationUpdate, Application, EditKey, Event, Runtime, View};
use surface_material::{
    shape::LayoutDirection, CommandMenuItem, CommandMenuMeasurement, CommandMenuOptions,
    MenuPopupMotion, Theme, VerticalDetailMenuAppearance, VerticalMenuDetailGroup,
    VerticalMenuDetailItem, VerticalMenuSelection, VerticalMenuSubmenu,
    VerticalMenuSubmenusOptions,
};
use surface_wgpu::TextSystem;

#[derive(Clone, Copy)]
enum Msg {
    Show,
    Dismiss,
    OpenChild,
    CloseChild,
    Pick,
}
struct Fixture {
    open: bool,
    child: bool,
    rtl: bool,
    main: CommandMenuMeasurement,
    sub: CommandMenuMeasurement,
    opens: usize,
    picks: usize,
    first_row: bool,
    child_motion: Option<MenuPopupMotion>,
}
impl Application for Fixture {
    type Message = Msg;
    fn update(&mut self, message: Msg) {
        match message {
            Msg::Show => self.open = true,
            Msg::Dismiss => {
                self.open = false;
                self.child = false;
            }
            Msg::OpenChild => {
                self.child = true;
                self.opens += 1;
            }
            Msg::CloseChild => self.child = false,
            Msg::Pick => self.picks += 1,
        }
    }
    fn animation_frame(&mut self, frame: AnimationFrame<'_>) -> AnimationUpdate {
        let a = self.main.advance("menu", "trigger", &frame);
        let b = self.sub.advance("child", "parent", &frame);
        let motion = self
            .child_motion
            .as_mut()
            .map(|track| track.advance(&frame, self.open && self.child));
        AnimationUpdate {
            rebuild: a.rebuild || b.rebuild || motion.is_some_and(|update| update.rebuild),
            request_next: a.request_next
                || b.request_next
                || motion.is_some_and(|update| update.request_next),
        }
    }
    fn view(&self) -> View<Msg> {
        let theme = Theme::light();
        let item = |id| VerticalMenuDetailItem {
            item: CommandMenuItem {
                id,
                label: id,
                leading_icon: None,
                trailing_icon: None,
                disabled: false,
                on_press: Msg::Pick,
            },
            description: None,
            trailing: None,
        };
        let group = |id, row| VerticalMenuDetailGroup {
            id,
            label: None,
            mode: VerticalMenuSelection::Commands,
            items: vec![item(row)],
        };
        let view = theme.vertical_detail_menu_with_submenus(
            VerticalMenuSubmenusOptions {
                menu: CommandMenuOptions {
                    id: "menu",
                    label: "Menu",
                    trigger_id: "trigger",
                    open: self.open,
                    direction: if self.rtl {
                        LayoutDirection::RightToLeft
                    } else {
                        LayoutDirection::LeftToRight
                    },
                    preferred_width: 220.,
                    restore_focus_to: None,
                },
                appearance: VerticalDetailMenuAppearance::default(),
                active_submenu: self.child.then_some("parent"),
                submenus: vec![VerticalMenuSubmenu {
                    id: "parent",
                    panel_id: "child",
                    label: "Child",
                    preferred_width: 180.,
                    groups: vec![group("child-group", "child-row")],
                    measurement: &self.sub,
                    motion: self.child_motion.as_ref(),
                    on_open: Msg::OpenChild,
                    on_close: Msg::CloseChild,
                }],
                motion: None,
            },
            theme.button("trigger", "Open", Msg::Show),
            [VerticalMenuDetailGroup {
                id: "parent-group",
                label: None,
                mode: VerticalMenuSelection::Commands,
                items: if self.first_row {
                    vec![item("first"), item("parent")]
                } else {
                    vec![item("parent")]
                },
            }],
            Msg::Dismiss,
            &self.main,
        );
        View::new(Node::new(Role::Window, "Window").styled(Style::column().padding(20.)))
            .children([view])
    }
}
fn render(rt: &mut Runtime<Fixture>) {
    let mut fonts = TextSystem::default();
    for _ in 0..12 {
        rt.render_extended(720., 760., &mut fonts).unwrap();
        if !rt.needs_frame() {
            return;
        }
    }
    panic!("did not settle")
}
fn key(rt: &mut Runtime<Fixture>, key: EditKey) {
    assert!(rt
        .dispatch(Event::Edit {
            key,
            extend: false,
            by_word: false
        })
        .unwrap());
}
#[test]
fn arrows_and_escape_restore_focus_and_active_parent_in_both_directions() {
    for rtl in [false, true] {
        let mut rt = Runtime::new(Fixture {
            open: false,
            child: false,
            rtl,
            main: Default::default(),
            sub: Default::default(),
            opens: 0,
            picks: 0,
            first_row: false,
            child_motion: None,
        })
        .unwrap();
        render(&mut rt);
        assert!(rt.activate("trigger").unwrap());
        render(&mut rt);
        assert_eq!(rt.focused(), Some("parent"));
        key(&mut rt, if rtl { EditKey::Left } else { EditKey::Right });
        render(&mut rt);
        assert_eq!(rt.app().opens, 1);
        assert_eq!(rt.focused(), Some("child-row"));
        let parent = rt.dom().get(rt.dom().by_id("parent").unwrap()).unwrap();
        assert_eq!(parent.expanded_state(), Some(true));
        let active = rt
            .dom()
            .get(rt.dom().by_id("parent-face").unwrap())
            .unwrap()
            .style()
            .background;
        let colors = Theme::light().colors;
        let base = colors.surface_container_low;
        let ink = colors.on_surface;
        let channel =
            |base: u8, ink: u8| (f32::from(base) * 0.92 + f32::from(ink) * 0.08).round() as u8;
        assert_eq!(
            active,
            Color::rgb(
                channel(base.0, ink.0),
                channel(base.1, ink.1),
                channel(base.2, ink.2)
            )
        );
        key(&mut rt, if rtl { EditKey::Right } else { EditKey::Left });
        render(&mut rt);
        assert_eq!(rt.focused(), Some("parent"));
        assert!(rt.dom().by_id("child").is_none());
        let parent = rt.dom().get(rt.dom().by_id("parent").unwrap()).unwrap();
        assert_eq!(parent.expanded_state(), Some(false));
        assert_eq!(
            rt.dom()
                .get(rt.dom().by_id("parent-face").unwrap())
                .unwrap()
                .style()
                .background,
            Color::TRANSPARENT
        );
        key(&mut rt, if rtl { EditKey::Left } else { EditKey::Right });
        render(&mut rt);
        assert!(rt.dispatch(Event::Cancel).unwrap());
        render(&mut rt);
        assert!(rt.app().open);
        assert!(!rt.app().child);
        assert_eq!(rt.focused(), Some("parent"));
    }
}

#[test]
fn pointer_and_accessible_activation_open_once_and_outside_closes_all() {
    let mut rt = Runtime::new(Fixture {
        open: false,
        child: false,
        rtl: false,
        main: Default::default(),
        sub: Default::default(),
        opens: 0,
        picks: 0,
        first_row: false,
        child_motion: None,
    })
    .unwrap();
    render(&mut rt);
    assert!(rt.activate("trigger").unwrap());
    render(&mut rt);
    let parent = rt.computed().unwrap().nodes[rt.dom().by_id("parent").unwrap().index()].bounds;
    let (x, y) = (parent.x + parent.width / 2., parent.y + parent.height / 2.);
    rt.dispatch(Event::PointerDown { x, y }).unwrap();
    rt.dispatch(Event::PointerUp { x, y }).unwrap();
    render(&mut rt);
    assert_eq!(rt.app().opens, 1);
    assert_eq!(rt.focused(), Some("child-row"));
    let parent_panel = rt.dom().by_id("menu").unwrap();
    let child_panel = rt.dom().by_id("child").unwrap();
    assert_ne!(
        rt.dom().get(child_panel).unwrap().parent(),
        Some(parent_panel)
    );
    rt.dispatch(Event::PointerDown { x: 700., y: 740. })
        .unwrap();
    rt.dispatch(Event::PointerUp { x: 700., y: 740. }).unwrap();
    render(&mut rt);
    assert!(!rt.app().open);
    assert!(!rt.app().child);
    assert!(rt.activate("trigger").unwrap());
    render(&mut rt);
    let target = rt
        .accessibility_frame()
        .unwrap()
        .activation_target(rt.dom().by_id("parent").unwrap())
        .unwrap();
    rt.accessibility_activate(&target).unwrap();
    render(&mut rt);
    assert_eq!(rt.app().opens, 2);
    assert_eq!(rt.focused(), Some("child-row"));
    rt.dispatch(Event::FocusNext { reverse: false }).unwrap();
    render(&mut rt);
    assert!(!rt.app().open);
    assert!(!rt.app().child);
}

#[test]
fn escape_returns_to_nonfirst_parent_while_child_exit_is_inert() {
    let mut rt = Runtime::new(Fixture {
        open: false,
        child: false,
        rtl: false,
        main: Default::default(),
        sub: Default::default(),
        opens: 0,
        picks: 0,
        first_row: true,
        child_motion: Some(MenuPopupMotion::new(false)),
    })
    .unwrap();
    let mut fonts = TextSystem::default();
    rt.set_time(0.);
    render(&mut rt);
    assert!(rt.activate("trigger").unwrap());
    render(&mut rt);
    assert_eq!(rt.focused(), Some("first"));
    key(&mut rt, EditKey::Down);
    assert_eq!(rt.focused(), Some("parent"));
    key(&mut rt, EditKey::Right);
    rt.render_extended(720., 760., &mut fonts).unwrap();
    rt.set_time(100.);
    rt.render_extended(720., 760., &mut fonts).unwrap();
    assert_eq!(rt.focused(), Some("child-row"));
    assert!(rt.app().child_motion.as_ref().unwrap().progress() > 0.);
    assert!(rt.dispatch(Event::Cancel).unwrap());
    assert_eq!(rt.focused(), Some("parent"));
    rt.render_extended(720., 760., &mut fonts).unwrap();
    let child = rt.dom().by_id("child").expect("exiting panel is retained");
    let row = rt
        .dom()
        .by_id("child-row")
        .expect("exiting row is retained");
    let frame = rt.accessibility_frame().unwrap();
    assert!(frame.node(child).is_none());
    assert!(frame.node(row).is_none());
    assert!(frame.activation_target(row).is_none());
    assert!(rt.activate("child-row").is_err());
    assert_eq!(rt.app().picks, 0);
    assert_eq!(rt.focused(), Some("parent"));
    rt.set_time(150.);
    let paint = rt.render_extended(720., 760., &mut fonts).unwrap();
    assert!(rt.dom().by_id("child").is_some());
    assert!(paint.ops().iter().any(|op| matches!(op,
        ExtendedPaintOp::BeginTransformGroup { transform } if transform.opacity > 0. && transform.opacity < 1.
    )), "retained child still paints during exit");
    for time in (200..=2200).step_by(100) {
        rt.set_time(time as f64);
        rt.render_extended(720., 760., &mut fonts).unwrap();
        if rt.dom().by_id("child").is_none() {
            break;
        }
    }
    assert!(rt.dom().by_id("child").is_none());
    assert_eq!(rt.focused(), Some("parent"));
}

//! Tests for `View::on_pointer_input` and `Runtime::dispatch_pointer_input`.
use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, Modifiers, PointDrag, PointDragSession, PointerButton, PointerInput, PointerPhase,
    PointerPoint, Runtime, View,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        (text.len() as f32 * size * 0.5, size * 1.25)
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Raw(PointerInput),
    Drag(PointDrag),
    Pressed,
    Context(PointerPoint),
    RemoveTerminal,
    OpenModal,
}

struct App {
    accept_raw: bool,
    accept_secondary: bool,
    show_terminal: bool,
    modal_open: bool,
    drag_session: PointDragSession,
    log: Vec<Msg>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            accept_raw: true,
            accept_secondary: true,
            show_terminal: true,
            modal_open: false,
            drag_session: PointDragSession::new(),
            log: Vec::new(),
        }
    }
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, message: Msg) {
        match message {
            Msg::RemoveTerminal => self.show_terminal = false,
            Msg::OpenModal => self.modal_open = true,
            other => self.log.push(other),
        }
    }

    fn view(&self) -> View<Msg> {
        let accept_raw = self.accept_raw;
        let accept_secondary = self.accept_secondary;
        let mut children = Vec::new();
        if self.show_terminal {
            let term = View::new(
                Node::new(Role::Group, "Terminal")
                    .id("term")
                    .tab_index(0)
                    .styled(
                        Style::column()
                            .width(Length::Px(200.))
                            .height(Length::Px(100.)),
                    ),
            )
            .on_pointer_input(move |input| {
                if !accept_raw {
                    return None;
                }
                if !accept_secondary && input.button == Some(PointerButton::Secondary) {
                    return None;
                }
                Some(Msg::Raw(input))
            })
            .on_point_drag_with_bounds(self.drag_session.clone(), |drag, _| Some(Msg::Drag(drag)))
            .on_context_menu(Msg::Context)
            .on_press(Msg::Pressed);
            children.push(term);
        }
        if self.modal_open {
            children.push(
                View::new(
                    Node::new(Role::Dialog, "Modal").id("modal").styled(
                        Style::column()
                            .width(Length::Px(100.))
                            .height(Length::Px(50.)),
                    ),
                )
                .modal(Msg::Pressed),
            );
        }
        View::new(Node::new(Role::Window, "App").styled(Style::column().padding(10.)))
            .children(children)
    }
}

fn input(
    phase: PointerPhase,
    button: Option<PointerButton>,
    position: (f32, f32),
    modifiers: Modifiers,
    click_count: u8,
) -> PointerInput {
    PointerInput {
        phase,
        button,
        position,
        bounds: Rect::default(),
        modifiers,
        click_count,
    }
}

#[test]
fn raw_pointer_bypasses_slop_and_preserves_bounds_modifiers_and_click_count() {
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 300., &mut Metrics).unwrap();

    let mods = Modifiers {
        meta: true,
        shift: true,
        alt: false,
        control: false,
    };
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (30., 40.),
            mods,
            2,
        ))
        .unwrap());
    // 1px move (far below the 6px PointDrag slop) is delivered immediately,
    // even before another render!
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Move,
            Some(PointerButton::Primary),
            (31., 40.),
            mods,
            0,
        ))
        .unwrap());
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (31., 41.),
            mods,
            0,
        ))
        .unwrap());

    let expected_bounds = Rect::new(10., 10., 200., 100.);
    assert_eq!(rt.app().log.len(), 3);
    assert_eq!(
        rt.app().log[0],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Down,
            button: Some(PointerButton::Primary),
            position: (30., 40.),
            bounds: expected_bounds,
            modifiers: mods,
            click_count: 2,
        })
    );
    assert_eq!(
        rt.app().log[1],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Move,
            button: Some(PointerButton::Primary),
            position: (31., 40.),
            bounds: expected_bounds,
            modifiers: mods,
            click_count: 0,
        })
    );
    assert_eq!(
        rt.app().log[2],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Up,
            button: Some(PointerButton::Primary),
            position: (31., 41.),
            bounds: expected_bounds,
            modifiers: mods,
            click_count: 0,
        })
    );
    // Focus moved to the focusable terminal on primary press.
    assert_eq!(rt.focused(), Some("term"));
}

#[test]
fn middle_secondary_and_other_buttons_deliver_press_drag_and_release() {
    let mut rt = Runtime::new(App::default()).unwrap();

    for button in [
        PointerButton::Middle,
        PointerButton::Secondary,
        PointerButton::Other(5),
    ] {
        rt.render(400., 300., &mut Metrics).unwrap();
        let alt = Modifiers {
            alt: true,
            ..Modifiers::default()
        };
        assert!(rt
            .dispatch_pointer_input(input(PointerPhase::Down, Some(button), (50., 50.), alt, 3,))
            .unwrap());
        assert!(rt
            .dispatch_pointer_input(input(
                PointerPhase::Move,
                Some(button),
                (250., 250.),
                alt,
                0,
            ))
            .unwrap());
        assert!(rt
            .dispatch_pointer_input(input(PointerPhase::Up, Some(button), (250., 250.), alt, 0,))
            .unwrap());
    }

    assert_eq!(rt.app().log.len(), 9);
    // Non-primary clicks never steal focus.
    assert_eq!(rt.focused(), None);
    // Middle/Secondary/Other releases were all delivered, even outside bounds.
    assert!(matches!(
        rt.app().log[2],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Up,
            button: Some(PointerButton::Middle),
            position: (250., 250.),
            ..
        })
    ));
    assert!(matches!(
        rt.app().log[5],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Up,
            button: Some(PointerButton::Secondary),
            ..
        })
    ));
    assert!(matches!(
        rt.app().log[8],
        Msg::Raw(PointerInput {
            phase: PointerPhase::Up,
            button: Some(PointerButton::Other(5)),
            ..
        })
    ));
}

#[test]
fn returning_none_lets_point_drag_and_context_menu_proceed() {
    let mut rt = Runtime::new(App {
        accept_raw: false,
        ..App::default()
    })
    .unwrap();
    rt.render(400., 300., &mut Metrics).unwrap();

    // Primary tap falls through to PointDrag::Tap.
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (30., 30.),
            Modifiers::default(),
            1,
        ))
        .unwrap());
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (30., 30.),
            Modifiers::default(),
            0,
        ))
        .unwrap());

    // Secondary down falls through to on_context_menu.
    rt.render(400., 300., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Secondary),
            (40., 45.),
            Modifiers::default(),
            1,
        ))
        .unwrap());

    assert_eq!(
        rt.app().log,
        vec![
            Msg::Drag(PointDrag::Tap {
                origin: (30., 30.),
                position: (30., 30.),
            }),
            Msg::Context(PointerPoint { x: 40., y: 45. }),
        ]
    );
}

#[test]
fn declining_only_secondary_lets_context_menu_open_while_primary_stays_raw() {
    let mut rt = Runtime::new(App {
        accept_raw: true,
        accept_secondary: false,
        ..App::default()
    })
    .unwrap();
    rt.render(400., 300., &mut Metrics).unwrap();

    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Secondary),
            (40., 45.),
            Modifiers::default(),
            1,
        ))
        .unwrap());
    assert_eq!(
        rt.app().log,
        vec![Msg::Context(PointerPoint { x: 40., y: 45. })]
    );
}

#[test]
fn cancel_pointer_and_modal_interruption_send_raw_cancel() {
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 300., &mut Metrics).unwrap();

    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (30., 30.),
            Modifiers::default(),
            1,
        ))
        .unwrap());
    assert!(rt.cancel_pointer().unwrap());
    assert!(matches!(
        rt.app().log.last(),
        Some(Msg::Raw(PointerInput {
            phase: PointerPhase::Cancel,
            button: Some(PointerButton::Primary),
            ..
        }))
    ));

    // Re-capture and interrupt with a modal opening.
    rt.render(400., 300., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (30., 30.),
            Modifiers::default(),
            1,
        ))
        .unwrap());
    rt.apply(Msg::OpenModal).unwrap();
    assert!(matches!(
        rt.app().log.last(),
        Some(Msg::Raw(PointerInput {
            phase: PointerPhase::Cancel,
            button: Some(PointerButton::Primary),
            ..
        }))
    ));
}

#[test]
fn removing_captured_node_sends_raw_cancel() {
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 300., &mut Metrics).unwrap();

    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (30., 30.),
            Modifiers::default(),
            1,
        ))
        .unwrap());
    rt.apply(Msg::RemoveTerminal).unwrap();
    assert!(matches!(
        rt.app().log.last(),
        Some(Msg::Raw(PointerInput {
            phase: PointerPhase::Cancel,
            button: Some(PointerButton::Primary),
            ..
        }))
    ));
}

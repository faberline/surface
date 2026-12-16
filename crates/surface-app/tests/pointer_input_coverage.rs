//! Targeted coverage tests for `crates/surface-app/src/pointer_input.rs`.

use surface::{Length, Node, Rect, Role, Style, TextMeasurer};
use surface_app::{
    Application, Event, ImeEvent, Modifiers, PointDrag, PointDragSession, PointerButton,
    PointerInput, PointerPhase, Runtime, TextOptions, View,
};

struct Metrics;

impl TextMeasurer for Metrics {
    fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
        ((text.len() as f32 * size * 0.5).max(1.), size * 1.25)
    }
}

fn input(phase: PointerPhase, button: Option<PointerButton>, position: (f32, f32)) -> PointerInput {
    PointerInput {
        phase,
        button,
        position,
        bounds: Rect::default(),
        modifiers: Modifiers::default(),
        click_count: u8::from(phase == PointerPhase::Down),
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Raw(&'static str, PointerPhase, Option<PointerButton>),
    Drag(PointDrag),
    Pressed,
    TextChanged(String),
    ChangeRole,
    DisableNode,
    Noop,
}

struct App {
    accept_down: bool,
    accept_move: bool,
    accept_up: bool,
    accept_child_down: bool,
    include_unnamed: bool,
    protect_composition: bool,
    change_role: bool,
    disable_node: bool,
    text: String,
    drag_session: PointDragSession,
    log: Vec<Msg>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            accept_down: true,
            accept_move: true,
            accept_up: true,
            accept_child_down: false,
            include_unnamed: false,
            protect_composition: false,
            change_role: false,
            disable_node: false,
            text: String::from("hello"),
            drag_session: PointDragSession::new(),
            log: Vec::new(),
        }
    }
}

impl Application for App {
    type Message = Msg;

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::TextChanged(t) => self.text = t,
            Msg::ChangeRole => self.change_role = true,
            Msg::DisableNode => self.disable_node = true,
            Msg::Noop => {}
            other => self.log.push(other),
        }
    }

    fn view(&self) -> View<Msg> {
        let accept_down = self.accept_down;
        let accept_move = self.accept_move;
        let accept_up = self.accept_up;
        let accept_child_down = self.accept_child_down;

        // 1. Parent box with `on_pointer_input` wrapping a focusable child box (exercises ancestor walk + decline/accept).
        let child = View::new(
            Node::new(Role::Button, "Child").id("child").styled(
                Style::column()
                    .width(Length::Px(80.))
                    .height(Length::Px(40.)),
            ),
        )
        .on_pointer_input(move |ev| {
            if ev.phase == PointerPhase::Down && accept_child_down {
                Some(Msg::Raw("child", ev.phase, ev.button))
            } else {
                None
            }
        });

        let parent_role = if self.change_role {
            Role::Button
        } else {
            Role::Group
        };
        let mut parent_node = Node::new(parent_role, "Parent")
            .id("parent")
            .disabled(self.disable_node)
            .tab_index(0)
            .styled(
                Style::column()
                    .width(Length::Px(120.))
                    .height(Length::Px(60.)),
            );
        if self.disable_node {
            parent_node = parent_node.disabled(true);
        }
        let mut parent = View::new(parent_node)
            .children([child])
            .on_pointer_input(move |ev| match ev.phase {
                PointerPhase::Down if accept_down => Some(Msg::Raw("parent", ev.phase, ev.button)),
                PointerPhase::Move if accept_move => Some(Msg::Raw("parent", ev.phase, ev.button)),
                PointerPhase::Up if accept_up => Some(Msg::Raw("parent", ev.phase, ev.button)),
                PointerPhase::Cancel => Some(Msg::Raw("parent", ev.phase, ev.button)),
                _ => None,
            })
            .on_press(Msg::Pressed);
        if self.protect_composition {
            parent = parent.protect_composition_on_press();
        }

        // 2. Second raw target (for replacing an active capture with a new capture)
        let second = View::new(
            Node::new(Role::Group, "Second")
                .id("second")
                .tab_index(0)
                .styled(
                    Style::column()
                        .width(Length::Px(120.))
                        .height(Length::Px(40.)),
                ),
        )
        .on_pointer_input(|ev| Some(Msg::Raw("second", ev.phase, ev.button)));

        // 3. Standard draggable button (no raw handler) to test drag-vs-raw interactions
        let dragger = View::new(
            Node::new(Role::Button, "Dragger").id("dragger").styled(
                Style::column()
                    .width(Length::Px(120.))
                    .height(Length::Px(40.)),
            ),
        )
        .on_point_drag_with_bounds(self.drag_session.clone(), |drag, _| Some(Msg::Drag(drag)))
        .on_press(Msg::Pressed);

        // 4. Text input for IME composition protection test
        let editor = View::new(
            Node::new(Role::TextInput, "Input")
                .id("editor")
                .text(&self.text)
                .styled(
                    Style::column()
                        .width(Length::Px(120.))
                        .height(Length::Px(30.)),
                ),
        )
        .on_input(Msg::TextChanged)
        .text_options(TextOptions::default());

        let mut children = vec![parent, second, dragger, editor];

        // 5. Optional unnamed node (no `.id(...)`) with `on_pointer_input`
        if self.include_unnamed {
            children.push(
                View::new(
                    Node::new(Role::Group, "Unnamed").styled(
                        Style::column()
                            .width(Length::Px(120.))
                            .height(Length::Px(40.)),
                    ),
                )
                .on_pointer_input(|ev| Some(Msg::Raw("unnamed", ev.phase, ev.button))),
            );
        }

        View::new(Node::new(Role::Window, "Root").styled(Style::column())).children(children)
    }
}

#[test]
fn non_finite_unrendered_empty_area_and_fallback_dispatch_paths() {
    let mut rt = Runtime::new(App {
        accept_down: false,
        accept_move: false,
        accept_up: false,
        ..App::default()
    })
    .unwrap();

    // Before first render (`computed` is None / `!pointer_geometry_current`)
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());

    rt.render(400., 400., &mut Metrics).unwrap();

    // Non-finite coordinates return Ok(false)
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (f32::NAN, 10.),
        ))
        .unwrap());
    assert!(!rt
        .try_pointer_input(input(PointerPhase::Move, None, (10., f32::INFINITY),))
        .unwrap());

    // Down on empty area (no candidates) returns Ok(false)
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (350., 350.),
        ))
        .unwrap());

    // Fallback in `dispatch_pointer_input`:
    // - Cancel without raw capture or hover falls back to `cancel_pointer()`
    assert!(!rt
        .dispatch_pointer_input(input(PointerPhase::Cancel, None, (20., 20.)))
        .unwrap());
    // - Move falls back to `Event::PointerMove`
    let _ = rt
        .dispatch_pointer_input(input(PointerPhase::Move, None, (20., 20.)))
        .unwrap();
    // - Middle button down declined hits `_ => Ok(false)`
    assert!(!rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Middle),
            (20., 20.),
        ))
        .unwrap());
    // - Secondary button up declined hits `_ => Ok(false)`
    assert!(!rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Secondary),
            (20., 20.),
        ))
        .unwrap());

    // Rebuild without rendering makes `pointer_geometry_current == false`
    rt.apply(Msg::Noop).unwrap();
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (20., 20.),
        ))
        .unwrap());
}

#[test]
fn ancestor_bubbling_uncaptured_move_and_up_and_cancel_phase() {
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // Hit inside `child` (10, 10): child declines Down, bubbles to ancestor `parent`!
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Down,
            Some(PointerButton::Primary)
        ))
    );

    // Mismatched button Up (Secondary while Primary is captured) does NOT end Primary capture,
    // and instead falls through to uncaptured Up candidates (parent accepts Up!).
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Secondary),
            (10., 10.),
        ))
        .unwrap());
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Up,
            Some(PointerButton::Secondary)
        ))
    );

    // Dispatching `PointerPhase::Cancel` directly cancels the still-active Primary capture.
    assert!(rt
        .dispatch_pointer_input(input(PointerPhase::Cancel, None, (10., 10.)))
        .unwrap());
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Cancel,
            Some(PointerButton::Primary)
        ))
    );

    // Uncaptured Move over `parent` is delivered and accepted!
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(PointerPhase::Move, None, (10., 10.)))
        .unwrap());
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw("parent", PointerPhase::Move, None))
    );

    // Uncaptured Up over `parent` is delivered and accepted!
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Up,
            Some(PointerButton::Primary)
        ))
    );
}

#[test]
fn overlapping_capture_cancels_previous_and_unnamed_capture_persists_across_move_and_up() {
    let mut rt = Runtime::new(App {
        include_unnamed: true,
        ..App::default()
    })
    .unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // Capture on `parent` (y = 0..60), then immediately Down on `second` (y = 60..100) without Up.
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 70.),
        ))
        .unwrap());
    // `parent` must have received Cancel before `second` received Down!
    assert_eq!(
        rt.app().log,
        vec![
            Msg::Raw("parent", PointerPhase::Down, Some(PointerButton::Primary)),
            Msg::Raw("parent", PointerPhase::Cancel, Some(PointerButton::Primary)),
            Msg::Raw("second", PointerPhase::Down, Some(PointerButton::Primary)),
        ]
    );
    // Release `second`
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (10., 70.),
        ))
        .unwrap());

    // Now test unnamed node (y = 170..210: parent 60 + second 40 + dragger 40 + editor 30 = 170)
    rt.render(400., 400., &mut Metrics).unwrap();
    let before_unnamed = rt.app().log.len();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 180.),
        ))
        .unwrap());
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Move,
            Some(PointerButton::Primary),
            (15., 185.),
        ))
        .unwrap());
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (15., 185.),
        ))
        .unwrap());
    assert_eq!(
        &rt.app().log[before_unnamed..],
        &[
            Msg::Raw("unnamed", PointerPhase::Down, Some(PointerButton::Primary)),
            Msg::Raw("unnamed", PointerPhase::Move, Some(PointerButton::Primary)),
            Msg::Raw("unnamed", PointerPhase::Up, Some(PointerButton::Primary)),
        ]
    );
}

#[test]
fn standard_drag_yields_move_and_up_and_is_cancelled_by_new_raw_down() {
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // Start a standard PointDrag on `dragger` (y = 100..140)
    rt.dispatch(Event::PointerDown { x: 20., y: 115. }).unwrap();
    rt.dispatch(Event::PointerMove { x: 40., y: 115. }).unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // While standard drag is active, raw Move over `parent` must return Ok(false)
    assert!(!rt
        .try_pointer_input(input(PointerPhase::Move, None, (10., 10.)))
        .unwrap());
    // While standard drag is active, raw Up over `parent` must return Ok(false)
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Up,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());

    // A new raw Down on `parent` cancels the active standard drag (`self.cancel_pointer()`)
    assert!(rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    assert!(rt
        .app()
        .log
        .iter()
        .any(|m| matches!(m, Msg::Drag(PointDrag::Cancel))));
}

#[test]
fn ime_composition_protection_blocks_raw_pointer_down() {
    let mut rt = Runtime::new(App {
        protect_composition: true,
        ..App::default()
    })
    .unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // Focus the text editor and begin an active IME preedit composition.
    rt.queue().focus("editor");
    rt.render(400., 400., &mut Metrics).unwrap();
    assert_eq!(rt.focused(), Some("editor"));
    rt.dispatch(Event::Ime(ImeEvent::Preedit {
        text: "ni".into(),
        selection: None,
    }))
    .unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();

    // Raw pointer down on `parent` (100, 50 — outside child 80x40, directly on `parent`
    // which has `protect_composition_on_press`) must be declined.
    assert!(!rt
        .try_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (100., 50.),
        ))
        .unwrap());
}

#[test]
fn role_change_or_disabling_captured_node_triggers_cancel_on_rebuild() {
    // 1. Role change cancels active capture via `resolve_raw_capture` returning None
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    rt.apply(Msg::ChangeRole).unwrap();
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Cancel,
            Some(PointerButton::Primary)
        ))
    );

    // 2. Disabling node cancels active capture via `resolve_raw_capture` returning None
    let mut rt = Runtime::new(App::default()).unwrap();
    rt.render(400., 400., &mut Metrics).unwrap();
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (10., 10.),
        ))
        .unwrap());
    rt.apply(Msg::DisableNode).unwrap();
    assert_eq!(
        rt.app().log.last(),
        Some(&Msg::Raw(
            "parent",
            PointerPhase::Cancel,
            Some(PointerButton::Primary)
        ))
    );
}

#[test]
fn failed_rebuild_discards_raw_pointer_capture_and_types_implement_traits() {
    use std::collections::HashSet;

    let mut buttons = HashSet::new();
    buttons.insert(PointerButton::Primary);
    buttons.insert(PointerButton::Secondary);
    buttons.insert(PointerButton::Middle);
    buttons.insert(PointerButton::Other(4));
    assert_eq!(buttons.len(), 4);
    assert!(!format!("{buttons:?}").is_empty());

    let mut phases = HashSet::new();
    phases.insert(PointerPhase::Down);
    phases.insert(PointerPhase::Move);
    phases.insert(PointerPhase::Up);
    phases.insert(PointerPhase::Cancel);
    assert_eq!(phases.len(), 4);
    assert!(!format!("{phases:?}").is_empty());

    struct BrokenRebuildApp {
        break_view: bool,
    }
    impl Application for BrokenRebuildApp {
        type Message = bool;
        fn update(&mut self, msg: bool) {
            if msg {
                self.break_view = true;
            }
        }
        fn view(&self) -> View<bool> {
            let mut children = vec![View::new(
                Node::new(Role::Group, "Box").id("dup").tab_index(0).styled(
                    Style::column()
                        .width(Length::Px(100.))
                        .height(Length::Px(100.)),
                ),
            )
            .on_pointer_input(|_| Some(false))];
            if self.break_view {
                children.push(View::new(Node::new(Role::Group, "Dup").id("dup")));
            }
            View::new(Node::new(Role::Window, "Root").styled(Style::column())).children(children)
        }
    }

    let mut rt = Runtime::new(BrokenRebuildApp { break_view: false }).unwrap();
    rt.render(200., 200., &mut Metrics).unwrap();
    // Establish a raw pointer capture
    assert!(rt
        .dispatch_pointer_input(input(
            PointerPhase::Down,
            Some(PointerButton::Primary),
            (20., 20.),
        ))
        .unwrap());
    // Trigger a failing rebuild (duplicate stable ID) -> calls `discard_raw_pointer_capture()`
    assert!(rt.apply(true).is_err());
    // Subsequent Cancel has no active capture to cancel
    assert!(!rt
        .try_pointer_input(input(PointerPhase::Cancel, None, (20., 20.)))
        .unwrap());
}

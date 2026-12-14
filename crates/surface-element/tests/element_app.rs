use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use surface::{Callback, Component, Element, Length, Props, Style, TextMeasurer};
use surface_app::{DomExport, Event, Runtime};
use surface_element::{install_update_scheduler_with_wake, ElementApp, Resolved, StyleResolver};
use ui_runtime::{mount, use_state, StateSetter};

struct FixedMeasurer;

impl TextMeasurer for FixedMeasurer {
    fn measure(&mut self, text: &str, font_size: f32, width: Option<f32>) -> (f32, f32) {
        let char_w = (font_size * 0.5).max(8.0);
        let raw_w = (text.chars().count() as f32 * char_w).max(char_w);
        let line_h = (font_size * 1.5).max(20.0);
        match width {
            Some(max_w) if max_w > 0.0 && raw_w > max_w => {
                let lines = (raw_w / max_w).ceil();
                (max_w, lines * line_h)
            }
            _ => (raw_w, line_h),
        }
    }
}

/// Minimal deterministic box style resolver for headless pointer hit-testing.
struct BoxResolver;

impl StyleResolver for BoxResolver {
    fn resolve(&mut self, tag: &str, _props: &Props) -> Resolved {
        let mut style = Style::default();
        match tag {
            "main" | "div" => {
                style.width = Length::Px(400.0);
                style.height = Length::Px(300.0);
            }
            "button" | "input" => {
                style.width = Length::Px(140.0);
                style.height = Length::Px(36.0);
            }
            _ => {}
        }
        Resolved::new(style)
    }
}

fn center_of(export: &DomExport, stable_id: &str) -> (f32, f32) {
    let idx = export
        .dom
        .nodes
        .iter()
        .position(|n| n.stable_id() == Some(stable_id))
        .unwrap_or_else(|| panic!("node `{stable_id}` not found in DomExport"));
    let layout = export
        .layout
        .as_ref()
        .expect("layout must be present after render()");
    let rect = layout.nodes[idx].bounds;
    (rect.x + rect.width * 0.5, rect.y + rect.height * 0.5)
}

fn click_node<R: StyleResolver + 'static>(runtime: &mut Runtime<ElementApp<R>>, stable_id: &str) {
    runtime
        .render(400.0, 300.0, &mut FixedMeasurer)
        .expect("headless render succeeds");
    let (x, y) = center_of(&runtime.snapshot(), stable_id);
    runtime
        .dispatch(Event::PointerDown { x, y })
        .expect("pointer down");
    runtime
        .dispatch(Event::PointerUp { x, y })
        .expect("pointer up");
    runtime
        .render(400.0, 300.0, &mut FixedMeasurer)
        .expect("post-click render succeeds");
}

fn counter_component(_props: &Rc<dyn Any>) -> Element {
    let (count, set_count) = use_state(0i32);
    let on_inc = Callback::new(move |()| {
        set_count.set(count + 1);
    });
    Element::intrinsic(
        "main",
        Props::default().with_id("root-main"),
        vec![
            Element::intrinsic(
                "span",
                Props::default().with_id("count-box"),
                vec![Element::text(format!("count={count}"))],
            ),
            Element::intrinsic(
                "button",
                Props::default().with_id("inc").with_on_click(on_inc),
                vec![Element::text("Increment")],
            ),
        ],
    )
}

#[test]
fn counter_pointer_and_focus_activate_update_dom_export() {
    let handle = mount(Component::new("Counter", counter_component, Rc::new(())));

    let app = ElementApp::with_resolver(handle, BoxResolver).with_title("Counter");
    let mut runtime = Runtime::new(app).expect("runtime builds");
    runtime
        .render(400.0, 300.0, &mut FixedMeasurer)
        .expect("initial render");
    assert!(runtime.export_dom().unwrap().contains("count=0"));

    // Pointer click increments counter 0 -> 1
    click_node(&mut runtime, "inc");
    assert!(runtime.export_dom().unwrap().contains("count=1"));

    // Focus-then-activate increments counter 1 -> 2
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .expect("focus next");
    assert_eq!(
        runtime.snapshot().interaction.focused.as_deref(),
        Some("inc")
    );
    runtime.dispatch(Event::Activate).expect("activate focused");
    assert!(runtime.export_dom().unwrap().contains("count=2"));
}

fn controlled_input_component(_props: &Rc<dyn Any>) -> Element {
    let (value, set_value) = use_state(String::new());
    let on_change = Callback::new(move |next: String| {
        set_value.set(next);
    });
    Element::intrinsic(
        "main",
        Props::default().with_id("form"),
        vec![
            Element::intrinsic(
                "input",
                Props::default()
                    .with_id("name-input")
                    .with_input_type("text")
                    .with_value(value.clone())
                    .with_on_change(on_change),
                vec![],
            ),
            Element::intrinsic(
                "span",
                Props::default().with_id("echo"),
                vec![Element::text(format!("echo={value}"))],
            ),
        ],
    )
}

#[test]
fn controlled_input_text_and_backspace_update_dom_export() {
    let handle = mount(Component::new(
        "ControlledInput",
        controlled_input_component,
        Rc::new(()),
    ));

    let app = ElementApp::with_resolver(handle, BoxResolver);
    let mut runtime = Runtime::new(app).expect("runtime builds");
    runtime
        .render(400.0, 300.0, &mut FixedMeasurer)
        .expect("initial render");
    assert!(runtime.export_dom().unwrap().contains("echo="));

    // Focus input via pointer click, then type text
    click_node(&mut runtime, "name-input");
    assert_eq!(
        runtime.snapshot().interaction.focused.as_deref(),
        Some("name-input")
    );
    runtime
        .dispatch(Event::Text("Ada".to_owned()))
        .expect("text input");
    let after_type = runtime.export_dom().unwrap();
    assert!(after_type.contains("echo=Ada"), "{after_type}");

    // Backspace updates controlled value
    runtime.dispatch(Event::Backspace).expect("backspace");
    let after_bs = runtime.export_dom().unwrap();
    assert!(after_bs.contains("echo=Ad"), "{after_bs}");
}

fn checkbox_component(_props: &Rc<dyn Any>) -> Element {
    let (checked, set_checked) = use_state(false);
    let on_toggle = Callback::new(move |next: bool| {
        set_checked.set(next);
    });
    Element::intrinsic(
        "main",
        Props::default().with_id("cb-root"),
        vec![
            Element::intrinsic(
                "input",
                Props::default()
                    .with_id("agree")
                    .with_input_type("checkbox")
                    .with_checked(checked)
                    .with_aria_label("Agree")
                    .with_on_checked_change(on_toggle),
                vec![],
            ),
            Element::intrinsic(
                "span",
                Props::default().with_id("cb-state"),
                vec![Element::text(format!("checked={checked}"))],
            ),
        ],
    )
}

#[test]
fn checkbox_pointer_and_focus_activate_toggle_dom_export() {
    let handle = mount(Component::new(
        "CheckboxDemo",
        checkbox_component,
        Rc::new(()),
    ));

    let app = ElementApp::with_resolver(handle, BoxResolver);
    let mut runtime = Runtime::new(app).expect("runtime builds");
    runtime
        .render(400.0, 300.0, &mut FixedMeasurer)
        .expect("initial render");
    assert!(runtime.export_dom().unwrap().contains("checked=false"));

    // Pointer click toggles false -> true
    click_node(&mut runtime, "agree");
    let snap = runtime.snapshot();
    let cb = snap
        .dom
        .nodes
        .iter()
        .find(|n| n.stable_id() == Some("agree"))
        .expect("checkbox present");
    assert_eq!(cb.is_checked(), Some(true));
    assert!(runtime.export_dom().unwrap().contains("checked=true"));

    // Focus-then-activate toggles true -> false
    runtime
        .dispatch(Event::FocusNext { reverse: false })
        .expect("focus checkbox");
    assert_eq!(
        runtime.snapshot().interaction.focused.as_deref(),
        Some("agree")
    );
    runtime
        .dispatch(Event::Activate)
        .expect("activate checkbox");
    let snap2 = runtime.snapshot();
    let cb2 = snap2
        .dom
        .nodes
        .iter()
        .find(|n| n.stable_id() == Some("agree"))
        .expect("checkbox present");
    assert_eq!(cb2.is_checked(), Some(false));
    assert!(runtime.export_dom().unwrap().contains("checked=false"));
}

struct TimerProps {
    setter_slot: Rc<RefCell<Option<StateSetter<i32>>>>,
    renders: Rc<Cell<u32>>,
}

fn timer_component(props: &Rc<dyn Any>) -> Element {
    let timer = props
        .downcast_ref::<TimerProps>()
        .expect("TimerProps passed");
    timer.renders.set(timer.renders.get() + 1);
    let (ticks, set_ticks) = use_state(0i32);
    *timer.setter_slot.borrow_mut() = Some(set_ticks);
    Element::intrinsic(
        "main",
        Props::default().with_id("timer-root"),
        vec![Element::text(format!("ticks={ticks}"))],
    )
}

#[test]
fn timer_style_out_of_band_write_uses_scheduler_and_wake_without_view_flush() {
    let setter_slot: Rc<RefCell<Option<StateSetter<i32>>>> = Rc::new(RefCell::new(None));
    let renders = Rc::new(Cell::new(0u32));

    let handle = mount(Component::new(
        "TimerCounter",
        timer_component,
        Rc::new(TimerProps {
            setter_slot: Rc::clone(&setter_slot),
            renders: Rc::clone(&renders),
        }),
    ));

    let mut runtime = Runtime::new(ElementApp::new(handle)).expect("runtime builds");
    let wake_count = Rc::new(Cell::new(0u32));
    let wake_counter = Rc::clone(&wake_count);
    let _guard = install_update_scheduler_with_wake(runtime.queue(), move || {
        wake_counter.set(wake_counter.get() + 1);
    });

    assert_eq!(renders.get(), 1);
    assert!(runtime.export_dom().unwrap().contains("ticks=0"));

    // Simulate a timer / out-of-band write outside Runtime::update()
    let setter = setter_slot.borrow().clone().expect("setter captured");
    setter.set(42);

    // Scheduler notified wake once, queued ElementMsg::Flush, and did NOT re-enter
    assert_eq!(wake_count.get(), 1);
    assert_eq!(renders.get(), 1, "view() must not flush dirty fibers");
    assert!(runtime.export_dom().unwrap().contains("ticks=0"));

    // Host wakes runtime -> Flush runs -> DomExport reflects new state
    runtime.wake().expect("runtime wake");
    assert_eq!(renders.get(), 2);
    assert!(runtime.export_dom().unwrap().contains("ticks=42"));
}

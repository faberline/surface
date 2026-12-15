use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use surface::{Callback, Component, Element, Props, Role, Style};
use surface_app::{Application, Event, Runtime};
use surface_element::{
    install_update_scheduler, install_update_scheduler_with_wake, lower, role_from_snapshot,
    DefaultResolver, ElementApp, ElementMsg, LowerError, Resolved, StyleResolver,
};
use ui_runtime::{mount, use_state, StateSetter};

fn comp(name: &'static str, f: impl Fn() -> Element + 'static) -> Component {
    fn invoke(props: &Rc<dyn Any>) -> Element {
        let render = props
            .downcast_ref::<Box<dyn Fn() -> Element>>()
            .expect("closure props");
        render()
    }
    let boxed: Box<dyn Fn() -> Element> = Box::new(f);
    Component::new(name, invoke, Rc::new(boxed))
}

#[test]
fn role_from_snapshot_covers_all_known_and_unknown_roles() {
    assert_eq!(role_from_snapshot("n", None).unwrap(), Role::Group);
    assert_eq!(
        role_from_snapshot("n", Some("button")).unwrap(),
        Role::Button
    );
    assert_eq!(
        role_from_snapshot("n", Some("checkbox")).unwrap(),
        Role::Checkbox
    );
    assert_eq!(
        role_from_snapshot("n", Some("textbox")).unwrap(),
        Role::TextInput
    );
    assert_eq!(role_from_snapshot("n", Some("label")).unwrap(), Role::Label);
    assert_eq!(role_from_snapshot("n", Some("main")).unwrap(), Role::Main);
    assert_eq!(
        role_from_snapshot("n", Some("navigation")).unwrap(),
        Role::Navigation
    );
    assert_eq!(role_from_snapshot("n", Some("table")).unwrap(), Role::Table);
    assert_eq!(role_from_snapshot("n", Some("row")).unwrap(), Role::Row);
    assert_eq!(role_from_snapshot("n", Some("cell")).unwrap(), Role::Cell);
    assert_eq!(
        role_from_snapshot("n", Some("columnheader")).unwrap(),
        Role::ColumnHeader
    );
    assert_eq!(role_from_snapshot("n", Some("list")).unwrap(), Role::List);
    assert_eq!(
        role_from_snapshot("n", Some("listitem")).unwrap(),
        Role::ListItem
    );

    let err = role_from_snapshot("n/1", Some("bogus")).unwrap_err();
    assert_eq!(
        err,
        LowerError::UnknownRole {
            node_id: "n/1".to_owned(),
            role: "bogus".to_owned(),
        }
    );
}

#[test]
fn style_resolver_and_lower_cover_fragments_empty_textarea_errors() {
    let mut resolver = DefaultResolver;
    let empty_res = resolver.resolve("div", &Props::default().with_style("   "));
    assert!(empty_res.dropped.is_empty());
    let dropped_res = resolver.resolve("div", &Props::default().with_style("color: red"));
    assert_eq!(dropped_res.dropped, vec!["color: red".to_owned()]);

    let custom = Resolved::new(Style::default()).with_dropped(vec!["x".to_owned()]);
    assert_eq!(custom.dropped, vec!["x".to_owned()]);

    // Empty element lowers cleanly
    assert!(lower(&Element::Empty, &mut resolver).is_ok());

    // Root fragment with nested fragment, empty child, text, disabled button, non-checkbox checked, textarea
    let frag = Element::Fragment(vec![
        Element::Empty,
        Element::Fragment(vec![Element::text("hello")]),
        Element::intrinsic(
            "button",
            Props::default()
                .with_id("dis-btn")
                .with_disabled(true)
                .with_checked(true),
            vec![Element::text("Go")],
        ),
        Element::intrinsic(
            "textarea",
            Props::default()
                .with_id("notes")
                .with_value("line1")
                .with_on_change(Callback::new(|_: String| {})),
            vec![],
        ),
    ]);
    assert!(lower(&frag, &mut resolver).is_ok());

    // Unexpanded component returns UnexpandedComponent
    let unexpanded = Element::Component(comp("Inner", || Element::Empty));
    assert!(matches!(
        lower(&unexpanded, &mut resolver),
        Err(LowerError::UnexpandedComponent { .. })
    ));

    // Duplicate semantic id returns DuplicateId
    let dup = Element::intrinsic(
        "div",
        Props::default().with_id("same"),
        vec![Element::intrinsic(
            "span",
            Props::default().with_id("same"),
            vec![],
        )],
    );
    assert_eq!(
        lower(&dup, &mut resolver).err(),
        Some(LowerError::DuplicateId {
            id: "same".to_owned()
        })
    );
}

#[test]
fn element_app_handles_fragments_change_checked_flush_wake_and_error_fallback() {
    let clicks = Rc::new(Cell::new(0usize));
    let clicks_in = Rc::clone(&clicks);
    let last_text: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let last_text_in = Rc::clone(&last_text);
    let checked_state = Rc::new(Cell::new(false));
    let checked_in = Rc::clone(&checked_state);
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("App", move || {
        let (broken, set_broken) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_broken);
        if broken {
            return Element::Component(comp("Unexpanded", || Element::Empty));
        }
        let c = Rc::clone(&clicks_in);
        let t = Rc::clone(&last_text_in);
        let ch = Rc::clone(&checked_in);
        Element::Fragment(vec![
            Element::intrinsic(
                "button",
                Props::default()
                    .with_id("btn")
                    .with_on_click(Callback::new(move |()| c.set(c.get() + 1))),
                vec![Element::text("Click")],
            ),
            Element::intrinsic(
                "input",
                Props::default()
                    .with_id("txt")
                    .with_value("init")
                    .with_on_change(Callback::new(move |v: String| *t.borrow_mut() = v)),
                vec![],
            ),
            Element::intrinsic(
                "input",
                Props::default()
                    .with_id("chk")
                    .with_input_type("checkbox")
                    .with_checked(ch.get())
                    .with_on_checked_change(Callback::new(move |b: bool| ch.set(b))),
                vec![],
            ),
            Element::Empty,
        ])
    }));

    let mut app = ElementApp::new(handle).with_title("My Title");
    assert_eq!(app.title(), "My Title");
    assert_eq!(app.handle().snapshot().text_content(), "Click");

    // Initial view succeeds with no error
    let _ = app.view();
    assert_eq!(app.last_lower_error(), None);

    // Click, Change, Checked, Flush, and missing-id lookups through Fragment
    app.update(ElementMsg::Click("btn".to_owned()));
    assert_eq!(clicks.get(), 1);
    app.update(ElementMsg::Click("missing".to_owned()));
    assert_eq!(clicks.get(), 1);

    app.update(ElementMsg::Change("txt".to_owned(), "typed".to_owned()));
    assert_eq!(*last_text.borrow(), "typed");

    app.update(ElementMsg::Checked("chk".to_owned(), true));
    assert!(checked_state.get());

    app.update(ElementMsg::Flush);
    app.wake();

    // Trigger lowering error -> fallback root view + last_lower_error populated
    setter_slot.borrow().clone().unwrap().set(true);
    app.wake();
    let _ = app.view();
    assert!(matches!(
        app.last_lower_error(),
        Some(LowerError::UnexpandedComponent { .. })
    ));
}

#[test]
fn update_scheduler_guards_queue_flush_and_wake_callback() {
    let setter_slot: Rc<RefCell<Option<StateSetter<i32>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("Sched", move || {
        let (n, set_n) = use_state(0i32);
        *setter_cap.borrow_mut() = Some(set_n);
        Element::intrinsic(
            "div",
            Props::default().with_id("box"),
            vec![Element::text(format!("{n}"))],
        )
    }));

    let app = ElementApp::with_resolver(handle, DefaultResolver);
    let mut rt = Runtime::new(app).expect("runtime");

    // Guard 1: install_update_scheduler
    {
        let _guard = install_update_scheduler(rt.queue());
        setter_slot.borrow().clone().unwrap().set(5);
        rt.wake().expect("wake flushes queued Flush");
    }

    // Guard 2: install_update_scheduler_with_wake
    let woke = Rc::new(Cell::new(0usize));
    let woke_in = Rc::clone(&woke);
    {
        let _guard = install_update_scheduler_with_wake(rt.queue(), move || {
            woke_in.set(woke_in.get() + 1);
        });
        setter_slot.borrow().clone().unwrap().set(9);
        assert_eq!(woke.get(), 1);
        rt.wake().expect("wake flushes");
    }

    // After guard drop, scheduler is cleared
    setter_slot.borrow().clone().unwrap().set(10);
    assert_eq!(woke.get(), 1);
    let _ = rt.dispatch(Event::PointerMove { x: 0.0, y: 0.0 });
}

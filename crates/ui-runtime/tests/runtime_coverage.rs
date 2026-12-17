use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use surface::{Component, Element, Props};
use ui_runtime::{
    hash_dep, mount, set_update_scheduler, use_callback, use_effect_once, use_memo, use_reducer,
    use_ref, use_state, DispatchHandle, RefHandle, StateSetter,
};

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

#[derive(Clone, Debug, PartialEq)]
enum Action {
    Add(i32),
    Reset,
}

fn counter_reducer(state: &i32, action: Action) -> i32 {
    match action {
        Action::Add(n) => *state + n,
        Action::Reset => 0,
    }
}

#[test]
fn use_reducer_transitions_clone_and_notifies_scheduler() {
    let dispatch_slot: Rc<RefCell<Option<DispatchHandle<i32, Action>>>> =
        Rc::new(RefCell::new(None));
    let dispatch_capture = Rc::clone(&dispatch_slot);
    let scheduled = Rc::new(Cell::new(0usize));
    let scheduled_cb = Rc::clone(&scheduled);

    set_update_scheduler(Some(Rc::new(move || {
        scheduled_cb.set(scheduled_cb.get() + 1);
    })));

    let handle = mount(comp("ReducerCounter", move || {
        let (count, dispatch) = use_reducer(counter_reducer, 10);
        *dispatch_capture.borrow_mut() = Some(dispatch);
        Element::text(format!("count={count}"))
    }));

    assert_eq!(handle.snapshot().text_content(), "count=10");
    assert!(!handle.flush(), "clean fiber should not re-render");
    assert_eq!(scheduled.get(), 0);

    let dispatch = dispatch_slot.borrow().clone().expect("dispatch captured");
    let dispatch_copy = dispatch.clone();
    dispatch.dispatch(Action::Add(5));
    dispatch_copy.dispatch(Action::Add(7));
    assert_eq!(scheduled.get(), 2);

    assert!(handle.flush(), "dirty fiber must re-render");
    assert_eq!(handle.snapshot().text_content(), "count=22");
    assert!(!handle.flush(), "second flush after clean must be false");

    dispatch.dispatch(Action::Reset);
    assert!(handle.flush());
    assert_eq!(handle.snapshot().text_content(), "count=0");

    set_update_scheduler(None);
    dispatch.dispatch(Action::Add(1));
    assert_eq!(scheduled.get(), 3, "cleared scheduler must not fire again");
    assert!(handle.flush());
    assert_eq!(handle.snapshot().text_content(), "count=1");
}

#[test]
fn use_ref_persists_without_triggering_rerender() {
    let ref_slot: Rc<RefCell<Option<RefHandle<Vec<i32>>>>> = Rc::new(RefCell::new(None));
    let ref_capture = Rc::clone(&ref_slot);
    let setter_slot: Rc<RefCell<Option<StateSetter<u32>>>> = Rc::new(RefCell::new(None));
    let setter_capture = Rc::clone(&setter_slot);

    let handle = mount(comp("RefComp", move || {
        let (tick, set_tick) = use_state(0u32);
        let items = use_ref(vec![1i32, 2]);
        *ref_capture.borrow_mut() = Some(items.clone());
        *setter_capture.borrow_mut() = Some(set_tick);
        Element::text(format!("tick={tick};len={}", items.current().len()))
    }));

    assert_eq!(handle.snapshot().text_content(), "tick=0;len=2");

    let items = ref_slot.borrow().clone().expect("ref captured");
    let items_copy = items.clone();
    items.with_mut(|v| v.push(3));
    assert_eq!(items_copy.current(), vec![1, 2, 3]);
    assert!(
        !handle.flush(),
        "mutating RefHandle must not mark fiber dirty"
    );

    items.set(vec![99]);
    assert_eq!(items.current(), vec![99]);
    assert!(!handle.flush());

    setter_slot.borrow().clone().unwrap().set(1);
    assert!(handle.flush());
    assert_eq!(handle.snapshot().text_content(), "tick=1;len=1");
}

#[test]
fn use_memo_and_use_callback_recompute_only_on_dep_change() {
    let compute_calls = Rc::new(Cell::new(0usize));
    let compute_calls_in = Rc::clone(&compute_calls);
    let log: Rc<RefCell<Vec<(i32, String)>>> = Rc::new(RefCell::new(Vec::new()));
    let log_in = Rc::clone(&log);

    let set_a_slot: Rc<RefCell<Option<StateSetter<i32>>>> = Rc::new(RefCell::new(None));
    let set_b_slot: Rc<RefCell<Option<StateSetter<i32>>>> = Rc::new(RefCell::new(None));
    let cb_slot: Rc<RefCell<Option<surface::Callback<String>>>> = Rc::new(RefCell::new(None));

    let set_a_cap = Rc::clone(&set_a_slot);
    let set_b_cap = Rc::clone(&set_b_slot);
    let cb_cap = Rc::clone(&cb_slot);

    let handle = mount(comp("MemoComp", move || {
        let (a, set_a) = use_state(2i32);
        let (b, set_b) = use_state(100i32);
        *set_a_cap.borrow_mut() = Some(set_a);
        *set_b_cap.borrow_mut() = Some(set_b);

        let cc = Rc::clone(&compute_calls_in);
        let doubled = use_memo(
            move || {
                cc.set(cc.get() + 1);
                a * 2
            },
            vec![hash_dep(&a)],
        );

        let log_cb = Rc::clone(&log_in);
        let cb = use_callback(
            move |msg: String| {
                log_cb.borrow_mut().push((a, msg));
            },
            vec![hash_dep(&a)],
        );
        *cb_cap.borrow_mut() = Some(cb);

        Element::text(format!("doubled={doubled};b={b}"))
    }));

    assert_eq!(handle.snapshot().text_content(), "doubled=4;b=100");
    assert_eq!(compute_calls.get(), 1);
    cb_slot.borrow().as_ref().unwrap().call("first".to_owned());

    // Change unrelated state `b`: memo must NOT recompute.
    set_b_slot.borrow().clone().unwrap().set(200);
    assert!(handle.flush());
    assert_eq!(handle.snapshot().text_content(), "doubled=4;b=200");
    assert_eq!(compute_calls.get(), 1);

    // Change dependency `a`: memo and callback MUST recompute.
    set_a_slot.borrow().clone().unwrap().set(7);
    assert!(handle.flush());
    assert_eq!(handle.snapshot().text_content(), "doubled=14;b=200");
    assert_eq!(compute_calls.get(), 2);
    cb_slot.borrow().as_ref().unwrap().call("second".to_owned());

    assert_eq!(
        *log.borrow(),
        vec![(2, "first".to_owned()), (7, "second".to_owned())]
    );
}

#[test]
fn use_effect_once_runs_only_on_mount() {
    let runs = Rc::new(Cell::new(0usize));
    let runs_in = Rc::clone(&runs);
    let setter_slot: Rc<RefCell<Option<StateSetter<u32>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("EffectOnceComp", move || {
        let (v, set_v) = use_state(0u32);
        *setter_cap.borrow_mut() = Some(set_v);
        let r = Rc::clone(&runs_in);
        use_effect_once(move || {
            r.set(r.get() + 1);
        });
        Element::text(format!("v={v}"))
    }));

    assert_eq!(runs.get(), 1);
    let set_v = setter_slot.borrow().clone().unwrap();
    set_v.set(1);
    assert!(handle.flush());
    set_v.set(2);
    assert!(handle.flush());
    assert_eq!(runs.get(), 1, "use_effect_once must never re-run");
}

#[test]
#[should_panic(expected = "hook called outside a render")]
fn use_reducer_panics_outside_render() {
    let _ = use_reducer(counter_reducer, 0);
}

#[test]
#[should_panic(expected = "hook called outside a render")]
fn use_ref_panics_outside_render() {
    let _ = use_ref(0i32);
}

#[test]
#[should_panic(expected = "hook called outside a render")]
fn use_memo_panics_outside_render() {
    let _ = use_memo(|| 1i32, vec![]);
}

#[test]
#[should_panic(expected = "hook called outside a render")]
fn use_effect_once_panics_outside_render() {
    use_effect_once(|| {});
}

#[test]
#[should_panic(expected = "hook called outside a render")]
fn use_state_panics_outside_render() {
    let _ = use_state(0i32);
}

#[test]
#[should_panic(expected = "hook slot 1 type mismatch: expected Ref")]
fn rules_of_hooks_mismatch_state_then_ref_panics() {
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("BadRef", move || {
        let (flag, set_flag) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_flag);
        if !flag {
            let _ = use_state(1i32);
        } else {
            let _ = use_ref(1i32);
        }
        Element::intrinsic("div", Props::default(), vec![])
    }));
    setter_slot.borrow().clone().unwrap().set(true);
    handle.flush();
}

#[test]
#[should_panic(expected = "hook slot 1 type mismatch: expected Memo")]
fn rules_of_hooks_mismatch_state_then_memo_panics() {
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("BadMemo", move || {
        let (flag, set_flag) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_flag);
        if !flag {
            let _ = use_state(1i32);
        } else {
            let _ = use_memo(|| 1i32, vec![]);
        }
        Element::Empty
    }));
    setter_slot.borrow().clone().unwrap().set(true);
    handle.flush();
}

#[test]
#[should_panic(expected = "hook slot 1 type mismatch: expected State (reducer)")]
fn rules_of_hooks_mismatch_ref_then_reducer_panics() {
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("BadReducer", move || {
        let (flag, set_flag) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_flag);
        if !flag {
            let _ = use_ref(1i32);
        } else {
            let _ = use_reducer(counter_reducer, 0);
        }
        Element::Empty
    }));
    setter_slot.borrow().clone().unwrap().set(true);
    handle.flush();
}

#[test]
#[should_panic(expected = "hook slot 1 type mismatch: expected State")]
fn rules_of_hooks_mismatch_ref_then_state_panics() {
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("BadState", move || {
        let (flag, set_flag) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_flag);
        if !flag {
            let _ = use_ref(1i32);
        } else {
            let _ = use_state(1i32);
        }
        Element::Empty
    }));
    setter_slot.borrow().clone().unwrap().set(true);
    handle.flush();
}

#[test]
#[should_panic(expected = "hook slot 1 type mismatch: expected EffectOnce")]
fn rules_of_hooks_mismatch_ref_then_effect_once_panics() {
    let setter_slot: Rc<RefCell<Option<StateSetter<bool>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("BadEffect", move || {
        let (flag, set_flag) = use_state(false);
        *setter_cap.borrow_mut() = Some(set_flag);
        if !flag {
            let _ = use_ref(1i32);
        } else {
            use_effect_once(|| {});
        }
        Element::Empty
    }));
    setter_slot.borrow().clone().unwrap().set(true);
    handle.flush();
}

#[cfg(feature = "debug")]
#[test]
fn debug_snapshots_summarize_all_hook_kinds_and_primitive_types() {
    use ui_runtime::{debug_snapshot_fibers, debug_snapshot_hooks, FiberId};

    #[derive(Clone)]
    struct CustomPayload(#[allow(dead_code)] u8);

    let setter_slot: Rc<RefCell<Option<StateSetter<i64>>>> = Rc::new(RefCell::new(None));
    let setter_cap = Rc::clone(&setter_slot);

    let handle = mount(comp("AllHooksDebug", move || {
        let (_, set_i64) = use_state(-7i64);
        *setter_cap.borrow_mut() = Some(set_i64);
        let _ = use_state(-3i32);
        let _ = use_state(9u64);
        let _ = use_state(4u32);
        let _ = use_state(1.5f64);
        let _ = use_state(2.25f32);
        let _ = use_state(true);
        let _ = use_state("owned".to_owned());
        let _ = use_state("static-str");
        let _ = use_state(());
        let _ = use_state(CustomPayload(42));
        let _ = use_memo(|| "memo-val".to_owned(), vec![hash_dep(&1u32)]);
        let _ = use_ref(123u32);
        use_effect_once(|| {});
        Element::text("ok")
    }));

    assert!(debug_snapshot_hooks(FiberId::new(u64::MAX)).is_empty());

    let fibers = debug_snapshot_fibers();
    let meta = fibers
        .iter()
        .find(|f| f.id == handle.fiber_id)
        .expect("mounted fiber must appear in debug_snapshot_fibers");
    assert_eq!(meta.hook_count, 14);
    assert!(!meta.dirty);

    setter_slot.borrow().clone().unwrap().set(11);
    let dirty_meta = debug_snapshot_fibers()
        .into_iter()
        .find(|f| f.id == handle.fiber_id)
        .unwrap();
    assert!(dirty_meta.dirty);
    assert!(handle.flush());

    let hooks = debug_snapshot_hooks(handle.fiber_id);
    assert_eq!(hooks.len(), 14);

    assert_eq!(hooks[0].kind, "State");
    assert_eq!(hooks[0].type_name, Some("i64"));
    assert_eq!(hooks[0].value_json, Some(serde_json::json!(11)));
    assert_eq!(hooks[1].type_name, Some("i32"));
    assert_eq!(hooks[1].value_json, Some(serde_json::json!(-3)));
    assert_eq!(hooks[2].type_name, Some("u64"));
    assert_eq!(hooks[2].value_json, Some(serde_json::json!(9)));
    assert_eq!(hooks[3].type_name, Some("u32"));
    assert_eq!(hooks[3].value_json, Some(serde_json::json!(4)));
    assert_eq!(hooks[4].type_name, Some("f64"));
    assert_eq!(hooks[4].value_json, Some(serde_json::json!(1.5)));
    assert_eq!(hooks[5].type_name, Some("f32"));
    assert_eq!(hooks[5].value_json, Some(serde_json::json!(2.25)));
    assert_eq!(hooks[6].type_name, Some("bool"));
    assert_eq!(hooks[6].value_json, Some(serde_json::json!(true)));
    assert_eq!(hooks[7].type_name, Some("String"));
    assert_eq!(hooks[7].value_json, Some(serde_json::json!("owned")));
    assert_eq!(hooks[8].type_name, Some("&'static str"));
    assert_eq!(hooks[8].value_json, Some(serde_json::json!("static-str")));
    assert_eq!(hooks[9].type_name, Some("()"));
    assert_eq!(hooks[9].value_json, Some(serde_json::json!(null)));
    assert_eq!(
        hooks[10].type_name,
        Some("<unknown primitive chain missed>")
    );
    assert_eq!(hooks[10].value_json, None);
    assert_eq!(hooks[11].kind, "Memo");
    assert_eq!(hooks[11].type_name, Some("String"));
    assert_eq!(hooks[11].value_json, Some(serde_json::json!("memo-val")));
    assert_eq!(hooks[12].kind, "Ref");
    assert_eq!(hooks[12].type_name, None);
    assert_eq!(hooks[12].value_json, None);
    assert_eq!(hooks[13].kind, "EffectOnce");
    assert_eq!(hooks[13].type_name, Some("bool"));
    assert_eq!(hooks[13].value_json, Some(serde_json::json!(true)));
}

#[cfg(feature = "debug")]
#[test]
fn debug_rerender_coalesces_requests_and_preserves_hook_state_and_other_roots() {
    let runs = Rc::new(Cell::new(0));
    let rendered = runs.clone();
    let setter = Rc::new(RefCell::new(None));
    let captured = setter.clone();
    let root = mount(comp("Counter", move || {
        rendered.set(rendered.get() + 1);
        let (count, set) = use_state(4);
        *captured.borrow_mut() = Some(set);
        Element::text(count.to_string())
    }));
    let other = mount(comp("Other", || Element::text("other")));
    setter.borrow().as_ref().unwrap().set(9);
    assert!(root.flush());
    assert_eq!(root.snapshot().text_content(), "9");
    root.mark_root_dirty();
    root.mark_root_dirty();
    assert!(!other.flush());
    assert!(root.flush());
    assert!(!root.flush());
    assert_eq!(runs.get(), 3);
    assert_eq!(root.snapshot().text_content(), "9");
}

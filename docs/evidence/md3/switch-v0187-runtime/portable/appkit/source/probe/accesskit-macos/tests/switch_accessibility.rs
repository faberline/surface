// Copyright 2026 Surface contributors.
// This detached AppKit probe follows the adapter's menu mark integration test.

use accesskit::{
    Action, ActionHandler, ActionRequest, ActivationHandler, Node, NodeId, Role, Toggled, TreeId,
    TreeInfo, TreeUpdate,
};
use accesskit_macos::Adapter;
use objc2::{
    msg_send, msg_send_id,
    rc::{autoreleasepool, Id},
    sel,
};
use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn, NSSwitch, NSView};
use objc2_foundation::{MainThreadMarker, NSNumber, NSObject, NSObjectProtocol, NSString};
use std::{cell::RefCell, rc::Rc};

struct InitialTree(Option<TreeUpdate>);

impl ActivationHandler for InitialTree {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        self.0.take()
    }
}

#[derive(Clone)]
struct RecordedActions(Rc<RefCell<Vec<(Action, TreeId, NodeId)>>>);

impl ActionHandler for RecordedActions {
    fn do_action(&mut self, request: ActionRequest) {
        self.0
            .borrow_mut()
            .push((request.action, request.target_tree, request.target_node));
    }
}

fn project_switch(view: &NSView, checked: bool, disabled: bool) {
    let id = NodeId(1);
    let mut node = Node::new(Role::Switch);
    node.set_label("Receive updates");
    node.set_toggled(if checked {
        Toggled::True
    } else {
        Toggled::False
    });
    if disabled {
        node.set_disabled();
    } else {
        node.add_action(Action::Click);
    }
    let mut initial = InitialTree(Some(TreeUpdate {
        nodes: vec![(id, node)],
        tree: Some(TreeInfo::new(id)),
        tree_id: TreeId::ROOT,
        focus: id,
    }));
    let actions = Rc::new(RefCell::new(Vec::new()));
    let mut adapter = unsafe {
        Adapter::new(
            (view as *const NSView).cast_mut().cast(),
            false,
            RecordedActions(actions.clone()),
        )
    };
    let children = adapter.view_children(&mut initial);
    let switch = unsafe { children.as_ref() }.unwrap().first().unwrap();

    let role: Id<NSString> = unsafe { msg_send_id![switch, accessibilityRole] };
    let subrole: Option<Id<NSString>> = unsafe { msg_send_id![switch, accessibilitySubrole] };
    let title: Option<Id<NSString>> = unsafe { msg_send_id![switch, accessibilityTitle] };
    eprintln!("Surface checked={checked} disabled={disabled} role={role} subrole=AXSwitch");
    assert_eq!(role.to_string(), "AXButton");
    assert_eq!(
        subrole.map(|value| value.to_string()).as_deref(),
        Some("AXSwitch")
    );
    assert_eq!(
        title.map(|value| value.to_string()).as_deref(),
        Some("Receive updates")
    );

    let value: Option<Id<NSObject>> = unsafe { msg_send_id![switch, accessibilityValue] };
    let value = value.as_deref().expect("switch exposes a value");
    assert!(value.is_kind_of::<NSNumber>());
    let value: bool = unsafe { msg_send![value, boolValue] };
    assert_eq!(value, checked);

    let enabled: bool = unsafe { msg_send![switch, isAccessibilityEnabled] };
    assert_eq!(enabled, !disabled);
    let can_press: bool = unsafe {
        msg_send![switch, isAccessibilitySelectorAllowed: sel!(accessibilityPerformPress)]
    };
    assert_eq!(can_press, !disabled);
    let pressed: bool = unsafe { msg_send![switch, accessibilityPerformPress] };
    assert_eq!(pressed, !disabled);
    let actions = actions.borrow();
    if disabled {
        assert!(actions.is_empty());
    } else {
        assert_eq!(*actions, [(Action::Click, TreeId::ROOT, id)]);
    }
}

fn check_system_switch(view: &NSSwitch, checked: bool) {
    unsafe {
        view.setState(if checked {
            NSControlStateValueOn
        } else {
            NSControlStateValueOff
        });
    }
    let role: Id<NSString> = unsafe { msg_send_id![view, accessibilityRole] };
    let subrole: Option<Id<NSString>> = unsafe { msg_send_id![view, accessibilitySubrole] };
    let value: Option<Id<NSObject>> = unsafe { msg_send_id![view, accessibilityValue] };
    let value = value.as_deref().expect("native NSSwitch exposes a value");
    let number = value.is_kind_of::<NSNumber>();
    let description: Id<NSString> = unsafe { msg_send_id![value, description] };
    let subrole = subrole.as_deref().map(|value| value.to_string());
    eprintln!(
        "NSSwitch checked={checked} role={} subrole={subrole:?} NSNumber={number} value={}",
        role, description
    );
    assert_eq!(role.to_string(), "AXButton");
    assert_eq!(subrole.as_deref(), Some("AXSwitch"));
    assert!(number);
    let value: bool = unsafe { msg_send![value, boolValue] };
    assert_eq!(value, checked);
}

fn main() {
    autoreleasepool(|_| {
        let mtm = MainThreadMarker::new().expect("AppKit requires its main thread");
        // No NSApplication or NSWindow is created. The view remains detached.
        let host = unsafe { NSView::new(mtm) };
        project_switch(&host, false, false);
        project_switch(&host, true, false);
        project_switch(&host, false, true);
        project_switch(&host, true, true);

        // Compare the same AX role/value shape with an AppKit-owned control.
        let native = unsafe { NSSwitch::new(mtm) };
        check_system_switch(&native, false);
        check_system_switch(&native, true);

        if std::env::var_os("SURFACE_APPKIT_WINDOW_GATE").is_some() {
            use std::io::{self, Write as _};
            println!("APPKIT_SWITCH_ASSERTIONS_PASSED");
            io::stdout().flush().unwrap();
            let mut acknowledgment = String::new();
            io::stdin().read_line(&mut acknowledgment).unwrap();
            assert_eq!(acknowledgment, "window-check-complete\n");
        }
    });
}

use std::cell::RefCell;

use surface::{Node, Role};
use surface_app::{Application, Runtime, View, ViewLifetime};

#[derive(Default)]
struct App {
    reject: bool,
    observers: RefCell<Vec<ViewLifetime>>,
}

impl Application for App {
    type Message = bool;

    fn update(&mut self, reject: bool) {
        self.reject = reject;
    }

    fn view(&self) -> View<bool> {
        let mut root = View::new(Node::new(Role::Window, "Window").id("main"));
        self.observers.borrow_mut().push(root.lifetime());
        if self.reject {
            root = root.children([View::new(Node::new(Role::Group, "Duplicate").id("main"))]);
        }
        root
    }
}

#[test]
fn a_lifetime_follows_its_own_candidate_across_rejections_and_replacement() {
    let mut runtime = Runtime::new(App::default()).unwrap();
    for _ in 0..2 {
        assert!(runtime.apply(true).is_err());
        let markers = runtime.app().observers.borrow();
        assert!(markers[0].is_alive());
        assert!(!markers.last().unwrap().is_alive());
    }
    runtime.apply(false).unwrap();
    let markers = runtime.app().observers.borrow().clone();
    assert_eq!(markers.len(), 4);
    assert!(markers[..3].iter().all(|m| !m.is_alive()));
    assert!(markers[3].is_alive());
    drop(runtime);
    assert!(!markers[3].is_alive());
}

#[test]
fn observers_do_not_keep_an_uninstalled_view_alive() {
    let mut view = View::<()>::new(Node::new(Role::Group, "Uninstalled"));
    let first = view.lifetime();
    let second = view.lifetime();
    assert!(first.is_alive() && second.is_alive());
    drop(view);
    assert!(!first.is_alive() && !second.is_alive());
}

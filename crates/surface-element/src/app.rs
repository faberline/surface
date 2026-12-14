use std::cell::RefCell;
use std::rc::Rc;

use surface::{Element, Node, Props, Role};
use surface_app::{Application, Queue, View};
use ui_runtime::MountHandle;

use crate::lower::{lower, ElementMsg, LowerError};
use crate::style::{DefaultResolver, StyleResolver};

/// RAII guard that clears `ui_runtime::set_update_scheduler` on drop.
pub struct SchedulerGuard {
    _private: (),
}

impl Drop for SchedulerGuard {
    fn drop(&mut self) {
        ui_runtime::set_update_scheduler(None);
    }
}

/// Connect `ui_runtime::set_update_scheduler` to a `surface_app::Queue<ElementMsg>`.
///
/// Each scheduled update posts `ElementMsg::Flush` into `queue` without
/// re-entering `Application::update`.
pub fn install_update_scheduler(queue: Queue<ElementMsg>) -> SchedulerGuard {
    ui_runtime::set_update_scheduler(Some(Rc::new(move || {
        queue.post(ElementMsg::Flush);
    })));
    SchedulerGuard { _private: () }
}

/// Connect `ui_runtime::set_update_scheduler` to a `surface_app::Queue<ElementMsg>`
/// and notify a host wake callback (such as `WakeHandle::wake`) on each update.
pub fn install_update_scheduler_with_wake(
    queue: Queue<ElementMsg>,
    wake: impl Fn() + 'static,
) -> SchedulerGuard {
    ui_runtime::set_update_scheduler(Some(Rc::new(move || {
        queue.post(ElementMsg::Flush);
        wake();
    })));
    SchedulerGuard { _private: () }
}

/// `surface_app::Application` adapter over a mounted `ui_runtime::MountHandle`.
pub struct ElementApp<R = DefaultResolver> {
    handle: MountHandle,
    styles: RefCell<R>,
    title: String,
    last_error: RefCell<Option<LowerError>>,
}

impl ElementApp<DefaultResolver> {
    pub fn new(handle: MountHandle) -> Self {
        Self::with_resolver(handle, DefaultResolver)
    }
}

impl<R: StyleResolver> ElementApp<R> {
    pub fn with_resolver(handle: MountHandle, styles: R) -> Self {
        Self {
            handle,
            styles: RefCell::new(styles),
            title: String::new(),
            last_error: RefCell::new(None),
        }
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn handle(&self) -> &MountHandle {
        &self.handle
    }

    pub fn last_lower_error(&self) -> Option<LowerError> {
        self.last_error.borrow().clone()
    }
}

impl<R: StyleResolver + 'static> Application for ElementApp<R> {
    type Message = ElementMsg;

    fn title(&self) -> &str {
        &self.title
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            ElementMsg::Click(id) => {
                let tree = self.handle.snapshot();
                if let Some(cb) = find_props_by_semantic_id(&tree, &id)
                    .and_then(|props| props.on_click().cloned())
                {
                    cb.call(());
                }
                self.handle.flush();
            }
            ElementMsg::Change(id, value) => {
                let tree = self.handle.snapshot();
                if let Some(cb) = find_props_by_semantic_id(&tree, &id)
                    .and_then(|props| props.on_change().cloned())
                {
                    cb.call(value);
                }
                self.handle.flush();
            }
            ElementMsg::Checked(id, checked) => {
                let tree = self.handle.snapshot();
                if let Some(cb) = find_props_by_semantic_id(&tree, &id)
                    .and_then(|props| props.on_checked_change().cloned())
                {
                    cb.call(checked);
                }
                self.handle.flush();
            }
            ElementMsg::Flush => {
                self.handle.flush();
            }
        }
    }

    fn wake(&mut self) {
        self.handle.flush();
    }

    fn view(&self) -> View<Self::Message> {
        let tree = self.handle.snapshot();
        match lower(&tree, &mut *self.styles.borrow_mut()) {
            Ok(view) => {
                *self.last_error.borrow_mut() = None;
                view
            }
            Err(err) => {
                *self.last_error.borrow_mut() = Some(err);
                View::new(Node::new(Role::Group, "").id("root"))
            }
        }
    }
}

fn find_props_by_semantic_id<'a>(root: &'a Element, target_id: &str) -> Option<&'a Props> {
    find_props_at(root, "root", target_id)
}

fn find_props_at<'a>(element: &'a Element, node_id: &str, target_id: &str) -> Option<&'a Props> {
    match element {
        Element::Intrinsic {
            props, children, ..
        } => {
            let semantic_id = props.id().unwrap_or(node_id);
            if semantic_id == target_id {
                return Some(props);
            }
            for (idx, child) in children.iter().enumerate() {
                let child_id = format!("{node_id}/{idx}");
                if let Some(found) = find_props_at(child, &child_id, target_id) {
                    return Some(found);
                }
            }
            None
        }
        Element::Fragment(children) => {
            for (idx, child) in children.iter().enumerate() {
                let child_id = format!("{node_id}/fragment/{idx}");
                if let Some(found) = find_props_at(child, &child_id, target_id) {
                    return Some(found);
                }
            }
            None
        }
        Element::Text(_) | Element::Component(_) | Element::Empty => None,
    }
}

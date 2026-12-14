use std::cell::RefCell;

use surface_app::{Application, Queue, View};
use ui_runtime::MountHandle;

use crate::lower::{ElementMsg, LowerError};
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
pub fn install_update_scheduler(_queue: Queue<ElementMsg>) -> SchedulerGuard {
    todo!("install_update_scheduler not yet implemented")
}

/// Connect `ui_runtime::set_update_scheduler` to a `surface_app::Queue<ElementMsg>`
/// and notify a host wake callback (such as `WakeHandle::wake`) on each update.
pub fn install_update_scheduler_with_wake(
    _queue: Queue<ElementMsg>,
    _wake: impl Fn() + 'static,
) -> SchedulerGuard {
    todo!("install_update_scheduler_with_wake not yet implemented")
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
        let _ = (&self.handle, &self.styles, &self.last_error);
        &self.title
    }

    fn update(&mut self, _message: Self::Message) {
        todo!("ElementApp::update not yet implemented")
    }

    fn wake(&mut self) {
        todo!("ElementApp::wake not yet implemented")
    }

    fn view(&self) -> View<Self::Message> {
        todo!("ElementApp::view not yet implemented")
    }
}

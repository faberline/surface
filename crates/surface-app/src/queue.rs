//! UI-thread messages and pending host requests shared by queue handles.
use crate::{app_requests, scroll_control};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
};

/// Messages posted from inside `update` or from other code on the UI thread.
/// Clone it freely. It is not `Send`; use `WakeHandle` across threads.
pub struct Queue<M> {
    messages: Rc<RefCell<VecDeque<M>>>,
    closing: Rc<Cell<bool>>,
    pub(crate) scroll: scroll_control::Pending,
    pub(crate) requests: app_requests::Pending,
}

impl<M> Clone for Queue<M> {
    fn clone(&self) -> Self {
        Self {
            messages: self.messages.clone(),
            closing: self.closing.clone(),
            scroll: self.scroll.clone(),
            requests: self.requests.clone(),
        }
    }
}

impl<M> Queue<M> {
    pub(crate) fn new() -> Self {
        Self {
            messages: Rc::default(),
            closing: Rc::default(),
            scroll: Rc::default(),
            requests: Rc::default(),
        }
    }

    pub(crate) fn pop(&self) -> Option<M> {
        self.messages.borrow_mut().pop_front()
    }

    #[cfg(feature = "devtools")]
    pub(crate) fn len(&self) -> usize {
        self.messages.borrow().len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.messages.borrow().is_empty()
    }

    pub(crate) fn is_closing(&self) -> bool {
        self.closing.get()
    }

    pub(crate) fn take_close(&self) -> bool {
        self.closing.replace(false)
    }

    /// Queue a message. It runs after the current `update` returns, in
    /// order, and never re-enters `update`. Outside an update it runs on the
    /// next `apply`, `wake` or `flush`.
    pub fn post(&self, message: M) {
        self.messages.borrow_mut().push_back(message);
    }
    /// Ask the host to close the window. It does not call `close_requested`:
    /// the app already decided. The host ends the event loop after the
    /// current update, and the app state is then dropped normally. Called
    /// from inside `close_requested`, it takes effect at once, even if that
    /// hook returns `Cancel`.
    pub fn close(&self) {
        self.closing.set(true);
    }
}

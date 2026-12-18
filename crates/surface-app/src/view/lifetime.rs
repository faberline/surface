//! Non-owning observation of a view's lifetime, independent of its paint and input.

use std::rc::{Rc, Weak};

use crate::View;

/// A marker for one candidate view, including its time in the installed tree.
/// Observers never keep a view alive.
#[derive(Clone, Debug)]
pub struct ViewLifetime(Weak<()>);

impl ViewLifetime {
    /// True while the view is being built, prepared or held by the runtime.
    /// A rejected candidate expires without disturbing the installed view.
    pub fn is_alive(&self) -> bool {
        self.0.strong_count() != 0
    }
}

impl<M> View<M> {
    /// Observe when this view and its bindings are discarded. Repeated calls
    /// observe the same lifetime. No callback runs during paint or disposal.
    pub fn lifetime(&mut self) -> ViewLifetime {
        let marker = self.rare_mut().lifetime.get_or_insert_with(|| Rc::new(()));
        ViewLifetime(Rc::downgrade(marker))
    }
}

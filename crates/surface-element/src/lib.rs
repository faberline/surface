//! Lower `surface::Element` trees into `surface_app::View<ElementMsg>`.

mod app;
mod lower;
mod style;

pub use app::{
    install_update_scheduler, install_update_scheduler_with_wake, ElementApp, SchedulerGuard,
};
pub use lower::{lower, role_from_snapshot, ElementMsg, LowerError};
pub use style::{DefaultResolver, Resolved, StyleResolver};

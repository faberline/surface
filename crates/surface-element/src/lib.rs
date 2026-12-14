//! Lower `surface::Element` trees into `surface_app::View<ElementMsg>`.

mod lower;
mod style;

pub use lower::{lower, role_from_snapshot, ElementMsg, LowerError};
pub use style::{DefaultResolver, Resolved, StyleResolver};

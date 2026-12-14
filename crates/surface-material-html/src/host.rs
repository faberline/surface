//! Host abstraction decoupling component trees from concrete rendering targets.

use std::convert::Infallible;

use crate::node::Node;

/// The program or framework that receives a rendered component tree.
///
/// Use [`Plain`] for standalone server-side HTML rendering. Frameworks such as
/// `weave-surface` implement `Host` with their own view slot and event handler
/// types without adding any dependency from Surface to the framework.
pub trait Host {
    /// Content supplied by the caller, such as a card body or action list.
    type Slot;
    /// Event handler attached to an element in the tree.
    type Handler;
}

/// Standalone host for pure HTML rendering with no runtime event handlers.
///
/// Because `Handler` is [`Infallible`], callers cannot construct a
/// JavaScript-only command button under `Plain`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Plain;

impl Host for Plain {
    type Slot = Vec<Node<Plain>>;
    type Handler = Infallible;
}

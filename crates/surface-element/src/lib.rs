//! Lower `surface::Element` trees into `surface_app::View<ElementMsg>`.

use surface::{Element, Props, Role, Style};
use surface_app::View;

/// Result of resolving an element's style without parsing CSS in Surface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resolved {
    pub style: Style,
    pub dropped: Vec<String>,
}

impl Resolved {
    pub fn new(style: Style) -> Self {
        Self {
            style,
            dropped: Vec::new(),
        }
    }

    pub fn with_dropped(mut self, dropped: Vec<String>) -> Self {
        self.dropped = dropped;
        self
    }
}

/// Resolves an intrinsic element's tag and props into a `surface::Style`.
pub trait StyleResolver {
    fn resolve(&mut self, tag: &str, props: &Props) -> Resolved;
}

/// Default resolver that performs no CSS parsing.
#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultResolver;

impl StyleResolver for DefaultResolver {
    fn resolve(&mut self, _tag: &str, _props: &Props) -> Resolved {
        todo!("DefaultResolver::resolve not yet implemented")
    }
}

/// Messages produced by lowered element views.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ElementMsg {
    Click(String),
    Change(String, String),
    Checked(String, bool),
    Flush,
}

/// Errors returned while lowering an `Element` tree.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LowerError {
    #[error("unexpanded component `{component}` at `{node_id}`")]
    UnexpandedComponent { node_id: String, component: String },
    #[error("duplicate semantic id `{id}`")]
    DuplicateId { id: String },
    #[error("unknown snapshot role `{role}` at `{node_id}`")]
    UnknownRole { node_id: String, role: String },
}

/// Map a `SurfaceSnapshot` role string to a `surface::Role`.
pub fn role_from_snapshot(_node_id: &str, _role: Option<&str>) -> Result<Role, LowerError> {
    todo!("role_from_snapshot not yet implemented")
}

/// Lower an expanded `Element` tree into a `View<ElementMsg>`.
pub fn lower(
    _root: &Element,
    _styles: &mut dyn StyleResolver,
) -> Result<View<ElementMsg>, LowerError> {
    todo!("lower not yet implemented")
}

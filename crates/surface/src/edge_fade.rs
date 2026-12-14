//! Per-edge alpha fade widths for clipped containers.

use serde::{Deserialize, Serialize};

/// Widths in logical pixels over which descendant content fades from
/// transparent (`0.0`) at each container edge to opaque (`1.0`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EdgeFade {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl EdgeFade {
    pub const ZERO: Self = Self::new(0., 0., 0., 0.);

    pub const fn new(left: f32, right: f32, top: f32, bottom: f32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }

    pub const fn horizontal(left: f32, right: f32) -> Self {
        Self::new(left, right, 0., 0.)
    }

    pub const fn vertical(top: f32, bottom: f32) -> Self {
        Self::new(0., 0., top, bottom)
    }

    pub const fn all(width: f32) -> Self {
        Self::new(width, width, width, width)
    }

    /// Every edge width is finite and nonnegative.
    pub fn is_valid(&self) -> bool {
        [self.left, self.right, self.top, self.bottom]
            .into_iter()
            .all(|width| width.is_finite() && width >= 0.)
    }

    /// Valid and fades at least one edge.
    pub fn is_active(&self) -> bool {
        self.is_valid() && (self.left > 0. || self.right > 0. || self.top > 0. || self.bottom > 0.)
    }
}

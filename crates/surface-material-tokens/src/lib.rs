//! Renderer-independent Material 3 design tokens shared by canvas and HTML components.
//!
//! This crate holds plain data only: RGBA colors, HCT tonal-spot schemes,
//! typography scales, corner radii, elevation shadows, motion curves, built-in
//! Material Symbols SVG path data, and shared component measurements.

pub mod color;
pub mod components;
pub mod density;
pub mod elevation;
pub mod motion;
pub mod shape;
pub mod symbols;
pub mod typography;

pub use color::{ColorScheme, ContrastLevel, Rgba, DEFAULT_SEED};
pub use density::{Density, DensityCurve, TargetMode};
pub use elevation::{Elevation, ShadowLayer};
pub use motion::{
    Easing, MotionScheme, MotionSpeed, MotionSpring, MotionTrack, Transition, TYPEAHEAD_TIMEOUT_MS,
};
pub use shape::CornerRadii;
pub use symbols::MaterialSymbol;
pub use typography::{TypeRole, TypeStyle};

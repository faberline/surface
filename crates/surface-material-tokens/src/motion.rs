//! Material 3 motion tokens from androidx `MotionTokens.kt` and `MotionScheme.kt`.
//!
//! Durations are in milliseconds. Easings are CSS-style cubic Beziers.

/// The two Material motion schemes from the pinned AndroidX MotionScheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionScheme {
    /// Recurring, utilitarian motion.
    #[default]
    Standard,
    /// More expressive motion for prominent changes.
    Expressive,
}

/// Relative speed within a motion scheme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionSpeed {
    Fast,
    #[default]
    Default,
    Slow,
}

/// Spatial motion changes geometry; effects motion changes color or opacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MotionTrack {
    Spatial,
    Effects,
}

/// A unit-mass spring preset from the pinned AndroidX Material MotionScheme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSpring {
    pub track: MotionTrack,
    pub stiffness: f32,
    pub damping_ratio: f32,
}

impl MotionScheme {
    /// Return one of the six spring tracks for this scheme.
    pub const fn spring(self, track: MotionTrack, speed: MotionSpeed) -> MotionSpring {
        use MotionScheme::{Expressive, Standard};
        use MotionSpeed::{Default, Fast, Slow};
        use MotionTrack::{Effects, Spatial};
        let (stiffness, damping_ratio) = match (self, track, speed) {
            (Standard, Spatial, Fast) => (1400., 0.9),
            (Standard, Spatial, Default) => (700., 0.9),
            (Standard, Spatial, Slow) => (300., 0.9),
            (Expressive, Spatial, Fast) => (800., 0.6),
            (Expressive, Spatial, Default) => (380., 0.8),
            (Expressive, Spatial, Slow) => (200., 0.8),
            (_, Effects, Fast) => (3800., 1.),
            (_, Effects, Default) => (1600., 1.),
            (_, Effects, Slow) => (800., 1.),
        };
        MotionSpring {
            track,
            stiffness,
            damping_ratio,
        }
    }
}

/// Plain-data timing curve matching CSS `linear` or `cubic-bezier(x1, y1, x2, y2)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Easing {
    #[default]
    Linear,
    CubicBezier(f32, f32, f32, f32),
}

impl Easing {
    /// Format as a CSS timing function value.
    pub fn to_css(self) -> String {
        match self {
            Self::Linear => String::from("linear"),
            Self::CubicBezier(x1, y1, x2, y2) => format!("cubic-bezier({x1}, {y1}, {x2}, {y2})"),
        }
    }
}

/// Duration (ms) and easing curve for a state transition.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transition {
    pub duration_ms: f32,
    pub easing: Easing,
}

impl Transition {
    pub const fn new(duration_ms: f32, easing: Easing) -> Self {
        Self {
            duration_ms,
            easing,
        }
    }
}

pub mod duration {
    pub const SHORT1: f32 = 50.;
    pub const SHORT2: f32 = 100.;
    pub const SHORT3: f32 = 150.;
    pub const SHORT4: f32 = 200.;
    pub const MEDIUM1: f32 = 250.;
    pub const MEDIUM2: f32 = 300.;
    pub const MEDIUM3: f32 = 350.;
    pub const MEDIUM4: f32 = 400.;
    pub const LONG1: f32 = 450.;
    pub const LONG2: f32 = 500.;
    pub const LONG3: f32 = 550.;
    pub const LONG4: f32 = 600.;
    pub const EXTRA_LONG1: f32 = 700.;
    pub const EXTRA_LONG2: f32 = 800.;
    pub const EXTRA_LONG3: f32 = 900.;
    pub const EXTRA_LONG4: f32 = 1000.;
}

pub mod easing {
    use super::Easing;

    pub const EMPHASIZED: Easing = Easing::CubicBezier(0.2, 0., 0., 1.);
    pub const EMPHASIZED_DECELERATE: Easing = Easing::CubicBezier(0.05, 0.7, 0.1, 1.);
    pub const EMPHASIZED_ACCELERATE: Easing = Easing::CubicBezier(0.3, 0., 0.8, 0.15);
    pub const STANDARD: Easing = Easing::CubicBezier(0.2, 0., 0., 1.);
    pub const STANDARD_DECELERATE: Easing = Easing::CubicBezier(0., 0., 0., 1.);
    pub const STANDARD_ACCELERATE: Easing = Easing::CubicBezier(0.3, 0., 1., 1.);
    pub const LEGACY: Easing = Easing::CubicBezier(0.4, 0., 0.2, 1.);
    pub const LEGACY_DECELERATE: Easing = Easing::CubicBezier(0., 0., 0.2, 1.);
    pub const LEGACY_ACCELERATE: Easing = Easing::CubicBezier(0.4, 0., 1., 1.);
    pub const LINEAR: Easing = Easing::Linear;
}

/// Transition used when a component changes state.
pub const STATE_CHANGE: Transition = Transition::new(duration::SHORT4, easing::STANDARD);

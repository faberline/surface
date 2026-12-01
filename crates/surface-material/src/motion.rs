//! Material motion tokens from androidx `MotionTokens.kt` (androidx-main).
//!
//! Durations are in milliseconds. Easings are CSS-style cubic Beziers.
//! Springs are not implemented.
use surface::Transition;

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
    use surface::Easing;

    const EMPHASIZED_JOIN_X: f32 = 0.166666;
    const EMPHASIZED_JOIN_Y: f32 = 0.4;
    const EMPHASIZED_PATH_FIRST: Easing = Easing::CubicBezier(
        0.05 / EMPHASIZED_JOIN_X,
        0.,
        0.133333 / EMPHASIZED_JOIN_X,
        0.06 / EMPHASIZED_JOIN_Y,
    );
    const EMPHASIZED_PATH_SECOND: Easing = Easing::CubicBezier(
        (0.208333 - EMPHASIZED_JOIN_X) / (1. - EMPHASIZED_JOIN_X),
        (0.82 - EMPHASIZED_JOIN_Y) / (1. - EMPHASIZED_JOIN_Y),
        (0.25 - EMPHASIZED_JOIN_X) / (1. - EMPHASIZED_JOIN_X),
        1.,
    );

    /// Samples the Material emphasized path from MDC Android 1.14.0.
    ///
    /// The path is stored as two cubic Bezier segments. Normalize each segment
    /// to the existing Surface cubic easing sampler, then scale its output
    /// around the shared join. Keep this private to the Material crate: the
    /// public Surface easing API continues to use its existing representation.
    pub(crate) fn emphasized_path_sample(progress: f32) -> f32 {
        let x = if progress.is_nan() {
            0.
        } else {
            progress.clamp(0., 1.)
        };
        if x == 0. || x == 1. {
            return x;
        }
        if x <= EMPHASIZED_JOIN_X {
            EMPHASIZED_JOIN_Y * EMPHASIZED_PATH_FIRST.sample(x / EMPHASIZED_JOIN_X)
        } else {
            EMPHASIZED_JOIN_Y
                + (1. - EMPHASIZED_JOIN_Y)
                    * EMPHASIZED_PATH_SECOND
                        .sample((x - EMPHASIZED_JOIN_X) / (1. - EMPHASIZED_JOIN_X))
        }
    }

    /// Material 3 emphasized easing. androidx uses a path here. The cubic is
    /// an approximation of it, so this matches the androidx cubic constant.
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

/// The transition used when a component changes state. This is a Surface
/// choice, not an official Material mapping.
pub const STATE_CHANGE: Transition = Transition::new(duration::SHORT4, easing::STANDARD);

#[cfg(test)]
mod tests {
    use super::easing::emphasized_path_sample;

    #[test]
    fn emphasized_path_matches_independent_reference_samples() {
        for (input, expected) in [
            (0., 0.),
            (0.1, 0.09347987),
            (0.166665, 0.3999898),
            (0.166666, 0.4),
            (0.166667, 0.40001008),
            (0.3, 0.8404686),
            (1., 1.),
        ] {
            let actual = emphasized_path_sample(input);
            assert!(
                (actual - expected).abs() < 0.00001,
                "sample({input}) = {actual}, expected {expected}"
            );
        }
    }

    #[test]
    fn emphasized_path_clamps_and_returns_finite_samples() {
        assert_eq!(emphasized_path_sample(f32::NAN), 0.);
        assert_eq!(emphasized_path_sample(f32::NEG_INFINITY), 0.);
        assert_eq!(emphasized_path_sample(f32::INFINITY), 1.);
        assert_eq!(emphasized_path_sample(-1.), 0.);
        assert_eq!(emphasized_path_sample(2.), 1.);
        let mut previous = 0.;
        for step in 0..=100 {
            let sample = emphasized_path_sample(step as f32 / 100.);
            assert!(sample.is_finite());
            assert!((previous..=1.).contains(&sample));
            previous = sample;
        }
    }
}

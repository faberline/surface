//! Material window size classes for adaptive layouts.
//!
//! Values use the available window's logical dimensions in density-independent
//! pixels (dp), not the physical display size or framebuffer pixels. The host
//! must convert its viewport to dp before classification. The classes describe
//! the current window, so an app should recompute them when it is resized.
//!
//! Breakpoints follow the current Android adaptive window size class table:
//! <https://developer.android.com/develop/adaptive-apps/guides/use-window-size-classes>.

/// Width class of the available application window, in ascending order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WindowWidthSizeClass {
    /// Less than 600 dp.
    Compact,
    /// At least 600 dp and less than 840 dp.
    Medium,
    /// At least 840 dp and less than 1200 dp.
    Expanded,
    /// At least 1200 dp and less than 1600 dp.
    Large,
    /// At least 1600 dp.
    ExtraLarge,
}

impl WindowWidthSizeClass {
    /// Classify a finite, nonnegative width in dp.
    ///
    /// Returns `None` for a negative or non-finite value. Zero is valid because
    /// a window can temporarily have no available space during layout.
    #[must_use]
    pub fn from_dp(width: f32) -> Option<Self> {
        if !width.is_finite() || width < 0. {
            return None;
        }
        Some(if width < 600. {
            Self::Compact
        } else if width < 840. {
            Self::Medium
        } else if width < 1200. {
            Self::Expanded
        } else if width < 1600. {
            Self::Large
        } else {
            Self::ExtraLarge
        })
    }
}

/// Height class of the available application window, in ascending order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WindowHeightSizeClass {
    /// Less than 480 dp.
    Compact,
    /// At least 480 dp and less than 900 dp.
    Medium,
    /// At least 900 dp.
    Expanded,
}

impl WindowHeightSizeClass {
    /// Classify a finite, nonnegative height in dp.
    #[must_use]
    pub fn from_dp(height: f32) -> Option<Self> {
        if !height.is_finite() || height < 0. {
            return None;
        }
        Some(if height < 480. {
            Self::Compact
        } else if height < 900. {
            Self::Medium
        } else {
            Self::Expanded
        })
    }
}

/// Independent width and height classes for the current application window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowSizeClass {
    pub width: WindowWidthSizeClass,
    pub height: WindowHeightSizeClass,
}

impl WindowSizeClass {
    /// Classify logical viewport dimensions in dp.
    ///
    /// Returns `None` if either dimension is negative or non-finite.
    #[must_use]
    pub fn from_dp(width: f32, height: f32) -> Option<Self> {
        Some(Self {
            width: WindowWidthSizeClass::from_dp(width)?,
            height: WindowHeightSizeClass::from_dp(height)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{WindowHeightSizeClass, WindowSizeClass, WindowWidthSizeClass};

    #[test]
    fn height_breakpoints_use_inclusive_lower_bounds() {
        use WindowHeightSizeClass::{Compact, Expanded, Medium};

        for (height, expected) in [
            (0., Compact),
            (479.5, Compact),
            (480., Medium),
            (899.5, Medium),
            (900., Expanded),
            (f32::MAX, Expanded),
        ] {
            assert_eq!(WindowHeightSizeClass::from_dp(height), Some(expected));
        }
    }

    #[test]
    fn classify_width_and_height_independently() {
        assert_eq!(
            WindowSizeClass::from_dp(1600., 479.5),
            Some(WindowSizeClass {
                width: WindowWidthSizeClass::ExtraLarge,
                height: WindowHeightSizeClass::Compact,
            })
        );
        assert_eq!(
            WindowSizeClass::from_dp(320., 900.),
            Some(WindowSizeClass {
                width: WindowWidthSizeClass::Compact,
                height: WindowHeightSizeClass::Expanded,
            })
        );
    }

    #[test]
    fn either_invalid_dimension_rejects_the_combined_class() {
        for value in [-0.25, f32::NEG_INFINITY, f32::INFINITY, f32::NAN] {
            assert_eq!(WindowHeightSizeClass::from_dp(value), None);
            assert_eq!(WindowSizeClass::from_dp(840., value), None);
            assert_eq!(WindowSizeClass::from_dp(value, 480.), None);
        }
    }
}

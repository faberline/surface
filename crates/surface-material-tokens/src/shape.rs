//! Material 3 shape corner radius tokens from androidx `ShapeTokens.kt` (androidx-main).

/// Per-corner radii in logical pixels (top-left, top-right, bottom-right, bottom-left).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerRadii {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl CornerRadii {
    /// Sentinel radius for fully rounded (pill / circle) corners, matching `surface::Corners::FULL_RADIUS`.
    pub const FULL_RADIUS: f32 = f32::MAX;

    pub const fn new(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    pub const fn all(radius: f32) -> Self {
        Self::new(radius, radius, radius, radius)
    }

    pub const fn top(radius: f32) -> Self {
        Self::new(radius, radius, 0., 0.)
    }

    pub const fn bottom(radius: f32) -> Self {
        Self::new(0., 0., radius, radius)
    }

    /// Left side in a left-to-right layout.
    pub const fn start(radius: f32) -> Self {
        Self::new(radius, 0., 0., radius)
    }

    /// Right side in a left-to-right layout.
    pub const fn end(radius: f32) -> Self {
        Self::new(0., radius, radius, 0.)
    }

    pub const fn full() -> Self {
        Self::all(Self::FULL_RADIUS)
    }

    pub const fn is_full(self) -> bool {
        self.top_left == Self::FULL_RADIUS
            && self.top_right == Self::FULL_RADIUS
            && self.bottom_right == Self::FULL_RADIUS
            && self.bottom_left == Self::FULL_RADIUS
    }
}

pub const RADIUS_NONE: f32 = 0.;
pub const RADIUS_EXTRA_SMALL: f32 = 4.;
pub const RADIUS_SMALL: f32 = 8.;
pub const RADIUS_MEDIUM: f32 = 12.;
pub const RADIUS_LARGE: f32 = 16.;
pub const RADIUS_LARGE_INCREASED: f32 = 20.;
pub const RADIUS_EXTRA_LARGE: f32 = 28.;
pub const RADIUS_EXTRA_LARGE_INCREASED: f32 = 32.;
pub const RADIUS_EXTRA_EXTRA_LARGE: f32 = 48.;
/// Large finite pill radius suitable for CSS `border-radius`.
pub const RADIUS_FULL_CSS: f32 = 9999.;

pub const NONE: CornerRadii = CornerRadii::all(RADIUS_NONE);
pub const EXTRA_SMALL: CornerRadii = CornerRadii::all(RADIUS_EXTRA_SMALL);
pub const EXTRA_SMALL_TOP: CornerRadii = CornerRadii::top(RADIUS_EXTRA_SMALL);
pub const SMALL: CornerRadii = CornerRadii::all(RADIUS_SMALL);
pub const MEDIUM: CornerRadii = CornerRadii::all(RADIUS_MEDIUM);
pub const LARGE: CornerRadii = CornerRadii::all(RADIUS_LARGE);
pub const LARGE_TOP: CornerRadii = CornerRadii::top(RADIUS_LARGE);
pub const LARGE_START: CornerRadii = CornerRadii::start(RADIUS_LARGE);
pub const LARGE_END: CornerRadii = CornerRadii::end(RADIUS_LARGE);
pub const LARGE_INCREASED: CornerRadii = CornerRadii::all(RADIUS_LARGE_INCREASED);
pub const EXTRA_LARGE: CornerRadii = CornerRadii::all(RADIUS_EXTRA_LARGE);
pub const EXTRA_LARGE_TOP: CornerRadii = CornerRadii::top(RADIUS_EXTRA_LARGE);
pub const EXTRA_LARGE_INCREASED: CornerRadii = CornerRadii::all(RADIUS_EXTRA_LARGE_INCREASED);
pub const EXTRA_EXTRA_LARGE: CornerRadii = CornerRadii::all(RADIUS_EXTRA_EXTRA_LARGE);
pub const FULL: CornerRadii = CornerRadii::full();

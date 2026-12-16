//! Shared numeric constants for Material 3 Communication & Data families:
//! `badges`, `banner`, `snackbar`, `progress-indicators`, `loading-indicator`,
//! and `table`.

/// Shared measurements for Material 3 Badges (`badges`).
pub mod badge {
    use crate::{shape, typography::TypeRole};

    pub const DOT_SIZE: f32 = 6.;
    pub const LABEL_HEIGHT: f32 = 16.;
    pub const MIN_VISUAL_HEIGHT: f32 = LABEL_HEIGHT;
    pub const LABEL_MIN_WIDTH: f32 = 16.;
    pub const LABEL_PADDING_INLINE: f32 = 4.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;

    pub const LABEL_HORIZONTAL_OVERLAP: f32 = 12.;
    pub const LABEL_VERTICAL_OVERLAP: f32 = 14.;
    pub const NAVIGATION_LABEL_VERTICAL_OVERLAP: f32 = 4.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelSmall;
}

/// Shared measurements for Material 3 Banners (`banner`).
pub mod banner {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 52.;
    pub const MIN_VISUAL_HEIGHT: f32 = 36.;
    /// Single-line banner height per density step (MD3 UX contract #34).
    pub const DENSITY_HEIGHT: crate::DensityCurve = crate::DensityCurve::new(52., 48., 44., 36.);

    pub const PADDING_INLINE: f32 = 16.;
    pub const MIN_PADDING_INLINE: f32 = 12.;
    pub const PADDING_BLOCK: f32 = 10.;
    pub const MIN_PADDING_BLOCK: f32 = 6.;
    pub const GAP: f32 = 12.;
    pub const ACTION_GAP: f32 = 8.;
    pub const ICON_SIZE: f32 = 24.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;
    pub const BORDER_WIDTH: f32 = 1.;

    pub const MESSAGE_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
    pub const ACTION_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 Snackbars (`snackbar`).
pub mod snackbar {
    use crate::{shape, typography::TypeRole};

    pub const SINGLE_LINE_HEIGHT: f32 = 48.;
    pub const MIN_VISUAL_HEIGHT: f32 = 36.;
    pub const TWO_LINE_HEIGHT: f32 = 68.;
    pub const TWO_LINE_MIN_VISUAL_HEIGHT: f32 = 56.;

    pub const MIN_WIDTH: f32 = 288.;
    pub const MAX_WIDTH: f32 = 600.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
    pub const PADDING_INLINE: f32 = 16.;
    pub const END_PADDING: f32 = 8.;
    pub const CONTROL_GAP: f32 = 8.;
    pub const CLOSE_ICON_SIZE: f32 = 24.;

    pub const MESSAGE_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
    pub const ACTION_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 Progress Indicators and Expressive
/// Loading Indicators (`progress-indicators`, `loading-indicator`).
pub mod progress {
    use crate::shape;

    pub const LINEAR_TRACK_HEIGHT: f32 = 4.;
    pub const LINEAR_STOP_INDICATOR_SIZE: f32 = 4.;
    pub const LINEAR_GAP: f32 = 4.;
    pub const LINEAR_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;

    pub const CIRCULAR_SIZE: f32 = 48.;
    pub const CIRCULAR_MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const CIRCULAR_STROKE_WIDTH: f32 = 4.;

    pub const LOADING_SIZE: f32 = 48.;
    pub const LOADING_MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const LOADING_CONTAINED_SIZE: f32 = 48.;
    pub const LOADING_SHAPE_SIZE: f32 = 38.;
    pub const LOADING_SHAPE_COUNT: usize = 7;
    pub const LOADING_MORPH_DURATION_MS: f32 = 650.;
}

/// Shared measurements for Material 3 Data Tables (`table`).
pub mod table {
    use crate::{shape, typography::TypeRole};

    pub const HEADER_HEIGHT: f32 = 56.;
    pub const HEADER_MIN_VISUAL_HEIGHT: f32 = 36.;
    pub const ROW_HEIGHT: f32 = 52.;
    pub const MIN_VISUAL_HEIGHT: f32 = 36.;
    /// Body row height per density step (MD3 UX contract #38).
    pub const ROW_DENSITY_HEIGHT: crate::DensityCurve =
        crate::DensityCurve::new(52., 48., 40., 36.);
    /// Header row height per density step (MD3 UX contract #38).
    pub const HEADER_DENSITY_HEIGHT: crate::DensityCurve =
        crate::DensityCurve::new(56., 52., 44., 36.);

    pub const CELL_PADDING_INLINE: f32 = 16.;
    pub const MIN_CELL_PADDING_INLINE: f32 = 10.;
    pub const CELL_PADDING_BLOCK: f32 = 8.;
    pub const MIN_CELL_PADDING_BLOCK: f32 = 4.;
    pub const CHECKBOX_COLUMN_WIDTH: f32 = 48.;
    pub const SORT_ICON_SIZE: f32 = 18.;
    pub const BORDER_WIDTH: f32 = 1.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;

    pub const HEADER_TYPE_ROLE: TypeRole = TypeRole::TitleSmall;
    pub const CELL_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
}

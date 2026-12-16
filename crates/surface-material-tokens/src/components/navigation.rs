//! Shared numeric constants for Material 3 Navigation & Bar families:
//! `app-bars`, `navigation-bar`, `navigation-rail`, `navigation-drawer`,
//! `tabs`, and `toolbars`.

/// Shared measurements for Material 3 Top App Bars (`app-bars`).
pub mod app_bar {
    use crate::typography::TypeRole;

    pub const SMALL_HEIGHT: f32 = 64.;
    pub const SMALL_MIN_VISUAL_HEIGHT: f32 = 48.;
    /// Small top app bar height per density step (MD3 UX contract #27).
    pub const SMALL_DENSITY_HEIGHT: crate::DensityCurve =
        crate::DensityCurve::new(64., 60., 56., 48.);
    pub const MIN_VISUAL_HEIGHT: f32 = SMALL_MIN_VISUAL_HEIGHT;

    pub const MEDIUM_HEIGHT: f32 = 112.;
    pub const MEDIUM_MIN_VISUAL_HEIGHT: f32 = 96.;
    pub const LARGE_HEIGHT: f32 = 152.;
    pub const LARGE_MIN_VISUAL_HEIGHT: f32 = 128.;

    pub const PADDING_INLINE: f32 = 4.;
    pub const TITLE_PADDING_INLINE: f32 = 16.;
    pub const ACTION_GAP: f32 = 4.;
    pub const ICON_SIZE: f32 = 24.;
    pub const CONTROL_SIZE: f32 = 48.;

    pub const SMALL_TITLE_TYPE_ROLE: TypeRole = TypeRole::TitleLarge;
    pub const MEDIUM_TITLE_TYPE_ROLE: TypeRole = TypeRole::HeadlineSmall;
    pub const LARGE_TITLE_TYPE_ROLE: TypeRole = TypeRole::HeadlineMedium;
}

/// Shared measurements for Material 3 Navigation Bars (`navigation-bar`).
pub mod nav_bar {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 80.;
    pub const MIN_VISUAL_HEIGHT: f32 = 56.;
    pub const HORIZONTAL_HEIGHT: f32 = 64.;
    pub const HORIZONTAL_MIN_VISUAL_HEIGHT: f32 = 48.;

    pub const INDICATOR_WIDTH: f32 = 64.;
    pub const INDICATOR_HEIGHT: f32 = 32.;
    pub const INDICATOR_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const ICON_SIZE: f32 = 24.;
    pub const ITEM_GAP: f32 = 4.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelMedium;
}

/// Shared measurements for Material 3 Navigation Rails (`navigation-rail`).
pub mod nav_rail {
    use crate::{shape, typography::TypeRole};

    pub const COLLAPSED_WIDTH: f32 = 80.;
    pub const EXPANDED_MIN_WIDTH: f32 = 220.;
    pub const EXPANDED_MAX_WIDTH: f32 = 360.;

    pub const ITEM_HEIGHT: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
    /// Rail item height per density step (MD3 UX contract #29).
    pub const ITEM_DENSITY_HEIGHT: crate::DensityCurve =
        crate::DensityCurve::new(56., 52., 48., 40.);
    pub const ITEM_GAP: f32 = 12.;
    pub const PADDING_BLOCK: f32 = 12.;

    pub const INDICATOR_WIDTH: f32 = 56.;
    pub const INDICATOR_HEIGHT: f32 = 32.;
    pub const INDICATOR_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const ICON_SIZE: f32 = 24.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelMedium;
}

/// Shared measurements for Material 3 Navigation Drawers (`navigation-drawer`).
pub mod nav_drawer {
    use crate::{shape, typography::TypeRole};

    pub const WIDTH: f32 = 360.;
    pub const MIN_WIDTH: f32 = 256.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_LARGE;

    pub const ITEM_HEIGHT: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 36.;
    /// Drawer item height per density step (MD3 UX contract #30).
    pub const ITEM_DENSITY_HEIGHT: crate::DensityCurve =
        crate::DensityCurve::new(56., 52., 44., 36.);
    pub const ITEM_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const PADDING_INLINE: f32 = 12.;
    pub const ITEM_PADDING_INLINE: f32 = 16.;
    pub const ITEM_GAP: f32 = 12.;
    pub const ICON_SIZE: f32 = 24.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 Tabs (`tabs`).
pub mod tabs {
    use crate::typography::TypeRole;

    pub const HEIGHT: f32 = 48.;
    pub const MIN_VISUAL_HEIGHT: f32 = 36.;
    pub const ICON_LABEL_HEIGHT: f32 = 64.;
    pub const ICON_LABEL_MIN_VISUAL_HEIGHT: f32 = 52.;

    pub const PADDING_INLINE: f32 = 16.;
    pub const MIN_PADDING_INLINE: f32 = 12.;
    pub const GAP: f32 = 8.;
    pub const ICON_SIZE: f32 = 24.;

    pub const PRIMARY_INDICATOR_HEIGHT: f32 = 3.;
    pub const PRIMARY_INDICATOR_CORNER_RADIUS: f32 = 3.;
    pub const SECONDARY_INDICATOR_HEIGHT: f32 = 2.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::TitleSmall;
}

/// Shared measurements for Material 3 Docked and Floating Toolbars (`toolbars`).
pub mod toolbar {
    use crate::shape;

    pub const DOCKED_HEIGHT: f32 = 64.;
    pub const FLOATING_HEIGHT: f32 = 64.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
    /// Toolbar container size per density step (MD3 UX contract #32).
    pub const DENSITY_HEIGHT: crate::DensityCurve = crate::DensityCurve::new(64., 56., 48., 40.);

    pub const FLOATING_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const DOCKED_PADDING_INLINE: f32 = 16.;
    pub const FLOATING_PADDING: f32 = 8.;
    pub const ACTION_GAP: f32 = 4.;
    pub const FAB_GAP: f32 = 8.;
    pub const BUTTON_SIZE: f32 = 40.;
    pub const ICON_SIZE: f32 = 24.;
}

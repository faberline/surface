//! Shared numeric constants for Material 3 Action families:
//! `buttons`, `icon-buttons`, `segmented-buttons`, `button-groups`,
//! `split-button`, `floating-action-button`, `extended-fab`, and `fab-menu`.

/// Shared measurements for Expressive and Baseline buttons.
pub mod button {
    use crate::typography::TypeRole;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct ButtonSizeMetrics {
        pub min_height: f32,
        pub side_padding: f32,
        pub icon_size: f32,
        pub gap: f32,
        pub square_corner: f32,
        pub pressed_corner: f32,
        pub border_width: f32,
        pub type_role: TypeRole,
    }

    pub const EXTRA_SMALL: ButtonSizeMetrics = ButtonSizeMetrics {
        min_height: 32.,
        side_padding: 12.,
        icon_size: 20.,
        gap: 4.,
        square_corner: 12.,
        pressed_corner: 8.,
        border_width: 1.,
        type_role: TypeRole::LabelLarge,
    };

    pub const SMALL: ButtonSizeMetrics = ButtonSizeMetrics {
        min_height: 40.,
        side_padding: 16.,
        icon_size: 20.,
        gap: 8.,
        square_corner: 12.,
        pressed_corner: 8.,
        border_width: 1.,
        type_role: TypeRole::LabelLarge,
    };

    pub const MEDIUM: ButtonSizeMetrics = ButtonSizeMetrics {
        min_height: 56.,
        side_padding: 24.,
        icon_size: 24.,
        gap: 8.,
        square_corner: 16.,
        pressed_corner: 12.,
        border_width: 1.,
        type_role: TypeRole::TitleMedium,
    };

    pub const LARGE: ButtonSizeMetrics = ButtonSizeMetrics {
        min_height: 96.,
        side_padding: 48.,
        icon_size: 32.,
        gap: 12.,
        square_corner: 28.,
        pressed_corner: 16.,
        border_width: 2.,
        type_role: TypeRole::HeadlineSmall,
    };

    pub const EXTRA_LARGE: ButtonSizeMetrics = ButtonSizeMetrics {
        min_height: 136.,
        side_padding: 64.,
        icon_size: 40.,
        gap: 16.,
        square_corner: 28.,
        pressed_corner: 16.,
        border_width: 3.,
        type_role: TypeRole::HeadlineLarge,
    };

    /// Minimum safe visual height under density clamping (Small & ExtraSmall).
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const XS_MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const SM_MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MD_MIN_VISUAL_HEIGHT: f32 = 44.;
    pub const LG_MIN_VISUAL_HEIGHT: f32 = 84.;
    pub const XL_MIN_VISUAL_HEIGHT: f32 = 124.;

    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;
    pub const FOCUS_WIDTH: f32 = crate::components::state::FOCUS_RING_WIDTH;
    pub const FOCUS_GAP: f32 = crate::components::state::FOCUS_RING_GAP;
    pub const FOCUS_OUTSET: f32 = crate::components::state::FOCUS_RING_OUTSET;
    pub const HOVER_ALPHA: u8 = crate::components::state::HOVER_ALPHA;
    pub const ACTIVE_ALPHA: u8 = crate::components::state::PRESSED_ALPHA;

    pub const BASELINE_MIN_HEIGHT: f32 = 40.;
    pub const BASELINE_ICON_SIZE: f32 = 18.;
    pub const BASELINE_GAP: f32 = 8.;
    pub const BASELINE_BORDER_WIDTH: f32 = 1.;
    pub const BASELINE_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
    pub const BASELINE_TEXT_ICON_PADDING: f32 = 12.;
    pub const BASELINE_TEXT_LABEL_WITH_ICON_PADDING: f32 = 16.;
    pub const BASELINE_TEXT_LABEL_ONLY_PADDING: f32 = 12.;
    pub const BASELINE_ICON_PADDING: f32 = 16.;
    pub const BASELINE_LABEL_PADDING: f32 = 24.;

    pub const EXPRESSIVE_DISABLED_FILL_ALPHA: u8 = 26;
    pub const EXPRESSIVE_DISABLED_FILL_OPACITY: f32 = 0.10;
    pub const BASELINE_DISABLED_FILL_ALPHA: u8 = 31;
    pub const BASELINE_DISABLED_FILL_OPACITY: f32 = 0.12;
    pub const BASELINE_DISABLED_OUTLINE_ALPHA: u8 = 31;
    pub const DISABLED_INK_ALPHA: u8 = 97;
    pub const DISABLED_INK_OPACITY: f32 = 0.38;

    pub const CORNER_SPRING_STIFFNESS: f32 = 800.;
    pub const CORNER_SPRING_DAMPING_RATIO: f32 = 0.6;
}

/// Shared measurements for Material 3 Icon Buttons (`icon-buttons`).
pub mod icon_button {
    use crate::shape;

    pub const HEIGHT: f32 = 40.;
    pub const WIDTH: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const XS_SIZE: f32 = 32.;
    pub const XS_MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const XS_ICON_SIZE: f32 = 20.;
    pub const XS_SQUARE_CORNER: f32 = shape::RADIUS_MEDIUM;
    pub const XS_PRESSED_CORNER: f32 = shape::RADIUS_SMALL;

    pub const SM_SIZE: f32 = 40.;
    pub const SM_MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const SM_ICON_SIZE: f32 = 24.;
    pub const SM_SQUARE_CORNER: f32 = shape::RADIUS_MEDIUM;
    pub const SM_PRESSED_CORNER: f32 = shape::RADIUS_SMALL;

    pub const MD_SIZE: f32 = 56.;
    pub const MD_MIN_VISUAL_HEIGHT: f32 = 44.;
    pub const MD_ICON_SIZE: f32 = 24.;
    pub const MD_SQUARE_CORNER: f32 = shape::RADIUS_LARGE;
    pub const MD_PRESSED_CORNER: f32 = shape::RADIUS_MEDIUM;

    pub const LG_SIZE: f32 = 96.;
    pub const LG_MIN_VISUAL_HEIGHT: f32 = 84.;
    pub const LG_ICON_SIZE: f32 = 32.;
    pub const LG_SQUARE_CORNER: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const LG_PRESSED_CORNER: f32 = shape::RADIUS_LARGE;

    pub const XL_SIZE: f32 = 136.;
    pub const XL_MIN_VISUAL_HEIGHT: f32 = 124.;
    pub const XL_ICON_SIZE: f32 = 40.;
    pub const XL_SQUARE_CORNER: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const XL_PRESSED_CORNER: f32 = shape::RADIUS_LARGE;

    pub const ICON_SIZE: f32 = 24.;
    pub const BORDER_WIDTH: f32 = 1.;
    pub const ROUND_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
}

/// Shared measurements for Material 3 Segmented Buttons (`segmented-buttons`).
pub mod segmented_button {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const BORDER_WIDTH: f32 = 1.;
    pub const PADDING_INLINE: f32 = 12.;
    pub const MIN_PADDING_INLINE: f32 = 8.;
    pub const PADDING_BLOCK: f32 = 10.;
    pub const GAP: f32 = 8.;
    pub const ICON_SIZE: f32 = 18.;

    pub const OUTER_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const INNER_CORNER_RADIUS: f32 = shape::RADIUS_NONE;
    pub const PRESSED_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 Expressive Button Groups (`button-groups`).
pub mod button_group {
    use crate::shape;

    pub const HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const STANDARD_GAP: f32 = 8.;
    pub const CONNECTED_GAP: f32 = 2.;

    pub const OUTER_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const CONNECTED_INNER_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;
    pub const SELECTED_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const PRESSED_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
}

/// Shared measurements for Material 3 Expressive Split Buttons (`split-button`).
pub mod split_button {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const GAP: f32 = 2.;

    pub const LEADING_PADDING_START: f32 = 16.;
    pub const LEADING_PADDING_END: f32 = 12.;
    pub const TRAILING_WIDTH: f32 = 40.;
    pub const TRAILING_MIN_WIDTH: f32 = 32.;
    pub const ICON_SIZE: f32 = 20.;
    pub const CHEVRON_SIZE: f32 = 20.;

    pub const OUTER_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const INNER_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
    pub const PRESSED_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 FABs, Extended FABs, and FAB Menus
/// (`floating-action-button`, `extended-fab`, `fab-menu`).
pub mod fab {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 56.;
    pub const WIDTH: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 48.;
    pub const ICON_SIZE: f32 = 24.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_LARGE;

    pub const SMALL_SIZE: f32 = 40.;
    pub const SMALL_MIN_VISUAL_HEIGHT: f32 = 36.;
    pub const SMALL_ICON_SIZE: f32 = 24.;
    pub const SMALL_CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;

    pub const MEDIUM_SIZE: f32 = 80.;
    pub const MEDIUM_MIN_VISUAL_HEIGHT: f32 = 68.;
    pub const MEDIUM_ICON_SIZE: f32 = 28.;
    pub const MEDIUM_CORNER_RADIUS: f32 = shape::RADIUS_LARGE_INCREASED;

    pub const LARGE_SIZE: f32 = 96.;
    pub const LARGE_MIN_VISUAL_HEIGHT: f32 = 84.;
    pub const LARGE_ICON_SIZE: f32 = 36.;
    pub const LARGE_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;

    pub const EXTENDED_HEIGHT: f32 = 56.;
    pub const EXTENDED_MIN_VISUAL_HEIGHT: f32 = 44.;
    pub const EXTENDED_MIN_WIDTH: f32 = 80.;
    pub const EXTENDED_PADDING_INLINE: f32 = 16.;
    pub const EXTENDED_MIN_PADDING_INLINE: f32 = 12.;
    pub const EXTENDED_GAP: f32 = 12.;
    pub const EXTENDED_ICON_SIZE: f32 = 24.;
    pub const EXTENDED_CORNER_RADIUS: f32 = shape::RADIUS_LARGE;
    pub const EXTENDED_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;

    pub const MENU_ITEM_HEIGHT: f32 = 56.;
    pub const MENU_ITEM_MIN_VISUAL_HEIGHT: f32 = 44.;
    pub const MENU_ITEM_PADDING_INLINE: f32 = 24.;
    pub const MENU_ITEM_GAP: f32 = 8.;
    pub const MENU_STACK_GAP: f32 = 4.;
    pub const MENU_ITEM_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const MENU_ICON_SIZE: f32 = 24.;
}

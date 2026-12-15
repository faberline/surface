//! Shared numeric constants for Material 3 components (Button, Text field, Card,
//! focus ring, and state layers).

/// Shared accessibility, focus ring, and state-layer constants.
pub mod state {
    pub const MIN_TOUCH_TARGET: f32 = 48.;
    pub const FOCUS_RING_WIDTH: f32 = 3.;
    pub const FOCUS_RING_GAP: f32 = 2.;
    pub const FOCUS_RING_OUTSET: f32 = FOCUS_RING_WIDTH + FOCUS_RING_GAP;

    pub const HOVER_ALPHA: u8 = 20;
    pub const HOVER_OPACITY: f32 = 0.08;
    pub const FOCUS_ALPHA: u8 = 26;
    pub const FOCUS_OPACITY: f32 = 0.10;
    pub const PRESSED_ALPHA: u8 = 26;
    pub const PRESSED_OPACITY: f32 = 0.10;
    pub const DRAGGED_ALPHA: u8 = 41;
    pub const DRAGGED_OPACITY: f32 = 0.16;

    pub const DISABLED_CONTENT_ALPHA: u8 = 97;
    pub const DISABLED_CONTENT_OPACITY: f32 = 0.38;
    pub const DISABLED_CONTAINER_ALPHA: u8 = 31;
    pub const DISABLED_CONTAINER_OPACITY: f32 = 0.12;
}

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

    pub const MIN_TARGET: f32 = super::state::MIN_TOUCH_TARGET;
    pub const FOCUS_WIDTH: f32 = super::state::FOCUS_RING_WIDTH;
    pub const FOCUS_GAP: f32 = super::state::FOCUS_RING_GAP;
    pub const FOCUS_OUTSET: f32 = super::state::FOCUS_RING_OUTSET;
    pub const HOVER_ALPHA: u8 = super::state::HOVER_ALPHA;
    pub const ACTIVE_ALPHA: u8 = super::state::PRESSED_ALPHA;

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

/// Shared measurements for Outlined and Filled text fields.
pub mod text_field {
    use crate::{shape, typography::TypeRole};

    pub const FACE_MIN_HEIGHT: f32 = 56.;
    pub const DEFAULT_WIDTH: f32 = 280.;
    pub const SIDE_PADDING: f32 = 16.;
    pub const LEADING_ICON_START_PADDING: f32 = 12.;
    pub const LEADING_ICON_INSET: f32 = 52.;
    pub const ICON_SIZE: f32 = 24.;
    pub const ACTION_SIZE: f32 = 48.;
    pub const ERROR_ACTION_GAP: f32 = 8.;
    pub const AFFIX_GAP: f32 = 2.;
    pub const MIN_VALUE_WIDTH: f32 = 48.;
    pub const FILLED_VERTICAL_PADDING: f32 = 8.;

    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
    pub const NOTCH_PADDING: f32 = 4.;
    pub const BORDER_WIDTH_REST: f32 = 1.;
    pub const BORDER_WIDTH_FOCUSED: f32 = 3.;

    pub const SUPPORTING_TOP_GAP: f32 = 4.;
    pub const SUPPORTING_COUNTER_GAP: f32 = 16.;
    pub const MIN_HELP_WIDTH: f32 = 48.;

    pub const VALUE_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
    pub const FLOATING_LABEL_TYPE_ROLE: TypeRole = TypeRole::BodySmall;
    pub const SUPPORTING_TYPE_ROLE: TypeRole = TypeRole::BodySmall;

    pub const FILLED_DISABLED_CONTAINER_ALPHA: u8 = 10;
    pub const FILLED_DISABLED_CONTAINER_OPACITY: f32 = 0.04;
    pub const FILLED_HOVER_ALPHA: u8 = 20;
    pub const OUTLINED_DISABLED_BORDER_ALPHA: u8 = 31;
    pub const FILLED_DISABLED_INDICATOR_ALPHA: u8 = 97;
    pub const DISABLED_TEXT_ALPHA: u8 = 97;
}

/// Shared measurements for Elevated, Filled, and Outlined cards.
pub mod card {
    use crate::{shape, typography::TypeRole};

    pub const CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;
    pub const CONTENT_PADDING: f32 = 16.;
    pub const CONTENT_GAP: f32 = 8.;
    pub const HEADING_GAP: f32 = 4.;
    pub const MIN_TOUCH_SIZE: f32 = super::state::MIN_TOUCH_TARGET;
    pub const BORDER_WIDTH: f32 = 1.;
    pub const SELECTION_SIZE: f32 = 24.;

    pub const DISABLED_INK_OPACITY: f32 = super::state::DISABLED_CONTENT_OPACITY;
    pub const DISABLED_OUTLINE_OPACITY: f32 = super::state::DISABLED_CONTAINER_OPACITY;
    pub const FOCUS_WIDTH: f32 = super::state::FOCUS_RING_WIDTH;
    pub const FOCUS_GAP: f32 = super::state::FOCUS_RING_GAP;
    pub const FOCUS_OUTSET: f32 = super::state::FOCUS_RING_OUTSET;
    pub const HOVER_ALPHA: u8 = super::state::HOVER_ALPHA;
    pub const ACTIVE_ALPHA: u8 = super::state::PRESSED_ALPHA;
    pub const DRAG_ALPHA: u8 = super::state::DRAGGED_ALPHA;

    pub const TITLE_TYPE_ROLE: TypeRole = TypeRole::TitleLarge;
    pub const SUBTITLE_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
    pub const SUPPORTING_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
}

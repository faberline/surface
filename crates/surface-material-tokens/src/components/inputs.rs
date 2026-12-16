//! Shared numeric constants for Material 3 Selection & Input families:
//! `text-fields`, `checkbox`, `radio-button`, `switch`, `select`, `sliders`,
//! `chips`, and `scroll-fields`.

/// Shared measurements for Outlined and Filled text fields.
pub mod text_field {
    use crate::{shape, typography::TypeRole};

    pub const FACE_MIN_HEIGHT: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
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

/// Shared measurements for Material 3 Checkboxes (`checkbox`).
pub mod checkbox {
    pub const ROW_HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const BOX_SIZE: f32 = 18.;
    pub const BOX_CORNER_RADIUS: f32 = 2.;
    pub const OUTLINE_WIDTH: f32 = 2.;
    pub const STATE_LAYER_SIZE: f32 = 40.;
    pub const LABEL_GAP: f32 = 8.;
}

/// Shared measurements for Material 3 Radio Buttons (`radio-button`).
pub mod radio {
    pub const ROW_HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const RING_SIZE: f32 = 20.;
    pub const RING_STROKE_WIDTH: f32 = 2.;
    pub const DOT_SIZE: f32 = 10.;
    pub const STATE_LAYER_SIZE: f32 = 40.;
    pub const LABEL_GAP: f32 = 8.;
}

/// Shared measurements for Material 3 Switches (`switch`).
pub mod switch {
    use crate::shape;

    pub const ROW_HEIGHT: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const TRACK_WIDTH: f32 = 52.;
    pub const TRACK_HEIGHT: f32 = 32.;
    pub const TRACK_OUTLINE_WIDTH: f32 = 2.;
    pub const TRACK_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;

    pub const THUMB_OFF_DIAMETER: f32 = 16.;
    pub const THUMB_ON_DIAMETER: f32 = 24.;
    pub const THUMB_PRESSED_DIAMETER: f32 = 28.;
    pub const ICON_SIZE: f32 = 16.;
    pub const STATE_LAYER_SIZE: f32 = 40.;
    pub const LABEL_GAP: f32 = 12.;
}

/// Shared measurements for Material 3 Exposed Dropdown Menus (`select`).
pub mod select {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = super::text_field::FACE_MIN_HEIGHT;
    pub const MIN_VISUAL_HEIGHT: f32 = super::text_field::MIN_VISUAL_HEIGHT;
    pub const DEFAULT_WIDTH: f32 = super::text_field::DEFAULT_WIDTH;

    pub const PADDING_INLINE: f32 = 16.;
    pub const ICON_SIZE: f32 = 24.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
    pub const BORDER_WIDTH_REST: f32 = 1.;
    pub const BORDER_WIDTH_FOCUSED: f32 = 3.;

    pub const OPTION_HEIGHT: f32 = 48.;
    pub const OPTION_MIN_VISUAL_HEIGHT: f32 = 32.;

    pub const VALUE_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::BodySmall;
}

/// Shared measurements for Material 3 Sliders (`sliders`).
pub mod slider {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 44.;
    pub const MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const TRACK_HEIGHT: f32 = 16.;
    pub const TRACK_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;
    pub const HANDLE_WIDTH: f32 = 4.;
    pub const HANDLE_PRESSED_WIDTH: f32 = 2.;
    pub const HANDLE_HEIGHT: f32 = 44.;
    pub const HANDLE_MIN_HEIGHT: f32 = 32.;
    pub const HANDLE_GAP: f32 = 6.;

    pub const STOP_INDICATOR_SIZE: f32 = 4.;
    pub const VALUE_INDICATOR_HEIGHT: f32 = 44.;
    pub const VALUE_INDICATOR_MIN_WIDTH: f32 = 48.;
    pub const VALUE_INDICATOR_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;

    pub const VALUE_TYPE_ROLE: TypeRole = TypeRole::LabelMedium;
}

/// Shared measurements for Material 3 Chips (`chips`).
pub mod chip {
    use crate::{shape, typography::TypeRole};

    pub const HEIGHT: f32 = 32.;
    pub const MIN_VISUAL_HEIGHT: f32 = 28.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const CORNER_RADIUS: f32 = shape::RADIUS_SMALL;
    pub const BORDER_WIDTH: f32 = 1.;
    pub const ICON_SIZE: f32 = 18.;
    pub const AVATAR_SIZE: f32 = 24.;
    pub const GAP: f32 = 8.;
    pub const EXPRESSIVE_GAP: f32 = 4.;
    pub const PADDING_INLINE: f32 = 16.;
    pub const PADDING_INLINE_WITH_ICON: f32 = 8.;
    pub const GROUP_GAP: f32 = 8.;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
}

/// Shared measurements for Material 3 Scroll Fields (`scroll-fields`).
pub mod scroll_field {
    use crate::{shape, typography::TypeRole};

    pub const ROW_HEIGHT: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
    pub const VISIBLE_ROWS: usize = 5;
    pub const DEFAULT_WIDTH: f32 = 200.;

    pub const PADDING_INLINE: f32 = 16.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;
    pub const SELECTION_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;
    pub const BORDER_WIDTH: f32 = 1.;

    pub const ITEM_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
}

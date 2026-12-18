//! Shared numeric constants for Material 3 Picker families:
//! `date-pickers` and `time-pickers`.

/// Shared measurements for Material 3 Date, Date-Range, and Docked Date Pickers
/// (`date-pickers`).
pub mod date_picker {
    use crate::{shape, typography::TypeRole};

    pub const DAY_CELL_SIZE: f32 = 40.;
    pub const MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const MIN_TARGET: f32 = crate::components::state::MIN_TOUCH_TARGET;

    pub const DAY_CELL_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const CALENDAR_COLUMNS: usize = 7;
    pub const CALENDAR_GAP: f32 = 4.;

    pub const MODAL_WIDTH: f32 = 360.;
    pub const DOCKED_WIDTH: f32 = 360.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const DOCKED_CORNER_RADIUS: f32 = shape::RADIUS_LARGE;
    pub const PADDING: f32 = 24.;
    pub const MIN_PADDING: f32 = 16.;
    pub const HEADER_HEIGHT: f32 = 120.;
    pub const NAV_BAR_HEIGHT: f32 = 48.;

    pub const DAY_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
    pub const WEEKDAY_TYPE_ROLE: TypeRole = TypeRole::BodySmall;
    pub const HEADLINE_TYPE_ROLE: TypeRole = TypeRole::HeadlineLarge;
}

/// Shared measurements for Material 3 Time Dial, Time Input, and Time Scroll
/// Pickers (`time-pickers`).
pub mod time_picker {
    use crate::{shape, typography::TypeRole};

    pub const INPUT_HEIGHT: f32 = 56.;
    /// Time input field height. Matches Canvas `time_input.rs` (72 dp).
    pub const FIELD_HEIGHT: f32 = 72.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
    pub const INPUT_WIDTH: f32 = 96.;
    pub const INPUT_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;

    pub const DIAL_DIAMETER: f32 = 256.;
    pub const DIAL_MIN_DIAMETER: f32 = 224.;
    pub const DIAL_SELECTOR_SIZE: f32 = 48.;
    pub const DIAL_CENTER_DOT_SIZE: f32 = 8.;
    pub const DIAL_HAND_WIDTH: f32 = 2.;

    pub const PERIOD_SELECTOR_HEIGHT: f32 = 80.;
    pub const PERIOD_SELECTOR_WIDTH: f32 = 52.;
    pub const PERIOD_CORNER_RADIUS: f32 = shape::RADIUS_SMALL;

    pub const MODAL_WIDTH: f32 = 328.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const PADDING: f32 = 24.;
    pub const MIN_PADDING: f32 = 16.;
    pub const GAP: f32 = 16.;

    pub const DISPLAY_TYPE_ROLE: TypeRole = TypeRole::DisplayMedium;
    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::BodySmall;
}

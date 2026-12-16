//! Shared numeric constants for Material 3 Containment, Menu, Search, and
//! Overlay families: `cards`, `menus`, `search`, `dialogs`, `bottom-sheets`,
//! `side-sheets`, `carousel`, `divider`, `lists`, and `tooltips`.

/// Shared measurements for Elevated, Filled, and Outlined cards.
pub mod card {
    use crate::{shape, typography::TypeRole};

    pub const CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;
    pub const CONTENT_PADDING: f32 = 16.;
    pub const MIN_CONTENT_PADDING: f32 = 10.;
    pub const CONTENT_GAP: f32 = 8.;
    pub const MIN_CONTENT_GAP: f32 = 4.;
    pub const HEADING_GAP: f32 = 4.;
    pub const MIN_TOUCH_SIZE: f32 = crate::components::state::MIN_TOUCH_TARGET;
    pub const BORDER_WIDTH: f32 = 1.;
    pub const SELECTION_SIZE: f32 = 24.;

    pub const DISABLED_INK_OPACITY: f32 = crate::components::state::DISABLED_CONTENT_OPACITY;
    pub const DISABLED_OUTLINE_OPACITY: f32 = crate::components::state::DISABLED_CONTAINER_OPACITY;
    pub const FOCUS_WIDTH: f32 = crate::components::state::FOCUS_RING_WIDTH;
    pub const FOCUS_GAP: f32 = crate::components::state::FOCUS_RING_GAP;
    pub const FOCUS_OUTSET: f32 = crate::components::state::FOCUS_RING_OUTSET;
    pub const HOVER_ALPHA: u8 = crate::components::state::HOVER_ALPHA;
    pub const ACTIVE_ALPHA: u8 = crate::components::state::PRESSED_ALPHA;
    pub const DRAG_ALPHA: u8 = crate::components::state::DRAGGED_ALPHA;

    pub const TITLE_TYPE_ROLE: TypeRole = TypeRole::TitleLarge;
    pub const SUBTITLE_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
    pub const SUPPORTING_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
}

/// Shared measurements for Material 3 Menus (`menus`).
pub mod menu {
    use crate::{shape, typography::TypeRole};

    pub const ITEM_HEIGHT: f32 = 48.;
    pub const MIN_VISUAL_HEIGHT: f32 = 32.;
    pub const MIN_WIDTH: f32 = 112.;
    pub const MAX_WIDTH: f32 = 280.;
    pub const MAX_HEIGHT: f32 = 384.;

    pub const CONTAINER_PADDING_BLOCK: f32 = 8.;
    pub const MIN_CONTAINER_PADDING_BLOCK: f32 = 4.;
    pub const ITEM_PADDING_INLINE: f32 = 12.;
    pub const ITEM_GAP: f32 = 12.;
    pub const ICON_SIZE: f32 = 24.;
    pub const CHECK_ICON_SIZE: f32 = 20.;

    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;
    pub const EXPRESSIVE_CORNER_RADIUS: f32 = shape::RADIUS_LARGE;
    pub const SAFE_VIEWPORT_INSET: f32 = 8.;
    pub const ANCHOR_OFFSET: f32 = 4.;

    /// Inactivity timeout (ms) before resetting menu keyboard typeahead search.
    pub const TYPEAHEAD_TIMEOUT_MS: u64 = crate::motion::TYPEAHEAD_TIMEOUT_MS;

    pub const LABEL_TYPE_ROLE: TypeRole = TypeRole::LabelLarge;
    pub const SHORTCUT_TYPE_ROLE: TypeRole = TypeRole::LabelMedium;
}

/// Shared measurements for Material 3 Search Bars and Search Views (`search`).
pub mod search {
    use crate::{shape, typography::TypeRole};

    pub const BAR_HEIGHT: f32 = 56.;
    pub const MIN_VISUAL_HEIGHT: f32 = 40.;
    pub const BAR_MIN_WIDTH: f32 = 280.;
    pub const BAR_MAX_WIDTH: f32 = 720.;

    pub const BAR_CORNER_RADIUS: f32 = shape::RADIUS_FULL_CSS;
    pub const VIEW_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const PADDING_INLINE: f32 = 16.;
    pub const GAP: f32 = 16.;
    pub const ICON_SIZE: f32 = 24.;

    pub const SUGGESTION_HEIGHT: f32 = 56.;
    pub const SUGGESTION_MIN_VISUAL_HEIGHT: f32 = 36.;

    pub const INPUT_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
}

/// Shared measurements for Material 3 Dialogs (`dialogs`).
pub mod dialog {
    use crate::{shape, typography::TypeRole};

    pub const MIN_WIDTH: f32 = 280.;
    pub const MAX_WIDTH: f32 = 560.;
    pub const CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;

    pub const PADDING: f32 = 24.;
    pub const MIN_PADDING: f32 = 16.;
    pub const HEADER_GAP: f32 = 16.;
    pub const CONTENT_ACTION_GAP: f32 = 24.;
    pub const ACTION_GAP: f32 = 8.;
    pub const ICON_SIZE: f32 = 24.;

    pub const TITLE_TYPE_ROLE: TypeRole = TypeRole::HeadlineSmall;
    pub const BODY_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
}

/// Shared measurements for Material 3 Bottom Sheets and Side Sheets
/// (`bottom-sheets`, `side-sheets`).
pub mod sheet {
    use crate::{shape, typography::TypeRole};

    pub const PADDING: f32 = 24.;
    pub const MIN_PADDING: f32 = 16.;
    pub const HEADER_GAP: f32 = 12.;

    pub const BOTTOM_MAX_WIDTH: f32 = 640.;
    pub const BOTTOM_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const DRAG_HANDLE_WIDTH: f32 = 32.;
    pub const DRAG_HANDLE_HEIGHT: f32 = 4.;
    pub const DRAG_STRIP_TOUCH_HEIGHT: f32 = 48.;
    pub const DRAG_STRIP_POINTER_HEIGHT: f32 = 32.;

    pub const SIDE_MIN_WIDTH: f32 = 256.;
    pub const SIDE_MAX_WIDTH: f32 = 400.;
    pub const SIDE_CORNER_RADIUS: f32 = shape::RADIUS_LARGE;
    pub const SIDE_HEADER_HEIGHT: f32 = 64.;
    pub const SIDE_HEADER_MIN_VISUAL_HEIGHT: f32 = 48.;

    pub const TITLE_TYPE_ROLE: TypeRole = TypeRole::TitleLarge;
}

/// Shared measurements for Material 3 Carousels (`carousel`).
pub mod carousel {
    use crate::shape;

    pub const GAP: f32 = 8.;
    pub const MIN_GAP: f32 = 4.;
    pub const ITEM_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_LARGE;
    pub const SMALL_ITEM_WIDTH: f32 = 56.;
    pub const HERO_MIN_WIDTH: f32 = 200.;
    pub const PADDING_INLINE: f32 = 16.;
}

/// Shared measurements for Material 3 Dividers (`divider`).
pub mod divider {
    pub const THICKNESS: f32 = 1.;
    pub const HEAVY_THICKNESS: f32 = 8.;
    pub const INSET: f32 = 16.;
}

/// Shared measurements for Material 3 Lists (`lists`).
pub mod list {
    use crate::{shape, typography::TypeRole};

    pub const ONE_LINE_HEIGHT: f32 = 56.;
    pub const ONE_LINE_MIN_VISUAL_HEIGHT: f32 = 36.;
    pub const TWO_LINE_HEIGHT: f32 = 72.;
    pub const TWO_LINE_MIN_VISUAL_HEIGHT: f32 = 52.;
    pub const THREE_LINE_HEIGHT: f32 = 88.;
    pub const THREE_LINE_MIN_VISUAL_HEIGHT: f32 = 64.;
    pub const MIN_VISUAL_HEIGHT: f32 = ONE_LINE_MIN_VISUAL_HEIGHT;

    pub const PADDING_INLINE: f32 = 16.;
    pub const PADDING_BLOCK: f32 = 8.;
    pub const MIN_PADDING_BLOCK: f32 = 4.;
    pub const GAP: f32 = 16.;
    pub const LEADING_ICON_SIZE: f32 = 24.;
    pub const AVATAR_SIZE: f32 = 40.;
    pub const THUMBNAIL_SIZE: f32 = 56.;
    pub const EXPRESSIVE_SELECTED_CORNER_RADIUS: f32 = shape::RADIUS_LARGE;

    pub const HEADLINE_TYPE_ROLE: TypeRole = TypeRole::BodyLarge;
    pub const SUPPORTING_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
    pub const TRAILING_TYPE_ROLE: TypeRole = TypeRole::LabelSmall;
}

/// Shared measurements for Material 3 Plain and Rich Tooltips (`tooltips`).
pub mod tooltip {
    use crate::{shape, typography::TypeRole};

    pub const PLAIN_MIN_HEIGHT: f32 = 24.;
    pub const MIN_VISUAL_HEIGHT: f32 = PLAIN_MIN_HEIGHT;
    pub const PLAIN_PADDING_INLINE: f32 = 8.;
    pub const PLAIN_PADDING_BLOCK: f32 = 4.;
    pub const PLAIN_CORNER_RADIUS: f32 = shape::RADIUS_EXTRA_SMALL;

    pub const RICH_PADDING: f32 = 16.;
    pub const RICH_MIN_PADDING: f32 = 12.;
    pub const RICH_CORNER_RADIUS: f32 = shape::RADIUS_MEDIUM;
    pub const RICH_GAP: f32 = 8.;

    pub const MIN_WIDTH: f32 = 40.;
    pub const MAX_WIDTH: f32 = 320.;
    pub const ANCHOR_GAP: f32 = 4.;
    pub const CARET_WIDTH: f32 = 16.;
    pub const CARET_HEIGHT: f32 = 8.;

    pub const SHOW_DELAY_MS: u64 = 500;
    pub const HIDE_DELAY_MS: u64 = 150;

    pub const PLAIN_TYPE_ROLE: TypeRole = TypeRole::BodySmall;
    pub const RICH_SUBHEAD_TYPE_ROLE: TypeRole = TypeRole::TitleSmall;
    pub const RICH_BODY_TYPE_ROLE: TypeRole = TypeRole::BodyMedium;
}

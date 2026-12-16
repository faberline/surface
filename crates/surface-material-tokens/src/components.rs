//! Shared numeric constants for all 40 Material 3 component families,
//! focus ring geometry, and interaction state layers.

mod actions;
mod communication;
mod containment;
mod inputs;
mod navigation;
mod pickers;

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

pub use actions::{button, button_group, fab, icon_button, segmented_button, split_button};
pub use communication::{badge, banner, progress, snackbar, table};
pub use containment::{card, carousel, dialog, divider, list, menu, search, sheet, tooltip};
pub use inputs::{checkbox, chip, radio, scroll_field, select, slider, switch, text_field};
pub use navigation::{app_bar, nav_bar, nav_drawer, nav_rail, tabs, toolbar};
pub use pickers::{date_picker, time_picker};

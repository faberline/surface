//! A Material app can follow the host's report (issue 452).

use surface_app::{HostPreferences, TextDirection};
use surface_material::{shape::LayoutDirection, Density, TabActivation, TargetMode, Theme};

#[test]
fn the_theme_follows_the_reported_pointer_kind() {
    let theme = Theme::light().with_density(Density::Compact);
    let coarse = HostPreferences::default().with_coarse_pointer(true);
    let fine = HostPreferences::default().with_coarse_pointer(false);
    assert_eq!(theme.target_mode, TargetMode::Auto);
    assert_eq!(
        theme
            .with_host_preferences(coarse)
            .hit_target_size(32., Density::Compact),
        48.
    );
    assert_eq!(
        theme
            .with_host_preferences(fine)
            .hit_target_size(40., Density::Standard),
        40.
    );
    // No report keeps what the app set.
    assert_eq!(
        theme
            .with_coarse_pointer(true)
            .with_host_preferences(HostPreferences::default())
            .coarse_pointer,
        Some(true)
    );
}

#[test]
fn direction_comes_from_the_locale_unless_the_app_sets_it() {
    let rtl = HostPreferences::default().with_direction(TextDirection::RightToLeft);
    assert_eq!(
        LayoutDirection::resolve(None, rtl),
        LayoutDirection::RightToLeft
    );
    assert_eq!(
        LayoutDirection::resolve(Some(LayoutDirection::LeftToRight), rtl),
        LayoutDirection::LeftToRight
    );
    assert_eq!(
        LayoutDirection::resolve(None, HostPreferences::default()),
        LayoutDirection::LeftToRight
    );
}

#[test]
fn tabs_default_to_manual_activation() {
    assert_eq!(TabActivation::default(), TabActivation::Manual);
}

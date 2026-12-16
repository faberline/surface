//! Regression tests for the Surface MD3 review fixes (HTML track).
//!
//! The browser behaviour of `surface-elements.js` is not run here. These tests
//! pin the CSS cascade, the generated density tokens and the SSR markup the
//! fixes depend on.

use surface_material_html::{
    css::{
        generate_tokens_css, BASE_CSS, CHECKBOX_CSS, FEEDBACK_CSS, SELECTION_CSS, TABLE_CSS,
        TOOLBAR_CSS, TOOLTIP_CSS,
    },
    date_picker, render_node, CalendarDate, DatePickerOptions, Plain,
};
use surface_material_tokens::{components, Density};

fn index_of(haystack: &str, needle: &str) -> usize {
    haystack
        .find(needle)
        .unwrap_or_else(|| panic!("missing `{needle}`"))
}

#[test]
fn hidden_tooltip_popup_wins_over_the_variant_display_rules() {
    // H1: `[hidden]` must come after `--plain` / `--rich` and be more specific.
    let hidden = index_of(TOOLTIP_CSS, ".sm-tooltip .sm-tooltip__popup[hidden] {");
    let plain = index_of(TOOLTIP_CSS, ".sm-tooltip--plain .sm-tooltip__popup {");
    let rich = index_of(TOOLTIP_CSS, ".sm-tooltip--rich .sm-tooltip__popup {");
    assert!(hidden > plain && hidden > rich);
    assert!(!TOOLTIP_CSS.contains("  .sm-tooltip__popup[hidden] {"));
}

#[test]
fn zero_js_tooltip_fallback_only_applies_before_the_element_is_defined() {
    // M4: once JS owns visibility, Escape can hide the tooltip.
    assert!(TOOLTIP_CSS.contains(
        "surface-tooltip:not(:defined) .sm-tooltip--plain:has(:focus-visible) .sm-tooltip__popup[hidden]"
    ));
    assert_eq!(TOOLTIP_CSS.matches(":has(:focus-visible)").count(), 1);
}

#[test]
fn tooltip_centering_is_direction_independent() {
    // L2: `inset-inline-start: 50%` + `translateX(-50%)` is off-centre in RTL.
    let popup = &TOOLTIP_CSS[index_of(TOOLTIP_CSS, "  .sm-tooltip__popup {")..];
    let popup = &popup[..index_of(popup, "}")];
    assert!(popup.contains("left: 50%;"));
    assert!(!popup.contains("inset-inline-start"));
}

#[test]
fn selection_controls_scale_with_density_and_expand_only_for_touch() {
    // M1: the 48px target is no longer hard-coded.
    for (css, prefix) in [
        (CHECKBOX_CSS, "--sm-checkbox"),
        (SELECTION_CSS, "--sm-radio"),
        (SELECTION_CSS, "--sm-switch"),
    ] {
        let target = &css[index_of(css, &format!("{prefix}-target: max("))..];
        let target = &target[..index_of(target, ");")];
        assert!(target.contains("var(--sm-density-step"), "{prefix}");
        assert!(target.contains("var(--sm-hit-target-min"), "{prefix}");
    }
    assert!(!CHECKBOX_CSS.contains("-15px"));
    assert!(!SELECTION_CSS.contains("-14px"));
    assert!(FEEDBACK_CSS.contains("var(--sm-banner-density-height"));
    assert!(FEEDBACK_CSS.contains("var(--sm-snackbar-height, 48px) + var(--sm-density-step"));
}

#[test]
fn density_curves_come_from_the_tokens_crate() {
    // M3: one curve per family, shared by Canvas and the generated CSS.
    let tokens = generate_tokens_css();
    for density in Density::ALL {
        let block_start = index_of(
            &tokens,
            &format!("[data-sm-density=\"{}\"] {{", density.as_str()),
        );
        let block = &tokens[block_start..];
        let block = &block[..index_of(block, "}")];
        for (name, curve) in [
            ("table-row", components::table::ROW_DENSITY_HEIGHT),
            ("table-header", components::table::HEADER_DENSITY_HEIGHT),
            ("toolbar", components::toolbar::DENSITY_HEIGHT),
            ("banner", components::banner::DENSITY_HEIGHT),
        ] {
            let value = density.resolve(curve);
            assert!(
                block.contains(&format!("--sm-{name}-density-height: {value}px;")),
                "{name} at {density:?}"
            );
        }
    }
    assert_eq!(
        Density::Dense.resolve(components::table::ROW_DENSITY_HEIGHT),
        36.
    );
    assert_eq!(
        Density::Dense.resolve(components::toolbar::DENSITY_HEIGHT),
        40.
    );
    assert_eq!(
        Density::Dense.resolve(components::banner::DENSITY_HEIGHT),
        36.
    );
    assert!(TABLE_CSS.contains("var(--sm-table-row-density-height, 52px)"));
    assert!(TOOLBAR_CSS.contains("var(--sm-toolbar-density-height, 64px)"));
}

#[test]
fn reduced_motion_keeps_a_100ms_opacity_fade_and_pointer_none_keeps_48px() {
    // L9 and L11.
    assert!(BASE_CSS.contains("transition-property: opacity !important;"));
    assert!(BASE_CSS.contains("transition-duration: 100ms !important;"));
    assert!(!BASE_CSS.contains("transition-duration: 0.001ms"));
    let none = &BASE_CSS[index_of(BASE_CSS, "@media (pointer: none)")..];
    assert!(none[..index_of(none, "}")].contains("--sm-hit-target-min: var("));
}

#[test]
fn date_grid_selection_is_on_the_gridcell_and_days_name_the_full_date() {
    // L7.
    let dec16 = CalendarDate::new(2026, 12, 16).unwrap();
    let picker =
        date_picker::<Plain>(DatePickerOptions::new("dt", "date", "Date").value(dec16)).unwrap();
    let html = render_node(&picker);
    assert!(html.contains(
        "<td class=\"sm-date-picker__cell\" role=\"gridcell\" aria-selected=\"true\"><button"
    ));
    assert!(html.contains("aria-label=\"Wednesday, December 16, 2026\""));
    let selected_button = &html[index_of(&html, "data-sm-date=\"2026-12-16\"")..];
    let selected_button = &selected_button[..index_of(selected_button, ">")];
    assert!(!selected_button.contains("aria-selected"));
}

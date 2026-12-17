//! Issue #446: the HTML slider, wavy progress and time input match Canvas.
//! The Chrome computed-style check is in `scripts/elements-js-probe.mjs`.

use surface_material_html::{
    css::{PROGRESS_CSS, SLIDER_CSS, TIME_PICKER_CSS},
    progress_indicator, render_node, Plain, ProgressIndicatorOptions, ProgressShape,
};
use surface_material_tokens::components::time_picker;

fn rule<'a>(css: &'a str, selector: &str) -> &'a str {
    let start = css
        .find(&format!("\n  {selector} {{"))
        .unwrap_or_else(|| panic!("missing rule `{selector}`"));
    let body = &css[start..];
    &body[..body.find('}').unwrap()]
}

#[test]
fn slider_track_heights_match_canvas_sizes() {
    for (class, track) in [
        (".sm-slider--extra-small", "16px"),
        (".sm-slider--small", "24px"),
        (".sm-slider--medium", "40px"),
        (".sm-slider--large", "56px"),
        (".sm-slider--extra-large", "96px"),
    ] {
        let r = rule(SLIDER_CSS, class);
        assert!(
            r.contains(&format!("--sm-slider-track-h: {track};")),
            "{class}: {r}"
        );
    }
}

#[test]
fn slider_handle_heights_and_radii_match_canvas_sizes() {
    for (class, handle, radius) in [
        (".sm-slider--extra-small", "44px", "8px"),
        (".sm-slider--small", "44px", "8px"),
        (".sm-slider--medium", "52px", "12px"),
        (".sm-slider--large", "68px", "16px"),
        (".sm-slider--extra-large", "108px", "28px"),
    ] {
        let r = rule(SLIDER_CSS, class);
        assert!(
            r.contains(&format!("--sm-slider-handle-px: {handle};")),
            "{class}"
        );
        assert!(
            r.contains(&format!("--sm-slider-radius: {radius};")),
            "{class}"
        );
    }
}

#[test]
fn slider_input_is_custom_drawn_with_fill_variable() {
    assert!(SLIDER_CSS.contains("appearance: none"));
    assert!(SLIDER_CSS.contains("::-webkit-slider-runnable-track"));
    assert!(SLIDER_CSS.contains("::-webkit-slider-thumb"));
    assert!(SLIDER_CSS.contains("--sm-slider-fill"));
}

#[test]
fn wavy_linear_progress_has_a_css_wave() {
    let r = rule(PROGRESS_CSS, ".sm-progress--linear.sm-progress--wavy");
    assert!(r.contains("block-size: 10px;"));
    assert!(r.contains("mask"));
    assert!(!PROGRESS_CSS.contains("url("), "wave must stay CSP-safe");
}

#[test]
fn wavy_wave_is_static_with_reduced_motion() {
    let reduced = &PROGRESS_CSS[PROGRESS_CSS.find("prefers-reduced-motion").unwrap()..];
    assert!(reduced.contains(".sm-progress--wavy"));
    assert!(reduced.contains("animation: none"));
}

#[test]
fn wavy_circular_draws_wave_paths_with_path_length() {
    for value in [Some(0.4_f32), None] {
        let mut options =
            ProgressIndicatorOptions::circular("c", "Loading").shape(ProgressShape::Wavy);
        if let Some(v) = value {
            options = options.value(v);
        }
        let html = render_node(&progress_indicator::<Plain>(options).unwrap());
        assert!(
            html.contains("<path class=\"sm-progress__track-circle\""),
            "{html}"
        );
        assert!(
            html.contains("<path class=\"sm-progress__indicator-circle\""),
            "{html}"
        );
        assert!(html.contains("pathLength=\"100\""));
    }
    let flat = render_node(
        &progress_indicator::<Plain>(ProgressIndicatorOptions::circular("c", "Loading")).unwrap(),
    );
    assert!(flat.contains("<circle class=\"sm-progress__track-circle\""));
}

#[test]
fn time_field_is_72_with_display_medium() {
    assert_eq!(time_picker::FIELD_HEIGHT, 72.);
    assert_eq!(time_picker::INPUT_HEIGHT, 56.);
    for sel in [".sm-time-picker__native", ".sm-time-picker__segment"] {
        let r = rule(TIME_PICKER_CSS, sel);
        assert!(r.contains("--sm-time-field-height, 72px"), "{sel}: {r}");
    }
    let seg = rule(TIME_PICKER_CSS, ".sm-time-picker__segment");
    assert!(seg.contains("typescale-display-medium-size"));
    let colon = rule(TIME_PICKER_CSS, ".sm-time-picker__colon");
    assert!(colon.contains("typescale-display-medium-size"));
}

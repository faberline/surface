//! Issue #447. MD3 token values compared with their cited sources.
//!
//! Type scale source: `TypeScaleTokens.kt` in androidx-main
//! (androidx/compose/material3/material3/src/commonMain/kotlin/androidx/compose/
//! material3/tokens/TypeScaleTokens.kt). The material-web
//! `--md-sys-typescale-*-tracking` tokens carry the same values.
//! Default colour scheme source: the HCT tonal-spot scheme that
//! `material-color-utilities` generates from seed #6750A4 (Material Theme
//! Builder output), documented in docs/material-web.md.

use surface_material_tokens::color::ColorScheme;
use surface_material_tokens::typography::*;

const TOKENS_CSS: &str = include_str!("../../surface-material-html/assets/css/tokens.css");

type Row = (&'static str, TypeStyle, f32, f32, f32, u16);

// (name, style, size, line height, tracking, weight)
fn scale() -> Vec<Row> {
    let (r, m, b) = (400, 500, 700);
    vec![
        ("display-large", DISPLAY_LARGE, 57., 64., -0.25, r),
        ("display-medium", DISPLAY_MEDIUM, 45., 52., 0., r),
        ("display-small", DISPLAY_SMALL, 36., 44., 0., r),
        ("headline-large", HEADLINE_LARGE, 32., 40., 0., r),
        ("headline-medium", HEADLINE_MEDIUM, 28., 36., 0., r),
        ("headline-small", HEADLINE_SMALL, 24., 32., 0., r),
        ("title-large", TITLE_LARGE, 22., 28., 0., r),
        ("title-medium", TITLE_MEDIUM, 16., 24., 0.15, m),
        ("title-small", TITLE_SMALL, 14., 20., 0.1, m),
        ("body-large", BODY_LARGE, 16., 24., 0.5, r),
        ("body-medium", BODY_MEDIUM, 14., 20., 0.25, r),
        ("body-small", BODY_SMALL, 12., 16., 0.4, r),
        ("label-large", LABEL_LARGE, 14., 20., 0.1, m),
        ("label-medium", LABEL_MEDIUM, 12., 16., 0.5, m),
        ("label-small", LABEL_SMALL, 11., 16., 0.5, m),
        (
            "display-large-emphasized",
            DISPLAY_LARGE_EMPHASIZED,
            57.,
            64.,
            -0.25,
            m,
        ),
        (
            "display-medium-emphasized",
            DISPLAY_MEDIUM_EMPHASIZED,
            45.,
            52.,
            0.,
            m,
        ),
        (
            "display-small-emphasized",
            DISPLAY_SMALL_EMPHASIZED,
            36.,
            44.,
            0.,
            m,
        ),
        (
            "headline-large-emphasized",
            HEADLINE_LARGE_EMPHASIZED,
            32.,
            40.,
            0.,
            m,
        ),
        (
            "headline-medium-emphasized",
            HEADLINE_MEDIUM_EMPHASIZED,
            28.,
            36.,
            0.,
            m,
        ),
        (
            "headline-small-emphasized",
            HEADLINE_SMALL_EMPHASIZED,
            24.,
            32.,
            0.,
            m,
        ),
        (
            "title-large-emphasized",
            TITLE_LARGE_EMPHASIZED,
            22.,
            28.,
            0.,
            m,
        ),
        (
            "title-medium-emphasized",
            TITLE_MEDIUM_EMPHASIZED,
            16.,
            24.,
            0.15,
            b,
        ),
        (
            "title-small-emphasized",
            TITLE_SMALL_EMPHASIZED,
            14.,
            20.,
            0.1,
            b,
        ),
        (
            "body-large-emphasized",
            BODY_LARGE_EMPHASIZED,
            16.,
            24.,
            0.5,
            m,
        ),
        (
            "body-medium-emphasized",
            BODY_MEDIUM_EMPHASIZED,
            14.,
            20.,
            0.25,
            m,
        ),
        (
            "body-small-emphasized",
            BODY_SMALL_EMPHASIZED,
            12.,
            16.,
            0.4,
            m,
        ),
        (
            "label-large-emphasized",
            LABEL_LARGE_EMPHASIZED,
            14.,
            20.,
            0.1,
            b,
        ),
        (
            "label-medium-emphasized",
            LABEL_MEDIUM_EMPHASIZED,
            12.,
            16.,
            0.5,
            b,
        ),
        (
            "label-small-emphasized",
            LABEL_SMALL_EMPHASIZED,
            11.,
            16.,
            0.5,
            b,
        ),
    ]
}

#[test]
fn all_thirty_type_styles_match_androidx_main() {
    for (name, style, size, line_height, tracking, weight) in scale() {
        assert_eq!(style.font_size, size, "{name} size");
        assert_eq!(style.line_height, line_height, "{name} line height");
        assert_eq!(style.letter_spacing, tracking, "{name} tracking");
        assert_eq!(style.weight, weight, "{name} weight");
    }
}

#[test]
fn tokens_css_tracking_matches_the_scale() {
    for (name, _, _, _, tracking, _) in scale()
        .into_iter()
        .filter(|row| !row.0.ends_with("emphasized"))
    {
        let key = format!("--md-sys-typescale-{name}-tracking:");
        let line = TOKENS_CSS
            .lines()
            .find(|l| l.trim_start().starts_with(&key))
            .unwrap_or_else(|| panic!("{key} missing"));
        let value: f32 = line
            .split(':')
            .nth(1)
            .unwrap()
            .trim()
            .trim_end_matches(';')
            .trim_end_matches("px")
            .parse()
            .unwrap();
        assert_eq!(value, tracking, "{name} tokens.css tracking");
    }
}

fn css_pair(name: &str) -> (String, String) {
    let key = format!("--md-sys-color-{name}:");
    let line = TOKENS_CSS
        .lines()
        .find(|l| l.trim_start().starts_with(&key))
        .unwrap_or_else(|| panic!("{key} missing"));
    let inner = line
        .split("light-dark(")
        .nth(1)
        .unwrap()
        .split(')')
        .next()
        .unwrap();
    let mut parts = inner.split(',').map(|p| p.trim().to_owned());
    (parts.next().unwrap(), parts.next().unwrap())
}

#[test]
fn default_scheme_is_the_documented_generated_one_and_css_agrees() {
    let (light, dark) = (ColorScheme::light(), ColorScheme::dark());
    assert_eq!(light.primary.to_css_hex(), "#65558f");
    assert_eq!(light.surface.to_css_hex(), "#fdf7ff");
    assert_eq!(dark.primary.to_css_hex(), "#cfbdfe");
    assert_eq!(dark.surface.to_css_hex(), "#141218");
    for (name, l, d) in [
        ("primary", light.primary, dark.primary),
        ("on-primary", light.on_primary, dark.on_primary),
        ("surface", light.surface, dark.surface),
        ("background", light.background, dark.background),
        ("on-surface", light.on_surface, dark.on_surface),
    ] {
        assert_eq!(
            css_pair(name),
            (l.to_css_hex(), d.to_css_hex()),
            "{name} in tokens.css"
        );
    }
}

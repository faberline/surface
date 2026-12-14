//! Material 3 CSS assets, deterministic token generation, and seed theming.

use std::fmt::Write as _;

use surface_material_tokens::{
    color::{ColorScheme, DEFAULT_SEED},
    components,
    elevation::Elevation,
    motion::{duration, easing, STATE_CHANGE},
    shape,
    typography::{TypeRole, DEFAULT_TYPEFACE_BRAND, DEFAULT_TYPEFACE_PLAIN},
};

/// Package version banner shared by generated CSS and HTML components.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// A named CSS asset bundled with `surface-material-html`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CssFile {
    pub name: &'static str,
    pub content: &'static str,
}

/// Generated Material 3 system & component tokens (`tokens.css`).
pub const TOKENS_CSS: &str = include_str!("../assets/css/tokens.css");
/// Shared base rules: focus ring, host layout, visually-hidden, reduced motion (`base.css`).
pub const BASE_CSS: &str = include_str!("../assets/css/base.css");
/// Button component styles (`button.css`).
pub const BUTTON_CSS: &str = include_str!("../assets/css/button.css");
/// Text field component styles (`text-field.css`).
pub const TEXT_FIELD_CSS: &str = include_str!("../assets/css/text-field.css");
/// Card component styles (`card.css`).
pub const CARD_CSS: &str = include_str!("../assets/css/card.css");
/// Checkbox component styles (`checkbox.css`).
pub const CHECKBOX_CSS: &str = include_str!("../assets/css/checkbox.css");
/// Selection controls styles: switch, radio, radio group, select (`selection.css`).
pub const SELECTION_CSS: &str = include_str!("../assets/css/selection.css");
/// Dialog component styles (`dialog.css`).
pub const DIALOG_CSS: &str = include_str!("../assets/css/dialog.css");
/// Menu component styles (`menu.css`).
pub const MENU_CSS: &str = include_str!("../assets/css/menu.css");
/// Tabs component styles (`tabs.css`).
pub const TABS_CSS: &str = include_str!("../assets/css/tabs.css");
/// Data table component styles (`table.css`).
pub const TABLE_CSS: &str = include_str!("../assets/css/table.css");
/// Navigation styles: top app bar, nav rail, nav drawer, app scaffold (`navigation.css`).
pub const NAVIGATION_CSS: &str = include_str!("../assets/css/navigation.css");
/// Feedback styles: chip, chip group, badge, snackbar, banner (`feedback.css`).
pub const FEEDBACK_CSS: &str = include_str!("../assets/css/feedback.css");
/// Combined stylesheet containing all bundled CSS files in cascade order.
pub const COMBINED_CSS: &str = include_str!("../assets/css/surface-material.css");

/// Individual CSS files in required load order.
pub const CSS_FILES: &[CssFile] = &[
    CssFile {
        name: "tokens.css",
        content: TOKENS_CSS,
    },
    CssFile {
        name: "base.css",
        content: BASE_CSS,
    },
    CssFile {
        name: "button.css",
        content: BUTTON_CSS,
    },
    CssFile {
        name: "text-field.css",
        content: TEXT_FIELD_CSS,
    },
    CssFile {
        name: "card.css",
        content: CARD_CSS,
    },
    CssFile {
        name: "checkbox.css",
        content: CHECKBOX_CSS,
    },
    CssFile {
        name: "selection.css",
        content: SELECTION_CSS,
    },
    CssFile {
        name: "dialog.css",
        content: DIALOG_CSS,
    },
    CssFile {
        name: "menu.css",
        content: MENU_CSS,
    },
    CssFile {
        name: "tabs.css",
        content: TABS_CSS,
    },
    CssFile {
        name: "table.css",
        content: TABLE_CSS,
    },
    CssFile {
        name: "navigation.css",
        content: NAVIGATION_CSS,
    },
    CssFile {
        name: "feedback.css",
        content: FEEDBACK_CSS,
    },
];

const COMBINED_CSS_HASH_BYTES: [u8; 16] = fnv1a_64_hex(COMBINED_CSS.as_bytes());

/// Deterministic 16-character lowercase hex content hash of [`COMBINED_CSS`].
pub const COMBINED_CSS_HASH: &str = match std::str::from_utf8(&COMBINED_CSS_HASH_BYTES) {
    Ok(s) => s,
    Err(_) => unreachable!(),
};

/// Compute a deterministic 16-byte ASCII hex FNV-1a 64-bit digest at compile time.
pub(crate) const fn fnv1a_64_hex(bytes: &[u8]) -> [u8; 16] {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    const HEX: &[u8; 16] = b"0123456789abcdef";

    let mut hash = OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(PRIME);
        i += 1;
    }

    let mut out = [0u8; 16];
    let mut j = 0;
    while j < 16 {
        let shift = (15 - j) * 4;
        out[j] = HEX[((hash >> shift) & 0xF) as usize];
        j += 1;
    }
    out
}

/// Generate a complete `@layer surface-material` theme override stylesheet for
/// a custom `0xRRGGBB` seed color, including both light/dark `light-dark()` pairs
/// and `prefers-contrast: more` high-contrast overrides.
pub fn theme_css_from_seed(seed: u32) -> String {
    let mut out = String::with_capacity(4096);
    let _ = writeln!(
        out,
        "/* surface-material-html v{VERSION} theme for seed #{:06x} */",
        seed & 0x00FF_FFFF
    );
    out.push_str("@layer surface-material {\n");
    write_color_scheme_block(
        &mut out,
        "  ",
        &ColorScheme::from_seed(seed, false),
        &ColorScheme::from_seed(seed, true),
        true,
    );
    out.push('\n');
    out.push_str("  @media (prefers-contrast: more) {\n");
    write_color_scheme_block(
        &mut out,
        "    ",
        &ColorScheme::from_seed_high_contrast(seed, false),
        &ColorScheme::from_seed_high_contrast(seed, true),
        false,
    );
    out.push_str("  }\n");
    out.push_str("}\n");
    out
}

/// Generate the canonical `tokens.css` from `surface-material-tokens`.
///
/// Used by `cargo xtask material-css` and verified by the CSS freshness test.
pub fn generate_tokens_css() -> String {
    let mut out = String::with_capacity(12 * 1024);
    out.push_str("/* Generated by `cargo xtask material-css` from `surface-material-tokens`. Do not edit by hand. */\n");
    out.push_str("@layer surface-material {\n");
    out.push_str("  :root {\n");
    out.push_str("    color-scheme: light dark;\n\n");

    // 1. Default seed colors (light/dark via light-dark()).
    out.push_str("    /* System color roles (default seed #6750a4) */\n");
    let light = ColorScheme::from_seed(DEFAULT_SEED, false);
    let dark = ColorScheme::from_seed(DEFAULT_SEED, true);
    write_color_pairs(&mut out, "    ", &light, &dark);

    // 2. Typefaces & type scale (rem for font-size and line-height: 16 dp = 1 rem).
    out.push_str("\n    /* Typefaces & Material 3 type scale */\n");
    let _ = writeln!(
        out,
        "    --md-ref-typeface-plain: {DEFAULT_TYPEFACE_PLAIN};"
    );
    let _ = writeln!(
        out,
        "    --md-ref-typeface-brand: {DEFAULT_TYPEFACE_BRAND};"
    );
    for role in TypeRole::ALL {
        let name = role.css_name();
        let style = role.base();
        let family = if role.uses_brand() {
            "var(--md-ref-typeface-brand)"
        } else {
            "var(--md-ref-typeface-plain)"
        };
        let _ = writeln!(out, "    --md-sys-typescale-{name}-font: {family};");
        let _ = writeln!(
            out,
            "    --md-sys-typescale-{name}-size: {}rem;",
            fmt_num(style.font_size / 16.0)
        );
        let _ = writeln!(
            out,
            "    --md-sys-typescale-{name}-line-height: {}rem;",
            fmt_num(style.line_height / 16.0)
        );
        let _ = writeln!(
            out,
            "    --md-sys-typescale-{name}-tracking: {}px;",
            fmt_num(style.letter_spacing)
        );
        let _ = writeln!(
            out,
            "    --md-sys-typescale-{name}-weight: {};",
            style.weight
        );
    }

    // 3. Shape corner radii.
    out.push_str("\n    /* Shape corner radii */\n");
    for (name, radius) in [
        ("none", shape::RADIUS_NONE),
        ("extra-small", shape::RADIUS_EXTRA_SMALL),
        ("small", shape::RADIUS_SMALL),
        ("medium", shape::RADIUS_MEDIUM),
        ("large", shape::RADIUS_LARGE),
        ("large-increased", shape::RADIUS_LARGE_INCREASED),
        ("extra-large", shape::RADIUS_EXTRA_LARGE),
        ("extra-large-increased", shape::RADIUS_EXTRA_LARGE_INCREASED),
        ("extra-extra-large", shape::RADIUS_EXTRA_EXTRA_LARGE),
        ("full", shape::RADIUS_FULL_CSS),
    ] {
        let _ = writeln!(
            out,
            "    --md-sys-shape-corner-{name}: {}px;",
            fmt_num(radius)
        );
    }

    // 4. Elevation shadows (ambient + key layers).
    out.push_str("\n    /* Elevation levels */\n");
    for level in Elevation::ALL {
        let num = level.level();
        if level == Elevation::Level0 {
            let _ = writeln!(out, "    --md-sys-elevation-level{num}: none;");
        } else {
            let amb = level.ambient();
            let key = level.key();
            let _ = writeln!(
                out,
                "    --md-sys-elevation-level{num}: {}px {}px {}px {}px color-mix(in srgb, var(--md-sys-color-shadow) {}%, transparent), {}px {}px {}px {}px color-mix(in srgb, var(--md-sys-color-shadow) {}%, transparent);",
                fmt_num(amb.offset_x),
                fmt_num(amb.offset_y),
                fmt_num(amb.blur),
                fmt_num(amb.spread),
                amb.alpha_percent,
                fmt_num(key.offset_x),
                fmt_num(key.offset_y),
                fmt_num(key.blur),
                fmt_num(key.spread),
                key.alpha_percent,
            );
        }
    }

    // 5. Motion durations & easings.
    out.push_str("\n    /* Motion durations & easings */\n");
    for (name, ms) in [
        ("short1", duration::SHORT1),
        ("short2", duration::SHORT2),
        ("short3", duration::SHORT3),
        ("short4", duration::SHORT4),
        ("medium1", duration::MEDIUM1),
        ("medium2", duration::MEDIUM2),
        ("medium3", duration::MEDIUM3),
        ("medium4", duration::MEDIUM4),
        ("long1", duration::LONG1),
        ("long2", duration::LONG2),
        ("long3", duration::LONG3),
        ("long4", duration::LONG4),
        ("extra-long1", duration::EXTRA_LONG1),
        ("extra-long2", duration::EXTRA_LONG2),
        ("extra-long3", duration::EXTRA_LONG3),
        ("extra-long4", duration::EXTRA_LONG4),
    ] {
        let _ = writeln!(
            out,
            "    --md-sys-motion-duration-{name}: {}ms;",
            fmt_num(ms)
        );
    }
    for (name, curve) in [
        ("emphasized", easing::EMPHASIZED),
        ("emphasized-decelerate", easing::EMPHASIZED_DECELERATE),
        ("emphasized-accelerate", easing::EMPHASIZED_ACCELERATE),
        ("standard", easing::STANDARD),
        ("standard-decelerate", easing::STANDARD_DECELERATE),
        ("standard-accelerate", easing::STANDARD_ACCELERATE),
        ("legacy", easing::LEGACY),
        ("legacy-decelerate", easing::LEGACY_DECELERATE),
        ("legacy-accelerate", easing::LEGACY_ACCELERATE),
        ("linear", easing::LINEAR),
    ] {
        let _ = writeln!(
            out,
            "    --md-sys-motion-easing-{name}: {};",
            curve.to_css()
        );
    }
    let _ = writeln!(
        out,
        "    --md-sys-motion-state-duration: {}ms;",
        fmt_num(STATE_CHANGE.duration_ms)
    );
    let _ = writeln!(
        out,
        "    --md-sys-motion-state-easing: {};",
        STATE_CHANGE.easing.to_css()
    );

    // 6. State layers & accessibility metrics.
    out.push_str("\n    /* State layers & accessibility */\n");
    let _ = writeln!(
        out,
        "    --md-sys-state-hover-opacity: {};",
        fmt_num(components::state::HOVER_OPACITY)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-focus-opacity: {};",
        fmt_num(components::state::FOCUS_OPACITY)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-pressed-opacity: {};",
        fmt_num(components::state::PRESSED_OPACITY)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-dragged-opacity: {};",
        fmt_num(components::state::DRAGGED_OPACITY)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-disabled-content-percent: {}%;",
        (components::state::DISABLED_CONTENT_OPACITY * 100.0).round() as u8
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-disabled-container-percent: {}%;",
        (components::state::DISABLED_CONTAINER_OPACITY * 100.0).round() as u8
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-focus-ring-width: {}px;",
        fmt_num(components::state::FOCUS_RING_WIDTH)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-focus-ring-gap: {}px;",
        fmt_num(components::state::FOCUS_RING_GAP)
    );
    let _ = writeln!(
        out,
        "    --md-sys-state-min-touch-target: {}px;",
        fmt_num(components::state::MIN_TOUCH_TARGET)
    );

    // 7. Component size tables derived directly from surface-material-tokens.
    out.push_str("\n    /* Button size table */\n");
    for (prefix, m) in [
        ("xs", components::button::EXTRA_SMALL),
        ("sm", components::button::SMALL),
        ("md", components::button::MEDIUM),
        ("lg", components::button::LARGE),
        ("xl", components::button::EXTRA_LARGE),
    ] {
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-height: {}px;",
            fmt_num(m.min_height)
        );
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-padding-inline: {}px;",
            fmt_num(m.side_padding)
        );
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-icon-size: {}px;",
            fmt_num(m.icon_size)
        );
        let _ = writeln!(out, "    --sm-button-{prefix}-gap: {}px;", fmt_num(m.gap));
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-square-radius: {}px;",
            fmt_num(m.square_corner)
        );
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-pressed-radius: {}px;",
            fmt_num(m.pressed_corner)
        );
        let _ = writeln!(
            out,
            "    --sm-button-{prefix}-border-width: {}px;",
            fmt_num(m.border_width)
        );
    }
    let _ = writeln!(
        out,
        "    --sm-button-baseline-height: {}px;",
        fmt_num(components::button::BASELINE_MIN_HEIGHT)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-icon-size: {}px;",
        fmt_num(components::button::BASELINE_ICON_SIZE)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-gap: {}px;",
        fmt_num(components::button::BASELINE_GAP)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-border-width: {}px;",
        fmt_num(components::button::BASELINE_BORDER_WIDTH)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-label-padding: {}px;",
        fmt_num(components::button::BASELINE_LABEL_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-icon-padding: {}px;",
        fmt_num(components::button::BASELINE_ICON_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-text-label-padding: {}px;",
        fmt_num(components::button::BASELINE_TEXT_LABEL_ONLY_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-text-icon-padding: {}px;",
        fmt_num(components::button::BASELINE_TEXT_ICON_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-text-label-with-icon-padding: {}px;",
        fmt_num(components::button::BASELINE_TEXT_LABEL_WITH_ICON_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-button-expressive-disabled-fill-percent: {}%;",
        (components::button::EXPRESSIVE_DISABLED_FILL_OPACITY * 100.0).round() as u8
    );
    let _ = writeln!(
        out,
        "    --sm-button-baseline-disabled-fill-percent: {}%;",
        (components::button::BASELINE_DISABLED_FILL_OPACITY * 100.0).round() as u8
    );

    out.push_str("\n    /* Text field measurements */\n");
    let _ = writeln!(
        out,
        "    --sm-text-field-min-height: {}px;",
        fmt_num(components::text_field::FACE_MIN_HEIGHT)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-default-width: {}px;",
        fmt_num(components::text_field::DEFAULT_WIDTH)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-padding-inline: {}px;",
        fmt_num(components::text_field::SIDE_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-leading-start-padding: {}px;",
        fmt_num(components::text_field::LEADING_ICON_START_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-icon-size: {}px;",
        fmt_num(components::text_field::ICON_SIZE)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-corner: {}px;",
        fmt_num(components::text_field::CORNER_RADIUS)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-border-width: {}px;",
        fmt_num(components::text_field::BORDER_WIDTH_REST)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-focus-border-width: {}px;",
        fmt_num(components::text_field::BORDER_WIDTH_FOCUSED)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-support-gap: {}px;",
        fmt_num(components::text_field::SUPPORTING_TOP_GAP)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-counter-gap: {}px;",
        fmt_num(components::text_field::SUPPORTING_COUNTER_GAP)
    );
    let _ = writeln!(
        out,
        "    --sm-text-field-filled-disabled-container-percent: {}%;",
        (components::text_field::FILLED_DISABLED_CONTAINER_OPACITY * 100.0).round() as u8
    );

    out.push_str("\n    /* Card measurements */\n");
    let _ = writeln!(
        out,
        "    --sm-card-corner: {}px;",
        fmt_num(components::card::CORNER_RADIUS)
    );
    let _ = writeln!(
        out,
        "    --sm-card-padding: {}px;",
        fmt_num(components::card::CONTENT_PADDING)
    );
    let _ = writeln!(
        out,
        "    --sm-card-gap: {}px;",
        fmt_num(components::card::CONTENT_GAP)
    );
    let _ = writeln!(
        out,
        "    --sm-card-heading-gap: {}px;",
        fmt_num(components::card::HEADING_GAP)
    );
    let _ = writeln!(
        out,
        "    --sm-card-min-height: {}px;",
        fmt_num(components::card::MIN_TOUCH_SIZE)
    );
    let _ = writeln!(
        out,
        "    --sm-card-border-width: {}px;",
        fmt_num(components::card::BORDER_WIDTH)
    );
    let _ = writeln!(
        out,
        "    --sm-card-mark-size: {}px;",
        fmt_num(components::card::SELECTION_SIZE)
    );

    out.push_str("  }\n\n");

    // 8. High-contrast overrides.
    out.push_str("  @media (prefers-contrast: more) {\n");
    write_color_scheme_block(
        &mut out,
        "    ",
        &ColorScheme::from_seed_high_contrast(DEFAULT_SEED, false),
        &ColorScheme::from_seed_high_contrast(DEFAULT_SEED, true),
        false,
    );
    out.push_str("  }\n");
    out.push_str("}\n");
    out
}

/// Generate the combined `surface-material.css` stylesheet from the freshly
/// generated `tokens.css` plus all component CSS files in cascade order.
pub fn generate_combined_css() -> String {
    let tokens = generate_tokens_css();
    let mut parts: Vec<&str> = Vec::with_capacity(CSS_FILES.len());
    parts.push(&tokens);
    for file in CSS_FILES.iter().skip(1) {
        parts.push(file.content);
    }
    generate_combined_css_from_parts(&parts)
}

/// Combine an arbitrary slice of CSS part strings with the canonical version banner.
pub fn generate_combined_css_from_parts(parts: &[&str]) -> String {
    let total_len: usize = parts.iter().map(|part| part.len() + 2).sum();
    let mut out = String::with_capacity(total_len + 128);
    let _ = writeln!(
        out,
        "/* surface-material-html v{VERSION} — generated by `cargo xtask material-css`. Do not edit by hand. */"
    );
    for part in parts {
        out.push('\n');
        out.push_str(part.trim_end());
        out.push('\n');
    }
    out
}

/// Combine the initial Batch 1 CSS part strings with the canonical version banner.
pub fn generate_combined_css_with_parts(
    tokens: &str,
    base: &str,
    button: &str,
    text_field: &str,
    card: &str,
) -> String {
    generate_combined_css_from_parts(&[tokens, base, button, text_field, card])
}

fn write_color_scheme_block(
    out: &mut String,
    indent: &str,
    light: &ColorScheme,
    dark: &ColorScheme,
    include_color_scheme: bool,
) {
    let _ = writeln!(out, "{indent}:root {{");
    let inner = format!("{indent}  ");
    if include_color_scheme {
        let _ = writeln!(out, "{inner}color-scheme: light dark;");
    }
    write_color_pairs(out, &inner, light, dark);
    let _ = writeln!(out, "{indent}}}");
}

fn write_color_pairs(out: &mut String, indent: &str, light: &ColorScheme, dark: &ColorScheme) {
    let light_roles = light.css_roles();
    let dark_roles = dark.css_roles();
    for ((name, l_rgba), (_, d_rgba)) in light_roles.iter().zip(dark_roles.iter()) {
        let _ = writeln!(
            out,
            "{indent}--md-sys-color-{name}: light-dark({}, {});",
            l_rgba.to_css_hex(),
            d_rgba.to_css_hex()
        );
    }
}

fn fmt_num(value: f32) -> String {
    if value == 0.0 {
        return String::from("0");
    }
    let formatted = format!("{value:.4}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        String::from("0")
    } else {
        trimmed.to_owned()
    }
}

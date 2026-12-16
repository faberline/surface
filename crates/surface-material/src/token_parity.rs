//! Parity tests verifying that `surface-material-tokens` matches every shared
//! value in `surface-material`.

use surface::{Color, Corners, Easing, FontFamily, TextStyle};
use surface_material_tokens as tok;

use crate::{
    button, card, elevation, material_symbols, motion, outlined_text_field, shape,
    text_field_adornments, text_field_counter, text_field_label_notch, tokens, typography,
    ButtonSize, ColorScheme, Theme, VectorIcon,
};

fn assert_rgba(canvas: Color, token: tok::Rgba, label: &str) {
    assert_eq!(
        (canvas.0, canvas.1, canvas.2, canvas.3),
        token.to_tuple(),
        "color mismatch for {label}"
    );
}

fn assert_scheme_eq(canvas: ColorScheme, token: tok::ColorScheme, context: &str) {
    let pairs = [
        ("primary", canvas.primary, token.primary),
        ("on_primary", canvas.on_primary, token.on_primary),
        (
            "primary_container",
            canvas.primary_container,
            token.primary_container,
        ),
        (
            "on_primary_container",
            canvas.on_primary_container,
            token.on_primary_container,
        ),
        (
            "inverse_primary",
            canvas.inverse_primary,
            token.inverse_primary,
        ),
        ("primary_fixed", canvas.primary_fixed, token.primary_fixed),
        (
            "primary_fixed_dim",
            canvas.primary_fixed_dim,
            token.primary_fixed_dim,
        ),
        (
            "on_primary_fixed",
            canvas.on_primary_fixed,
            token.on_primary_fixed,
        ),
        (
            "on_primary_fixed_variant",
            canvas.on_primary_fixed_variant,
            token.on_primary_fixed_variant,
        ),
        ("secondary", canvas.secondary, token.secondary),
        ("on_secondary", canvas.on_secondary, token.on_secondary),
        (
            "secondary_container",
            canvas.secondary_container,
            token.secondary_container,
        ),
        (
            "on_secondary_container",
            canvas.on_secondary_container,
            token.on_secondary_container,
        ),
        (
            "secondary_fixed",
            canvas.secondary_fixed,
            token.secondary_fixed,
        ),
        (
            "secondary_fixed_dim",
            canvas.secondary_fixed_dim,
            token.secondary_fixed_dim,
        ),
        (
            "on_secondary_fixed",
            canvas.on_secondary_fixed,
            token.on_secondary_fixed,
        ),
        (
            "on_secondary_fixed_variant",
            canvas.on_secondary_fixed_variant,
            token.on_secondary_fixed_variant,
        ),
        ("tertiary", canvas.tertiary, token.tertiary),
        ("on_tertiary", canvas.on_tertiary, token.on_tertiary),
        (
            "tertiary_container",
            canvas.tertiary_container,
            token.tertiary_container,
        ),
        (
            "on_tertiary_container",
            canvas.on_tertiary_container,
            token.on_tertiary_container,
        ),
        (
            "tertiary_fixed",
            canvas.tertiary_fixed,
            token.tertiary_fixed,
        ),
        (
            "tertiary_fixed_dim",
            canvas.tertiary_fixed_dim,
            token.tertiary_fixed_dim,
        ),
        (
            "on_tertiary_fixed",
            canvas.on_tertiary_fixed,
            token.on_tertiary_fixed,
        ),
        (
            "on_tertiary_fixed_variant",
            canvas.on_tertiary_fixed_variant,
            token.on_tertiary_fixed_variant,
        ),
        ("error", canvas.error, token.error),
        ("on_error", canvas.on_error, token.on_error),
        (
            "error_container",
            canvas.error_container,
            token.error_container,
        ),
        (
            "on_error_container",
            canvas.on_error_container,
            token.on_error_container,
        ),
        ("surface_dim", canvas.surface_dim, token.surface_dim),
        ("surface", canvas.surface, token.surface),
        ("surface_tint", canvas.surface_tint, token.surface_tint),
        (
            "surface_bright",
            canvas.surface_bright,
            token.surface_bright,
        ),
        (
            "surface_container_lowest",
            canvas.surface_container_lowest,
            token.surface_container_lowest,
        ),
        (
            "surface_container_low",
            canvas.surface_container_low,
            token.surface_container_low,
        ),
        (
            "surface_container",
            canvas.surface_container,
            token.surface_container,
        ),
        (
            "surface_container_high",
            canvas.surface_container_high,
            token.surface_container_high,
        ),
        (
            "surface_container_highest",
            canvas.surface_container_highest,
            token.surface_container_highest,
        ),
        ("on_surface", canvas.on_surface, token.on_surface),
        (
            "on_surface_variant",
            canvas.on_surface_variant,
            token.on_surface_variant,
        ),
        ("outline", canvas.outline, token.outline),
        (
            "outline_variant",
            canvas.outline_variant,
            token.outline_variant,
        ),
        (
            "inverse_surface",
            canvas.inverse_surface,
            token.inverse_surface,
        ),
        (
            "inverse_on_surface",
            canvas.inverse_on_surface,
            token.inverse_on_surface,
        ),
        (
            "surface_variant",
            canvas.surface_variant,
            token.surface_variant,
        ),
        ("background", canvas.background, token.background),
        ("on_background", canvas.on_background, token.on_background),
        ("shadow", canvas.shadow, token.shadow),
        ("scrim", canvas.scrim, token.scrim),
    ];
    assert_eq!(pairs.len(), 49);
    for (name, c, t) in pairs {
        assert_rgba(c, t, &format!("{context}.{name}"));
    }
    for ((css_name, css_color), (_, _, struct_color)) in token.css_roles().into_iter().zip(pairs) {
        assert_eq!(
            css_color, struct_color,
            "{context}.css_roles() mismatch for {css_name}"
        );
    }
}

#[test]
fn color_schemes_match_default_and_custom_seeds() {
    assert_scheme_eq(
        Theme::light().colors,
        tok::ColorScheme::light(),
        "default_light",
    );
    assert_scheme_eq(
        Theme::dark().colors,
        tok::ColorScheme::dark(),
        "default_dark",
    );

    let default_seed = Color::rgb(103, 80, 164);
    assert_scheme_eq(
        Theme::from_seed_medium_contrast(default_seed, false).colors,
        tok::ColorScheme::medium_contrast_light(),
        "default_medium_light",
    );
    assert_scheme_eq(
        Theme::from_seed_medium_contrast(default_seed, true).colors,
        tok::ColorScheme::medium_contrast_dark(),
        "default_medium_dark",
    );
    assert_scheme_eq(
        Theme::from_seed_high_contrast(default_seed, false).colors,
        tok::ColorScheme::high_contrast_light(),
        "default_high_light",
    );
    assert_scheme_eq(
        Theme::from_seed_high_contrast(default_seed, true).colors,
        tok::ColorScheme::high_contrast_dark(),
        "default_high_dark",
    );

    let seeds: [u32; 5] = [0x006A6A, 0x1B5E20, 0xB3261E, 0x000000, 0xFFFFFF];
    for hex in seeds {
        let rgba = tok::Rgba::from_hex_rgb(hex);
        let color = Color::rgb(rgba.r, rgba.g, rgba.b);
        for dark in [false, true] {
            let mode = if dark { "dark" } else { "light" };
            assert_scheme_eq(
                Theme::from_seed(color, dark).colors,
                tok::ColorScheme::from_seed(hex, dark),
                &format!("seed_{hex:06x}_{mode}_std"),
            );
            assert_scheme_eq(
                Theme::from_seed_medium_contrast(color, dark).colors,
                tok::ColorScheme::from_seed_medium_contrast(hex, dark),
                &format!("seed_{hex:06x}_{mode}_med"),
            );
            assert_scheme_eq(
                Theme::from_seed_high_contrast(color, dark).colors,
                tok::ColorScheme::from_seed_high_contrast(hex, dark),
                &format!("seed_{hex:06x}_{mode}_high"),
            );
        }
    }

    assert_scheme_eq(
        Theme::from_forced_colors(
            (Color::rgb(0, 0, 0), Color::rgb(255, 255, 255)),
            (Color::rgb(20, 20, 20), Color::rgb(255, 255, 0)),
            true,
        )
        .colors,
        tok::ColorScheme::forced_colors(
            (tok::Rgba::rgb(0, 0, 0), tok::Rgba::rgb(255, 255, 255)),
            (tok::Rgba::rgb(20, 20, 20), tok::Rgba::rgb(255, 255, 0)),
        ),
        "forced_colors",
    );

    for (base, overlay, alpha) in [
        (Color::rgb(254, 247, 255), Color::rgb(29, 27, 32), 0.12),
        (Color::rgb(20, 18, 24), Color::rgb(230, 224, 233), 0.38),
        (Color::rgb(230, 224, 233), Color::rgb(29, 27, 32), 0.08),
    ] {
        let canvas_blend = tokens::blend(base, overlay, alpha);
        let tok_blend = tok::Rgba::blend(
            tok::Rgba::rgb(base.0, base.1, base.2),
            tok::Rgba::rgb(overlay.0, overlay.1, overlay.2),
            alpha,
        );
        assert_rgba(canvas_blend, tok_blend, "blend");
    }
}

fn assert_type_style(canvas: &TextStyle, token: tok::TypeStyle, name: &str) {
    assert_eq!(canvas.font_size, token.font_size, "{name}.font_size");
    assert_eq!(
        canvas.line_height,
        Some(token.line_height),
        "{name}.line_height"
    );
    assert_eq!(
        canvas.letter_spacing, token.letter_spacing,
        "{name}.letter_spacing"
    );
    assert_eq!(canvas.weight, token.weight, "{name}.weight");
}

#[test]
fn typography_tokens_match() {
    assert_eq!(TextStyle::WEIGHT_REGULAR, tok::typography::WEIGHT_REGULAR);
    assert_eq!(TextStyle::WEIGHT_MEDIUM, tok::typography::WEIGHT_MEDIUM);
    assert_eq!(TextStyle::WEIGHT_BOLD, tok::typography::WEIGHT_BOLD);

    let pairs = [
        (
            "DISPLAY_LARGE",
            &typography::DISPLAY_LARGE,
            tok::typography::DISPLAY_LARGE,
        ),
        (
            "DISPLAY_MEDIUM",
            &typography::DISPLAY_MEDIUM,
            tok::typography::DISPLAY_MEDIUM,
        ),
        (
            "DISPLAY_SMALL",
            &typography::DISPLAY_SMALL,
            tok::typography::DISPLAY_SMALL,
        ),
        (
            "HEADLINE_LARGE",
            &typography::HEADLINE_LARGE,
            tok::typography::HEADLINE_LARGE,
        ),
        (
            "HEADLINE_MEDIUM",
            &typography::HEADLINE_MEDIUM,
            tok::typography::HEADLINE_MEDIUM,
        ),
        (
            "HEADLINE_SMALL",
            &typography::HEADLINE_SMALL,
            tok::typography::HEADLINE_SMALL,
        ),
        (
            "TITLE_LARGE",
            &typography::TITLE_LARGE,
            tok::typography::TITLE_LARGE,
        ),
        (
            "TITLE_MEDIUM",
            &typography::TITLE_MEDIUM,
            tok::typography::TITLE_MEDIUM,
        ),
        (
            "TITLE_SMALL",
            &typography::TITLE_SMALL,
            tok::typography::TITLE_SMALL,
        ),
        (
            "BODY_LARGE",
            &typography::BODY_LARGE,
            tok::typography::BODY_LARGE,
        ),
        (
            "BODY_MEDIUM",
            &typography::BODY_MEDIUM,
            tok::typography::BODY_MEDIUM,
        ),
        (
            "BODY_SMALL",
            &typography::BODY_SMALL,
            tok::typography::BODY_SMALL,
        ),
        (
            "LABEL_LARGE",
            &typography::LABEL_LARGE,
            tok::typography::LABEL_LARGE,
        ),
        (
            "LABEL_MEDIUM",
            &typography::LABEL_MEDIUM,
            tok::typography::LABEL_MEDIUM,
        ),
        (
            "LABEL_SMALL",
            &typography::LABEL_SMALL,
            tok::typography::LABEL_SMALL,
        ),
        (
            "DISPLAY_LARGE_EMPHASIZED",
            &typography::DISPLAY_LARGE_EMPHASIZED,
            tok::typography::DISPLAY_LARGE_EMPHASIZED,
        ),
        (
            "DISPLAY_MEDIUM_EMPHASIZED",
            &typography::DISPLAY_MEDIUM_EMPHASIZED,
            tok::typography::DISPLAY_MEDIUM_EMPHASIZED,
        ),
        (
            "DISPLAY_SMALL_EMPHASIZED",
            &typography::DISPLAY_SMALL_EMPHASIZED,
            tok::typography::DISPLAY_SMALL_EMPHASIZED,
        ),
        (
            "HEADLINE_LARGE_EMPHASIZED",
            &typography::HEADLINE_LARGE_EMPHASIZED,
            tok::typography::HEADLINE_LARGE_EMPHASIZED,
        ),
        (
            "HEADLINE_MEDIUM_EMPHASIZED",
            &typography::HEADLINE_MEDIUM_EMPHASIZED,
            tok::typography::HEADLINE_MEDIUM_EMPHASIZED,
        ),
        (
            "HEADLINE_SMALL_EMPHASIZED",
            &typography::HEADLINE_SMALL_EMPHASIZED,
            tok::typography::HEADLINE_SMALL_EMPHASIZED,
        ),
        (
            "TITLE_LARGE_EMPHASIZED",
            &typography::TITLE_LARGE_EMPHASIZED,
            tok::typography::TITLE_LARGE_EMPHASIZED,
        ),
        (
            "TITLE_MEDIUM_EMPHASIZED",
            &typography::TITLE_MEDIUM_EMPHASIZED,
            tok::typography::TITLE_MEDIUM_EMPHASIZED,
        ),
        (
            "TITLE_SMALL_EMPHASIZED",
            &typography::TITLE_SMALL_EMPHASIZED,
            tok::typography::TITLE_SMALL_EMPHASIZED,
        ),
        (
            "BODY_LARGE_EMPHASIZED",
            &typography::BODY_LARGE_EMPHASIZED,
            tok::typography::BODY_LARGE_EMPHASIZED,
        ),
        (
            "BODY_MEDIUM_EMPHASIZED",
            &typography::BODY_MEDIUM_EMPHASIZED,
            tok::typography::BODY_MEDIUM_EMPHASIZED,
        ),
        (
            "BODY_SMALL_EMPHASIZED",
            &typography::BODY_SMALL_EMPHASIZED,
            tok::typography::BODY_SMALL_EMPHASIZED,
        ),
        (
            "LABEL_LARGE_EMPHASIZED",
            &typography::LABEL_LARGE_EMPHASIZED,
            tok::typography::LABEL_LARGE_EMPHASIZED,
        ),
        (
            "LABEL_MEDIUM_EMPHASIZED",
            &typography::LABEL_MEDIUM_EMPHASIZED,
            tok::typography::LABEL_MEDIUM_EMPHASIZED,
        ),
        (
            "LABEL_SMALL_EMPHASIZED",
            &typography::LABEL_SMALL_EMPHASIZED,
            tok::typography::LABEL_SMALL_EMPHASIZED,
        ),
    ];
    for (name, canvas, token) in pairs {
        assert_type_style(canvas, token, name);
    }

    let brand = FontFamily::Named("Brand".into());
    let plain = FontFamily::Named("Plain".into());
    let families = typography::TypeFamilies::new(brand.clone(), plain.clone());
    let role_pairs = [
        (
            typography::TypeRole::DisplayLarge,
            tok::TypeRole::DisplayLarge,
        ),
        (
            typography::TypeRole::DisplayMedium,
            tok::TypeRole::DisplayMedium,
        ),
        (
            typography::TypeRole::DisplaySmall,
            tok::TypeRole::DisplaySmall,
        ),
        (
            typography::TypeRole::HeadlineLarge,
            tok::TypeRole::HeadlineLarge,
        ),
        (
            typography::TypeRole::HeadlineMedium,
            tok::TypeRole::HeadlineMedium,
        ),
        (
            typography::TypeRole::HeadlineSmall,
            tok::TypeRole::HeadlineSmall,
        ),
        (typography::TypeRole::TitleLarge, tok::TypeRole::TitleLarge),
        (
            typography::TypeRole::TitleMedium,
            tok::TypeRole::TitleMedium,
        ),
        (typography::TypeRole::TitleSmall, tok::TypeRole::TitleSmall),
        (typography::TypeRole::BodyLarge, tok::TypeRole::BodyLarge),
        (typography::TypeRole::BodyMedium, tok::TypeRole::BodyMedium),
        (typography::TypeRole::BodySmall, tok::TypeRole::BodySmall),
        (typography::TypeRole::LabelLarge, tok::TypeRole::LabelLarge),
        (
            typography::TypeRole::LabelMedium,
            tok::TypeRole::LabelMedium,
        ),
        (typography::TypeRole::LabelSmall, tok::TypeRole::LabelSmall),
    ];
    for (canvas_role, token_role) in role_pairs {
        let base = families.base(canvas_role);
        let emph = families.emphasized(canvas_role);
        assert_type_style(&base, token_role.base(), token_role.css_name());
        assert_type_style(&emph, token_role.emphasized(), token_role.css_name());
        let expected_family = if token_role.uses_brand() {
            &brand
        } else {
            &plain
        };
        assert_eq!(&base.family, expected_family);
        assert_eq!(&emph.family, expected_family);
    }
}

fn assert_corners(canvas: Corners, token: tok::CornerRadii, name: &str) {
    assert_eq!(canvas.top_left, token.top_left, "{name}.top_left");
    assert_eq!(canvas.top_right, token.top_right, "{name}.top_right");
    assert_eq!(
        canvas.bottom_right, token.bottom_right,
        "{name}.bottom_right"
    );
    assert_eq!(canvas.bottom_left, token.bottom_left, "{name}.bottom_left");
}

#[test]
fn shape_tokens_match() {
    assert_eq!(Corners::FULL_RADIUS, tok::CornerRadii::FULL_RADIUS);
    let pairs = [
        ("NONE", shape::NONE, tok::shape::NONE),
        ("EXTRA_SMALL", shape::EXTRA_SMALL, tok::shape::EXTRA_SMALL),
        (
            "EXTRA_SMALL_TOP",
            shape::EXTRA_SMALL_TOP,
            tok::shape::EXTRA_SMALL_TOP,
        ),
        ("SMALL", shape::SMALL, tok::shape::SMALL),
        ("MEDIUM", shape::MEDIUM, tok::shape::MEDIUM),
        ("LARGE", shape::LARGE, tok::shape::LARGE),
        ("LARGE_TOP", shape::LARGE_TOP, tok::shape::LARGE_TOP),
        ("LARGE_START", shape::LARGE_START, tok::shape::LARGE_START),
        ("LARGE_END", shape::LARGE_END, tok::shape::LARGE_END),
        (
            "LARGE_INCREASED",
            shape::LARGE_INCREASED,
            tok::shape::LARGE_INCREASED,
        ),
        ("EXTRA_LARGE", shape::EXTRA_LARGE, tok::shape::EXTRA_LARGE),
        (
            "EXTRA_LARGE_TOP",
            shape::EXTRA_LARGE_TOP,
            tok::shape::EXTRA_LARGE_TOP,
        ),
        (
            "EXTRA_LARGE_INCREASED",
            shape::EXTRA_LARGE_INCREASED,
            tok::shape::EXTRA_LARGE_INCREASED,
        ),
        (
            "EXTRA_EXTRA_LARGE",
            shape::EXTRA_EXTRA_LARGE,
            tok::shape::EXTRA_EXTRA_LARGE,
        ),
        ("FULL", shape::FULL, tok::shape::FULL),
    ];
    for (name, canvas, token) in pairs {
        assert_corners(canvas, token, name);
    }
}

#[test]
fn elevation_tokens_match() {
    let themes = [
        ("light", Theme::light(), tok::ColorScheme::light()),
        ("dark", Theme::dark(), tok::ColorScheme::dark()),
        (
            "high_light",
            Theme::from_seed_high_contrast(Color::rgb(103, 80, 164), false),
            tok::ColorScheme::high_contrast_light(),
        ),
        (
            "forced",
            Theme::from_forced_colors(
                (Color::rgb(0, 0, 0), Color::rgb(255, 255, 255)),
                (Color::rgb(10, 10, 10), Color::rgb(255, 255, 255)),
                true,
            ),
            tok::ColorScheme::forced_colors(
                (tok::Rgba::rgb(0, 0, 0), tok::Rgba::rgb(255, 255, 255)),
                (tok::Rgba::rgb(10, 10, 10), tok::Rgba::rgb(255, 255, 255)),
            ),
        ),
    ];
    let levels = [
        (elevation::Elevation::Level0, tok::Elevation::Level0),
        (elevation::Elevation::Level1, tok::Elevation::Level1),
        (elevation::Elevation::Level2, tok::Elevation::Level2),
        (elevation::Elevation::Level3, tok::Elevation::Level3),
        (elevation::Elevation::Level4, tok::Elevation::Level4),
        (elevation::Elevation::Level5, tok::Elevation::Level5),
    ];
    for (theme_name, theme, scheme) in themes {
        for (canvas_level, token_level) in levels {
            let canvas_shadows = theme.elevation(canvas_level);
            let token_shadows = token_level.shadows();
            for (idx, (c, t)) in canvas_shadows.into_iter().zip(token_shadows).enumerate() {
                let label = format!("{theme_name}.level{}.layer{idx}", token_level.level());
                assert_eq!(c.offset_x, t.offset_x, "{label}.offset_x");
                assert_eq!(c.offset_y, t.offset_y, "{label}.offset_y");
                assert_eq!(c.blur, t.blur, "{label}.blur");
                assert_eq!(c.spread, t.spread, "{label}.spread");
                assert_rgba(c.color, t.color(scheme.shadow), &format!("{label}.color"));
            }
        }
    }
}

fn assert_easing(canvas: Easing, token: tok::Easing, name: &str) {
    match (canvas, token) {
        (Easing::Linear, tok::Easing::Linear) => {}
        (Easing::CubicBezier(a, b, c, d), tok::Easing::CubicBezier(ta, tb, tc, td)) => {
            assert_eq!((a, b, c, d), (ta, tb, tc, td), "easing {name}");
        }
        _ => panic!("easing variant mismatch for {name}: {canvas:?} vs {token:?}"),
    }
}

#[test]
fn motion_tokens_match() {
    let durations = [
        (
            "SHORT1",
            motion::duration::SHORT1,
            tok::motion::duration::SHORT1,
        ),
        (
            "SHORT2",
            motion::duration::SHORT2,
            tok::motion::duration::SHORT2,
        ),
        (
            "SHORT3",
            motion::duration::SHORT3,
            tok::motion::duration::SHORT3,
        ),
        (
            "SHORT4",
            motion::duration::SHORT4,
            tok::motion::duration::SHORT4,
        ),
        (
            "MEDIUM1",
            motion::duration::MEDIUM1,
            tok::motion::duration::MEDIUM1,
        ),
        (
            "MEDIUM2",
            motion::duration::MEDIUM2,
            tok::motion::duration::MEDIUM2,
        ),
        (
            "MEDIUM3",
            motion::duration::MEDIUM3,
            tok::motion::duration::MEDIUM3,
        ),
        (
            "MEDIUM4",
            motion::duration::MEDIUM4,
            tok::motion::duration::MEDIUM4,
        ),
        (
            "LONG1",
            motion::duration::LONG1,
            tok::motion::duration::LONG1,
        ),
        (
            "LONG2",
            motion::duration::LONG2,
            tok::motion::duration::LONG2,
        ),
        (
            "LONG3",
            motion::duration::LONG3,
            tok::motion::duration::LONG3,
        ),
        (
            "LONG4",
            motion::duration::LONG4,
            tok::motion::duration::LONG4,
        ),
        (
            "EXTRA_LONG1",
            motion::duration::EXTRA_LONG1,
            tok::motion::duration::EXTRA_LONG1,
        ),
        (
            "EXTRA_LONG2",
            motion::duration::EXTRA_LONG2,
            tok::motion::duration::EXTRA_LONG2,
        ),
        (
            "EXTRA_LONG3",
            motion::duration::EXTRA_LONG3,
            tok::motion::duration::EXTRA_LONG3,
        ),
        (
            "EXTRA_LONG4",
            motion::duration::EXTRA_LONG4,
            tok::motion::duration::EXTRA_LONG4,
        ),
    ];
    for (name, c, t) in durations {
        assert_eq!(c, t, "duration.{name}");
    }

    let easings = [
        (
            "EMPHASIZED",
            motion::easing::EMPHASIZED,
            tok::motion::easing::EMPHASIZED,
        ),
        (
            "EMPHASIZED_DECELERATE",
            motion::easing::EMPHASIZED_DECELERATE,
            tok::motion::easing::EMPHASIZED_DECELERATE,
        ),
        (
            "EMPHASIZED_ACCELERATE",
            motion::easing::EMPHASIZED_ACCELERATE,
            tok::motion::easing::EMPHASIZED_ACCELERATE,
        ),
        (
            "STANDARD",
            motion::easing::STANDARD,
            tok::motion::easing::STANDARD,
        ),
        (
            "STANDARD_DECELERATE",
            motion::easing::STANDARD_DECELERATE,
            tok::motion::easing::STANDARD_DECELERATE,
        ),
        (
            "STANDARD_ACCELERATE",
            motion::easing::STANDARD_ACCELERATE,
            tok::motion::easing::STANDARD_ACCELERATE,
        ),
        (
            "LEGACY",
            motion::easing::LEGACY,
            tok::motion::easing::LEGACY,
        ),
        (
            "LEGACY_DECELERATE",
            motion::easing::LEGACY_DECELERATE,
            tok::motion::easing::LEGACY_DECELERATE,
        ),
        (
            "LEGACY_ACCELERATE",
            motion::easing::LEGACY_ACCELERATE,
            tok::motion::easing::LEGACY_ACCELERATE,
        ),
        (
            "LINEAR",
            motion::easing::LINEAR,
            tok::motion::easing::LINEAR,
        ),
    ];
    for (name, c, t) in easings {
        assert_easing(c, t, name);
    }

    assert_eq!(
        motion::STATE_CHANGE.duration_ms,
        tok::motion::STATE_CHANGE.duration_ms
    );
    assert_easing(
        motion::STATE_CHANGE.easing,
        tok::motion::STATE_CHANGE.easing,
        "STATE_CHANGE",
    );

    let schemes = [
        (motion::MotionScheme::Standard, tok::MotionScheme::Standard),
        (
            motion::MotionScheme::Expressive,
            tok::MotionScheme::Expressive,
        ),
    ];
    let tracks = [
        (motion::MotionTrack::Spatial, tok::MotionTrack::Spatial),
        (motion::MotionTrack::Effects, tok::MotionTrack::Effects),
    ];
    let speeds = [
        (motion::MotionSpeed::Fast, tok::MotionSpeed::Fast),
        (motion::MotionSpeed::Default, tok::MotionSpeed::Default),
        (motion::MotionSpeed::Slow, tok::MotionSpeed::Slow),
    ];
    for (cs, ts) in schemes {
        for (ct, tt) in tracks {
            for (csp, tsp) in speeds {
                let c = cs.spring(ct, csp);
                let t = ts.spring(tt, tsp);
                assert_eq!(c.stiffness(), t.stiffness);
                assert_eq!(c.damping_ratio(), t.damping_ratio);
                assert_eq!(
                    matches!(c.track(), motion::MotionTrack::Spatial),
                    matches!(t.track, tok::MotionTrack::Spatial)
                );
            }
        }
    }
}

#[test]
fn material_symbols_paths_match() {
    assert_eq!(
        VectorIcon::MATERIAL_SYMBOLS_VIEW_BOX,
        tok::symbols::VIEW_BOX
    );
    assert_eq!(
        material_symbols::MaterialSymbol::ALL.len(),
        tok::symbols::COUNT
    );
    assert_eq!(
        material_symbols::MaterialSymbol::ALL.len(),
        tok::MaterialSymbol::ALL.len()
    );

    for (canvas_sym, token_sym) in material_symbols::MaterialSymbol::ALL
        .into_iter()
        .zip(tok::MaterialSymbol::ALL)
    {
        assert_eq!(canvas_sym.name(), token_sym.name());
        assert_eq!(
            tok::MaterialSymbol::from_name(canvas_sym.name()),
            Some(token_sym)
        );
        assert_eq!(
            canvas_sym.raw_outlined(),
            token_sym.outlined_path(),
            "outlined path mismatch for {}",
            canvas_sym.name()
        );
        assert_eq!(
            canvas_sym.raw_filled(),
            token_sym.filled_path(),
            "filled path mismatch for {}",
            canvas_sym.name()
        );
        assert_eq!(
            canvas_sym.raw_filled().unwrap_or(canvas_sym.raw_outlined()),
            token_sym.filled_or_outlined_path(),
            "filled_or_outlined_path mismatch for {}",
            canvas_sym.name()
        );
    }
}

#[test]
fn component_constants_match() {
    // Button
    assert_eq!(button::MIN_TARGET, tok::components::button::MIN_TARGET);
    assert_eq!(button::FOCUS_WIDTH, tok::components::button::FOCUS_WIDTH);
    assert_eq!(button::FOCUS_OUTSET, tok::components::button::FOCUS_OUTSET);
    assert_eq!(button::HOVER, tok::components::button::HOVER_ALPHA);
    assert_eq!(button::ACTIVE, tok::components::button::ACTIVE_ALPHA);

    let button_sizes = [
        (ButtonSize::ExtraSmall, tok::components::button::EXTRA_SMALL),
        (ButtonSize::Small, tok::components::button::SMALL),
        (ButtonSize::Medium, tok::components::button::MEDIUM),
        (ButtonSize::Large, tok::components::button::LARGE),
        (ButtonSize::ExtraLarge, tok::components::button::EXTRA_LARGE),
    ];
    for (size, expected) in button_sizes {
        let actual = size.tokens();
        assert_eq!(actual.height, expected.min_height, "{size:?}.height");
        assert_eq!(actual.side, expected.side_padding, "{size:?}.side");
        assert_eq!(actual.icon, expected.icon_size, "{size:?}.icon");
        assert_eq!(actual.gap, expected.gap, "{size:?}.gap");
        assert_eq!(actual.square, expected.square_corner, "{size:?}.square");
        assert_eq!(actual.pressed, expected.pressed_corner, "{size:?}.pressed");
        assert_eq!(actual.outline, expected.border_width, "{size:?}.outline");
        assert_type_style(&actual.font, expected.type_role.base(), "button.font");
    }

    // Text field
    assert_eq!(
        outlined_text_field::FACE_MIN,
        tok::components::text_field::FACE_MIN_HEIGHT
    );
    assert_eq!(
        outlined_text_field::DESCRIPTION_GAP,
        tok::components::text_field::SUPPORTING_TOP_GAP
    );
    assert_eq!(
        outlined_text_field::FILLED_VERTICAL_PADDING,
        tok::components::text_field::FILLED_VERTICAL_PADDING
    );
    assert_eq!(
        text_field_adornments::ICON_SIZE,
        tok::components::text_field::ICON_SIZE
    );
    assert_eq!(
        text_field_adornments::ACTION_SIZE,
        tok::components::text_field::ACTION_SIZE
    );
    assert_eq!(
        text_field_adornments::SIDE,
        tok::components::text_field::SIDE_PADDING
    );
    assert_eq!(
        text_field_adornments::ERROR_ACTION_GAP,
        tok::components::text_field::ERROR_ACTION_GAP
    );
    assert_eq!(
        text_field_adornments::ICON_INSET,
        tok::components::text_field::LEADING_ICON_INSET
    );
    assert_eq!(
        text_field_adornments::AFFIX_GAP,
        tok::components::text_field::AFFIX_GAP
    );
    assert_eq!(
        text_field_adornments::MIN_VALUE_WIDTH,
        tok::components::text_field::MIN_VALUE_WIDTH
    );
    assert_eq!(
        text_field_counter::ROW_GAP,
        tok::components::text_field::SUPPORTING_TOP_GAP
    );
    assert_eq!(
        text_field_counter::COLUMN_GAP,
        tok::components::text_field::SUPPORTING_COUNTER_GAP
    );
    assert_eq!(
        text_field_counter::MIN_HELP_WIDTH,
        tok::components::text_field::MIN_HELP_WIDTH
    );
    assert_eq!(
        text_field_label_notch::CORNER,
        tok::components::text_field::CORNER_RADIUS
    );
    assert_eq!(
        text_field_label_notch::NOTCH_PAD,
        tok::components::text_field::NOTCH_PADDING
    );

    // Card
    assert_eq!(
        card::CONTENT_PADDING,
        tok::components::card::CONTENT_PADDING
    );
    assert_eq!(card::CONTENT_GAP, tok::components::card::CONTENT_GAP);
    assert_eq!(card::MIN_TOUCH_SIZE, tok::components::card::MIN_TOUCH_SIZE);
    assert_eq!(card::SELECTION_SIZE, tok::components::card::SELECTION_SIZE);
    assert_eq!(
        card::DISABLED_INK,
        tok::components::card::DISABLED_INK_OPACITY
    );
    assert_eq!(card::FOCUS_WIDTH, tok::components::card::FOCUS_WIDTH);
    assert_eq!(card::FOCUS_GAP, tok::components::card::FOCUS_GAP);
    assert_eq!(card::FOCUS_OUTSET, tok::components::card::FOCUS_OUTSET);
    assert_eq!(card::HOVER_ALPHA, tok::components::card::HOVER_ALPHA);
    assert_eq!(card::ACTIVE_ALPHA, tok::components::card::ACTIVE_ALPHA);
    assert_eq!(card::DRAG_ALPHA, tok::components::card::DRAG_ALPHA);
}

#[test]
fn density_target_mode_motion_and_typeahead_parity() {
    let theme = Theme::default();
    assert_eq!(theme.density, tok::Density::Standard);
    assert_eq!(theme.target_mode, tok::TargetMode::Auto);
    assert_eq!(theme.motion_scheme, motion::MotionScheme::Expressive);
    assert_eq!(
        crate::TYPEAHEAD_TIMEOUT_MS,
        tok::components::menu::TYPEAHEAD_TIMEOUT_MS
    );
    assert_eq!(
        theme
            .with_density(tok::Density::Compact)
            .density
            .offset_px(),
        -8.0
    );
    assert_eq!(
        theme.with_density(tok::Density::Dense).density.offset_px(),
        -12.0
    );
}

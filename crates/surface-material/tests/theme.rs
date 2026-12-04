use surface::Color;
use surface_material::Theme;
fn luminance(c: Color) -> f64 {
    let channel = |v: u8| {
        let x = v as f64 / 255.;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.0) + 0.7152 * channel(c.1) + 0.0722 * channel(c.2)
}
#[test]
fn seeded_schemes_keep_readable_on_colors_in_both_modes() {
    for seed in [
        Color::rgb(103, 80, 164),
        Color::rgb(255, 0, 0),
        Color::rgb(0, 160, 60),
        Color::rgb(0, 80, 255),
    ] {
        for dark in [false, true] {
            let t = Theme::from_seed(seed, dark);
            for (a, b) in [
                (t.colors.primary, t.colors.on_primary),
                (
                    t.colors.secondary_container,
                    t.colors.on_secondary_container,
                ),
                (t.colors.surface, t.colors.on_surface),
                (t.colors.error, t.colors.on_error),
            ] {
                let (a, b) = (luminance(a), luminance(b));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "{seed:?} dark={dark} ratio={ratio}");
            }
        }
    }
    assert_ne!(Theme::light().primary, Theme::dark().primary);
}

fn contrast(a: Color, b: Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn high_contrast_tonal_spot_preserves_mode_and_keeps_text_and_outlines_readable() {
    for seed in [
        Color::rgb(103, 80, 164),
        Color::rgb(210, 30, 19),
        Color::rgb(0, 160, 60),
        Color::rgb(0, 80, 255),
    ] {
        for dark in [false, true] {
            let normal = Theme::from_seed(seed, dark);
            let high = Theme::from_seed_high_contrast(seed, dark);
            assert_eq!(high.is_dark, dark);
            assert_eq!(high.primary, high.colors.primary);
            assert_eq!(high.on_background, high.colors.on_surface);
            assert_ne!(high.colors.outline, normal.colors.outline);
            for (ink, background, minimum) in [
                (high.colors.on_surface, high.colors.surface, 4.5),
                (high.colors.on_surface_variant, high.colors.surface, 4.5),
                (high.colors.on_primary, high.colors.primary, 4.5),
                (
                    high.colors.on_secondary_container,
                    high.colors.secondary_container,
                    4.5,
                ),
                (
                    high.colors.on_error_container,
                    high.colors.error_container,
                    4.5,
                ),
                (high.colors.outline, high.colors.surface, 3.),
                (high.colors.secondary, high.colors.surface, 3.),
            ] {
                assert!(
                    contrast(ink, background) >= minimum,
                    "{seed:?} dark={dark} contrast below {minimum}: {ink:?} / {background:?}",
                );
            }
        }
    }
}

#[test]
fn forced_pairs_cover_six_role_groups_and_set_legacy_aliases() {
    for (canvas, button, dark) in [
        (
            (Color::rgb(16, 19, 22), Color::rgb(232, 238, 255)),
            (Color::rgb(53, 35, 18), Color::rgb(255, 231, 139)),
            true,
        ),
        (
            (Color::rgb(249, 248, 235), Color::rgb(18, 48, 35)),
            (Color::rgb(217, 250, 255), Color::rgb(9, 43, 100)),
            false,
        ),
    ] {
        let theme = Theme::from_forced_colors(canvas, button, dark);
        let c = theme.colors;
        // Neutral, body and field backgrounds use the same paired ink.
        for surface in [
            c.background,
            c.surface_dim,
            c.surface,
            c.surface_bright,
            c.surface_container_lowest,
            c.surface_container_low,
            c.surface_container,
            c.surface_container_high,
            c.surface_container_highest,
            c.surface_variant,
        ] {
            assert_eq!((surface, c.on_surface), canvas);
        }
        assert_eq!((c.background, c.on_background), canvas);
        assert_eq!(c.on_surface_variant, canvas.1);
        // Filled accents invert both sides of Canvas, while secondary ink
        // remains available for text and the Scroll Field focus stroke.
        for (fill, ink) in [
            (c.primary, c.on_primary),
            (c.secondary, c.on_secondary),
            (c.tertiary, c.on_tertiary),
        ] {
            assert_eq!((fill, ink), (canvas.1, canvas.0));
        }
        // Tonal and fixed actions only use matching button pairs.
        for pair in [
            (c.primary_container, c.on_primary_container),
            (c.secondary_container, c.on_secondary_container),
            (c.tertiary_container, c.on_tertiary_container),
            (c.primary_fixed, c.on_primary_fixed),
            (c.secondary_fixed_dim, c.on_secondary_fixed_variant),
            (c.tertiary_fixed_dim, c.on_tertiary_fixed_variant),
        ] {
            assert_eq!(pair, button);
        }
        // Inverse surfaces such as the Snackbar use a reversed Canvas pair.
        assert_eq!(
            (c.inverse_surface, c.inverse_on_surface),
            (canvas.1, canvas.0)
        );
        assert_eq!(c.inverse_primary, canvas.0);
        // Edges, focus and scrims use nearby Canvas ink; no shadow is needed.
        assert_eq!(c.outline, canvas.1);
        assert_eq!(c.outline_variant, canvas.1);
        assert_eq!(c.secondary, canvas.1);
        assert_eq!(c.scrim, canvas.1);
        assert_eq!(c.shadow, Color::TRANSPARENT);
        // Worded errors remain readable even without a dedicated red.
        assert_eq!(c.error, canvas.1);
        assert_eq!((c.error_container, c.on_error_container), canvas);
        assert_eq!((c.error, c.on_error), (canvas.1, canvas.0));

        assert_eq!(theme.is_dark, dark);
        assert_eq!((theme.background, theme.on_background), canvas);
        assert_eq!((theme.tonal, theme.on_tonal), button);
        assert_eq!((theme.primary, theme.on_primary), (canvas.1, canvas.0));
        assert_eq!(theme.outline, canvas.1);
        assert_eq!(theme.input_container, canvas.0);
    }
}

#[test]
fn forced_colors_keep_custom_pairs_and_alpha() {
    let canvas = (Color::rgb(55, 58, 64), Color::rgb(75, 78, 79));
    let button = (Color(36, 45, 95, 182), Color(111, 224, 80, 215));
    let theme = Theme::from_forced_colors(canvas, button, true);
    assert_eq!((theme.background, theme.on_background), canvas);
    assert_eq!((theme.tonal, theme.on_tonal), button);
}

// Frozen design reference e0ece82e29366f752f902e43e543033f2d2ed622de2f74af10a852851a39ed79.
// This historical fixture is a regression baseline, not an independent generator oracle.
fn roles(c: surface_material::ColorScheme) -> [Color; 49] {
    [
        c.primary,
        c.on_primary,
        c.primary_container,
        c.on_primary_container,
        c.inverse_primary,
        c.primary_fixed,
        c.primary_fixed_dim,
        c.on_primary_fixed,
        c.on_primary_fixed_variant,
        c.secondary,
        c.on_secondary,
        c.secondary_container,
        c.on_secondary_container,
        c.secondary_fixed,
        c.secondary_fixed_dim,
        c.on_secondary_fixed,
        c.on_secondary_fixed_variant,
        c.tertiary,
        c.on_tertiary,
        c.tertiary_container,
        c.on_tertiary_container,
        c.tertiary_fixed,
        c.tertiary_fixed_dim,
        c.on_tertiary_fixed,
        c.on_tertiary_fixed_variant,
        c.error,
        c.on_error,
        c.error_container,
        c.on_error_container,
        c.surface_dim,
        c.surface,
        c.surface_tint,
        c.surface_bright,
        c.surface_container_lowest,
        c.surface_container_low,
        c.surface_container,
        c.surface_container_high,
        c.surface_container_highest,
        c.on_surface,
        c.on_surface_variant,
        c.outline,
        c.outline_variant,
        c.inverse_surface,
        c.inverse_on_surface,
        c.surface_variant,
        c.background,
        c.on_background,
        c.shadow,
        c.scrim,
    ]
}
fn role_digest(colors: [Color; 49]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for Color(r, g, b, a) in colors {
        for byte in [r, g, b, a] {
            h = (h ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    }
    h
}
#[test]
fn all_roles_match_the_frozen_three_seed_reference_at_all_contrast_levels() {
    let seeds = [
        Color::rgb(103, 80, 164),
        Color::rgb(0, 160, 60),
        Color::rgb(0, 80, 255),
    ];
    let standard = [
        0x8fa7a956c41d2ca9,
        0x4c9c1d171d42574b,
        0x6bce9194d7216c61,
        0xef019ef792576117,
        0x1465ec7bf665fe7d,
        0x7ed3d97bc93655cd,
    ];
    let medium_digests = [
        0x38ec8fec3cafaafc,
        0x971cb09357086fa4,
        0x2311859a512eb82d,
        0xd4172bbb22032867,
        0xe0066e6d4ff4a4a7,
        0xd1fc28d32363082e,
    ];
    let high_digests = [
        0x8b8507a9488b5b5b,
        0x2e0e11160fb3d5b1,
        0x7af81d4dc715719f,
        0x539bd52503c11579,
        0xa521477e4d120788,
        0x3da2dcad43960245,
    ];
    let primary_colors = [
        Color::rgb(60, 45, 99),
        Color::rgb(227, 214, 255),
        Color::rgb(12, 63, 23),
        Color::rgb(179, 234, 177),
        Color::rgb(37, 51, 103),
        Color::rgb(213, 218, 255),
    ];
    for (index, seed) in seeds.into_iter().enumerate() {
        for (mode_index, dark) in [false, true].into_iter().enumerate() {
            let i = index * 2 + mode_index;
            let normal = Theme::from_seed(seed, dark);
            let medium = Theme::from_seed_medium_contrast(seed, dark);
            let high = Theme::from_seed_high_contrast(seed, dark);
            assert_eq!(
                role_digest(roles(normal.colors)),
                standard[i],
                "normal {seed:?} dark={dark}"
            );
            assert_eq!(
                role_digest(roles(medium.colors)),
                medium_digests[i],
                "medium {seed:?} dark={dark}"
            );
            assert_eq!(
                role_digest(roles(high.colors)),
                high_digests[i],
                "high {seed:?} dark={dark}"
            );
            assert_eq!(medium.colors.primary, primary_colors[i]);
            assert_eq!(medium.is_dark, dark);
            assert_eq!(medium.primary, medium.colors.primary);
            assert_eq!(medium.on_primary, medium.colors.on_primary);
            assert_eq!(medium.background, medium.colors.surface);
            assert_eq!(medium.on_background, medium.colors.on_surface);
            assert_eq!(medium.container, medium.colors.surface_container);
            assert_eq!(medium.on_container, medium.colors.on_surface);
            assert_eq!(medium.outline, medium.colors.outline);
            assert_eq!(medium.tonal, medium.colors.secondary_container);
            assert_eq!(medium.on_tonal, medium.colors.on_secondary_container);
            assert_eq!(
                medium.input_container,
                medium.colors.surface_container_highest
            );
            let transparent_seed = Color(seed.0, seed.1, seed.2, 0);
            assert_eq!(
                role_digest(roles(
                    Theme::from_seed_medium_contrast(transparent_seed, dark).colors
                )),
                role_digest(roles(medium.colors))
            );
        }
    }
}

#[test]
fn seeded_valid_role_pairs_stay_readable_in_all_contrast_modes() {
    for seed in [
        Color::rgb(103, 80, 164),
        Color::rgb(0, 160, 60),
        Color::rgb(0, 80, 255),
    ] {
        for dark in [false, true] {
            for theme in [
                Theme::from_seed(seed, dark),
                Theme::from_seed_medium_contrast(seed, dark),
                Theme::from_seed_high_contrast(seed, dark),
            ] {
                let c = theme.colors;
                let pairs = [
                    (c.primary, c.on_primary),
                    (c.primary_container, c.on_primary_container),
                    (c.secondary, c.on_secondary),
                    (c.secondary_container, c.on_secondary_container),
                    (c.tertiary, c.on_tertiary),
                    (c.tertiary_container, c.on_tertiary_container),
                    (c.error, c.on_error),
                    (c.error_container, c.on_error_container),
                    (c.inverse_surface, c.inverse_on_surface),
                    (c.background, c.on_background),
                    (c.primary_fixed, c.on_primary_fixed),
                    (c.primary_fixed, c.on_primary_fixed_variant),
                    (c.primary_fixed_dim, c.on_primary_fixed),
                    (c.primary_fixed_dim, c.on_primary_fixed_variant),
                    (c.secondary_fixed, c.on_secondary_fixed),
                    (c.secondary_fixed, c.on_secondary_fixed_variant),
                    (c.secondary_fixed_dim, c.on_secondary_fixed),
                    (c.secondary_fixed_dim, c.on_secondary_fixed_variant),
                    (c.tertiary_fixed, c.on_tertiary_fixed),
                    (c.tertiary_fixed, c.on_tertiary_fixed_variant),
                    (c.tertiary_fixed_dim, c.on_tertiary_fixed),
                    (c.tertiary_fixed_dim, c.on_tertiary_fixed_variant),
                ];
                for (background, ink) in pairs {
                    assert!(
                        contrast(background, ink) >= 4.5,
                        "seed={seed:?} dark={dark} {background:?} / {ink:?}"
                    );
                }
                for surface in [
                    c.surface,
                    c.surface_dim,
                    c.surface_bright,
                    c.surface_container_lowest,
                    c.surface_container_low,
                    c.surface_container,
                    c.surface_container_high,
                    c.surface_container_highest,
                ] {
                    for ink in [c.on_surface, c.on_surface_variant] {
                        assert!(
                            contrast(surface, ink) >= 4.5,
                            "seed={seed:?} dark={dark} {surface:?} / {ink:?}"
                        );
                    }
                }
                assert!(contrast(c.outline, c.surface) >= 3.0);
            }
        }
    }
}

#[test]
fn forced_theme_keeps_distinct_host_pairs_and_does_not_derive_selection_roles() {
    let canvas = (Color(11, 22, 33, 101), Color(220, 230, 240, 201));
    let button = (Color(40, 50, 60, 111), Color(150, 160, 170, 211));
    for dark in [false, true] {
        let t = Theme::from_forced_colors(canvas, button, dark);
        assert_eq!((t.colors.surface, t.colors.on_surface), canvas);
        assert_eq!(
            (t.colors.primary_container, t.colors.on_primary_container),
            button
        );
        assert_eq!(
            (
                t.colors.secondary_container,
                t.colors.on_secondary_container
            ),
            button
        );
        assert_eq!(
            (t.colors.tertiary_container, t.colors.on_tertiary_container),
            button
        );
        assert_eq!(
            (t.colors.inverse_surface, t.colors.inverse_on_surface),
            (canvas.1, canvas.0)
        );
        assert_eq!(t.colors.shadow, Color::TRANSPARENT);
        // Legacy disabled is a derived opaque blend, not a host GrayText role.
        assert_eq!(t.disabled.3, 255);
    }
}

#[test]
fn forced_theme_maps_every_role_to_the_intended_host_pair() {
    let canvas = (Color(11, 22, 33, 101), Color(220, 230, 240, 201));
    let button = (Color(40, 50, 60, 111), Color(150, 160, 170, 211));
    let (surface, ink) = canvas;
    let (face, text) = button;
    let expected = [
        ink,
        surface,
        face,
        text,
        surface,
        face,
        face,
        text,
        text,
        ink,
        surface,
        face,
        text,
        face,
        face,
        text,
        text,
        ink,
        surface,
        face,
        text,
        face,
        face,
        text,
        text,
        ink,
        surface,
        surface,
        ink,
        surface,
        surface,
        ink,
        surface,
        surface,
        surface,
        surface,
        surface,
        surface,
        ink,
        ink,
        ink,
        ink,
        ink,
        surface,
        surface,
        surface,
        ink,
        Color::TRANSPARENT,
        ink,
    ];
    for dark in [false, true] {
        assert_eq!(
            roles(Theme::from_forced_colors(canvas, button, dark).colors),
            expected
        );
    }
}

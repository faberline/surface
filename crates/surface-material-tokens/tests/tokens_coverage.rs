use surface_material_tokens::{
    color::{ColorScheme, ContrastLevel, Rgba, DEFAULT_SEED},
    components,
    density::{Density, TargetMode},
    motion::{
        duration, easing, Easing, MotionScheme, MotionSpeed, MotionTrack, Transition,
        TYPEAHEAD_TIMEOUT_MS,
    },
    shape::{self, CornerRadii},
    typography::{self, TypeRole, TypeStyle},
};

#[test]
fn corner_radii_constructors_and_full_sentinel() {
    assert_eq!(
        CornerRadii::new(1., 2., 3., 4.),
        shape::CornerRadii {
            top_left: 1.,
            top_right: 2.,
            bottom_right: 3.,
            bottom_left: 4.,
        }
    );
    assert_eq!(CornerRadii::all(8.), shape::SMALL);
    assert_eq!(CornerRadii::top(16.), shape::LARGE_TOP);
    assert_eq!(CornerRadii::bottom(12.), CornerRadii::new(0., 0., 12., 12.));
    assert_eq!(CornerRadii::start(16.), shape::LARGE_START);
    assert_eq!(CornerRadii::end(16.), shape::LARGE_END);
    assert_eq!(CornerRadii::full(), shape::FULL);
    assert!(shape::FULL.is_full());
    assert!(!shape::NONE.is_full());
    assert!(!CornerRadii::new(CornerRadii::FULL_RADIUS, 0., 0., 0.).is_full());
    assert!(!CornerRadii::top(CornerRadii::FULL_RADIUS).is_full());
    assert!(!CornerRadii::new(
        CornerRadii::FULL_RADIUS,
        CornerRadii::FULL_RADIUS,
        CornerRadii::FULL_RADIUS,
        0.
    )
    .is_full());
}

#[test]
fn motion_easing_css_and_transition_constructors() {
    assert_eq!(Easing::Linear.to_css(), "linear");
    assert_eq!(easing::STANDARD.to_css(), "cubic-bezier(0.2, 0, 0, 1)");
    let t = Transition::new(duration::MEDIUM2, easing::EMPHASIZED);
    assert_eq!(t.duration_ms, 300.);
    assert_eq!(t.easing, easing::EMPHASIZED);

    for scheme in [MotionScheme::Standard, MotionScheme::Expressive] {
        for track in [MotionTrack::Spatial, MotionTrack::Effects] {
            for speed in [MotionSpeed::Fast, MotionSpeed::Default, MotionSpeed::Slow] {
                let spring = scheme.spring(track, speed);
                assert_eq!(spring.track, track);
                assert!(spring.stiffness > 0.);
                assert!(spring.damping_ratio > 0.);
            }
        }
    }
}

#[test]
fn typography_roles_and_styles() {
    let custom = TypeStyle::new(18., 24., 0.25, typography::WEIGHT_MEDIUM);
    assert_eq!(custom.font_size, 18.);
    assert_eq!(custom.line_height, 24.);
    assert_eq!(custom.letter_spacing, 0.25);
    assert_eq!(custom.weight, 500);

    let mut brand_count = 0;
    for role in TypeRole::ALL {
        let base = role.base();
        let emph = role.emphasized();
        assert_eq!(base.font_size, emph.font_size);
        assert_eq!(base.line_height, emph.line_height);
        assert!(emph.weight >= base.weight);
        assert!(!role.css_name().is_empty());
        if role.uses_brand() {
            brand_count += 1;
        }
    }
    assert_eq!(brand_count, 7);
}

#[test]
fn rgba_helpers_and_contrast_levels() {
    let seed = Rgba::from_hex_rgb(DEFAULT_SEED);
    assert_eq!(seed.to_tuple(), (0x67, 0x50, 0xA4, 255));
    assert_eq!(seed.to_css_hex(), "#6750a4");
    assert_eq!(seed.with_alpha(0x80).to_css_hex(), "#6750a480");

    let black = Rgba::rgb(0, 0, 0);
    let white = Rgba::rgb(255, 255, 255);
    let mid = Rgba::blend(black, white, 0.5);
    assert_eq!(mid, Rgba::rgb(128, 128, 128));
    assert!((black.contrast_ratio(white) - 21.0).abs() < 0.01);
    assert!((white.contrast_ratio(black) - 21.0).abs() < 0.01);
    assert!(Rgba::rgb(5, 5, 5).relative_luminance() < 0.01);

    for contrast in [
        ContrastLevel::Standard,
        ContrastLevel::Medium,
        ContrastLevel::High,
    ] {
        let light = ColorScheme::from_seed_with_contrast(DEFAULT_SEED, false, contrast);
        let dark = ColorScheme::from_seed_with_contrast(DEFAULT_SEED, true, contrast);
        assert_ne!(light.surface, dark.surface);
        assert!(light.primary.contrast_ratio(light.on_primary) > 3.0);
        assert!(dark.primary.contrast_ratio(dark.on_primary) > 3.0);
    }
}

#[test]
fn density_steps_parsing_ordering_and_scaling() {
    assert_eq!(Density::default(), Density::Standard);
    assert!(Density::Dense < Density::Compact);
    assert!(Density::Compact < Density::Comfortable);
    assert!(Density::Comfortable < Density::Standard);

    let cases = [
        (Density::Standard, 0i8, 0.0f32, "0", "standard"),
        (Density::Comfortable, -1, -4.0, "-1", "comfortable"),
        (Density::Compact, -2, -8.0, "-2", "compact"),
        (Density::Dense, -3, -12.0, "-3", "dense"),
    ];
    assert_eq!(Density::ALL.len(), cases.len());
    for (density, step, offset, s, name) in cases {
        assert_eq!(density.step(), step);
        assert_eq!(Density::from_step(step), Some(density));
        assert_eq!(density.offset_px(), offset);
        assert_eq!(density.as_str(), s);
        assert_eq!(density.to_string(), s);
        assert_eq!(Density::parse(s), Some(density));
        assert_eq!(Density::parse(name), Some(density));
    }
    assert_eq!(Density::from_step(1), None);
    assert_eq!(Density::from_step(-4), None);
    assert_eq!(Density::parse(""), None);
    assert_eq!(Density::parse("1"), None);
    assert_eq!(Density::parse("-4"), None);

    // Clamped height and padding scaling.
    assert_eq!(Density::Standard.scale_height(40.0, 28.0), 40.0);
    assert_eq!(Density::Comfortable.scale_height(40.0, 28.0), 36.0);
    assert_eq!(Density::Compact.scale_height(40.0, 28.0), 32.0);
    assert_eq!(Density::Dense.scale_height(40.0, 28.0), 28.0);
    assert_eq!(Density::Dense.scale_height(32.0, 28.0), 28.0);

    assert_eq!(Density::Standard.scale_padding(16.0, 10.0), 16.0);
    assert_eq!(Density::Comfortable.scale_padding(16.0, 10.0), 14.0);
    assert_eq!(Density::Compact.scale_padding(16.0, 10.0), 12.0);
    assert_eq!(Density::Dense.scale_padding(16.0, 10.0), 10.0);
    assert_eq!(Density::Dense.scale_padding(12.0, 10.0), 10.0);
}

#[test]
fn target_mode_routing_and_parsing() {
    assert_eq!(TargetMode::default(), TargetMode::Auto);
    for (mode, label) in [
        (TargetMode::Auto, "auto"),
        (TargetMode::Touch, "touch"),
        (TargetMode::Pointer, "pointer"),
    ] {
        assert_eq!(mode.as_str(), label);
        assert_eq!(mode.to_string(), label);
        assert_eq!(TargetMode::parse(label), Some(mode));
    }
    assert_eq!(TargetMode::parse("invalid"), None);

    // Fine pointer vs coarse pointer hit-target sizing.
    assert_eq!(TargetMode::Auto.hit_target_size(32.0, false), 32.0);
    assert_eq!(TargetMode::Auto.hit_target_size(32.0, true), 48.0);
    assert_eq!(TargetMode::Auto.hit_target_size(56.0, true), 56.0);

    assert_eq!(TargetMode::Pointer.hit_target_size(28.0, false), 28.0);
    assert_eq!(TargetMode::Pointer.hit_target_size(28.0, true), 28.0);

    assert_eq!(TargetMode::Touch.hit_target_size(28.0, false), 48.0);
    assert_eq!(TargetMode::Touch.hit_target_size(28.0, true), 48.0);
    assert_eq!(TargetMode::Touch.hit_target_size(64.0, false), 64.0);
}

#[test]
fn motion_scheme_expressive_default_css_transitions_and_reduced_motion() {
    assert_eq!(MotionScheme::default(), MotionScheme::Expressive);
    assert_eq!(MotionScheme::Expressive.as_str(), "expressive");
    assert_eq!(MotionScheme::Standard.as_str(), "standard");
    assert_eq!(
        MotionScheme::parse("expressive"),
        Some(MotionScheme::Expressive)
    );
    assert_eq!(
        MotionScheme::parse("standard"),
        Some(MotionScheme::Standard)
    );
    assert_eq!(MotionScheme::parse("other"), None);
    assert_eq!(TYPEAHEAD_TIMEOUT_MS, 500);
    assert_eq!(components::menu::TYPEAHEAD_TIMEOUT_MS, TYPEAHEAD_TIMEOUT_MS);

    for scheme in [MotionScheme::Expressive, MotionScheme::Standard] {
        for speed in [MotionSpeed::Fast, MotionSpeed::Default, MotionSpeed::Slow] {
            let spatial = scheme.css_transition(MotionTrack::Spatial, speed);
            assert_eq!(spatial, scheme.to_css_spatial_transition(speed));
            assert!(spatial.duration_ms > 0.0);
            assert!(spatial.to_css().contains("cubic-bezier("));

            let effects = scheme.css_transition(MotionTrack::Effects, speed);
            assert_eq!(effects, scheme.to_css_effects_transition(speed));
            assert!(effects.duration_ms > 0.0);
            match effects.easing {
                Easing::CubicBezier(_, y1, _, y2) => {
                    assert!(y1 <= 1.0 && y2 <= 1.0, "effects curves must not overshoot");
                }
                Easing::Linear => {}
            }
        }
    }

    // Expressive spatial curves carry gentle overshoot (y1 > 1.0).
    for speed in [MotionSpeed::Fast, MotionSpeed::Default, MotionSpeed::Slow] {
        let t = MotionScheme::Expressive.to_css_spatial_transition(speed);
        match t.easing {
            Easing::CubicBezier(_, y1, _, _) => assert!(y1 > 1.0),
            Easing::Linear => panic!("expected cubic-bezier for expressive spatial"),
        }
    }

    let reduced_spatial = MotionScheme::reduced_motion_transition(MotionTrack::Spatial);
    assert_eq!(reduced_spatial, Transition::new(0.0, Easing::Linear));
    assert_eq!(reduced_spatial.to_css(), "0ms linear");

    let reduced_effects = MotionScheme::reduced_motion_transition(MotionTrack::Effects);
    assert_eq!(reduced_effects, Transition::new(100.0, Easing::Linear));
    assert_eq!(reduced_effects.to_css(), "100ms linear");
}

#[test]
fn all_40_component_family_metrics_respect_density_clamps() {
    let family_heights: &[(&str, f32, f32)] = &[
        (
            "button",
            components::button::SMALL.min_height,
            components::button::MIN_VISUAL_HEIGHT,
        ),
        (
            "icon_button",
            components::icon_button::HEIGHT,
            components::icon_button::MIN_VISUAL_HEIGHT,
        ),
        (
            "segmented_button",
            components::segmented_button::HEIGHT,
            components::segmented_button::MIN_VISUAL_HEIGHT,
        ),
        (
            "button_group",
            components::button_group::HEIGHT,
            components::button_group::MIN_VISUAL_HEIGHT,
        ),
        (
            "split_button",
            components::split_button::HEIGHT,
            components::split_button::MIN_VISUAL_HEIGHT,
        ),
        (
            "fab",
            components::fab::HEIGHT,
            components::fab::MIN_VISUAL_HEIGHT,
        ),
        (
            "extended_fab",
            components::fab::EXTENDED_HEIGHT,
            components::fab::EXTENDED_MIN_VISUAL_HEIGHT,
        ),
        (
            "fab_menu",
            components::fab::MENU_ITEM_HEIGHT,
            components::fab::MENU_ITEM_MIN_VISUAL_HEIGHT,
        ),
        (
            "text_field",
            components::text_field::FACE_MIN_HEIGHT,
            components::text_field::MIN_VISUAL_HEIGHT,
        ),
        (
            "checkbox",
            components::checkbox::ROW_HEIGHT,
            components::checkbox::MIN_VISUAL_HEIGHT,
        ),
        (
            "radio",
            components::radio::ROW_HEIGHT,
            components::radio::MIN_VISUAL_HEIGHT,
        ),
        (
            "switch",
            components::switch::ROW_HEIGHT,
            components::switch::MIN_VISUAL_HEIGHT,
        ),
        (
            "select",
            components::select::HEIGHT,
            components::select::MIN_VISUAL_HEIGHT,
        ),
        (
            "slider",
            components::slider::HEIGHT,
            components::slider::MIN_VISUAL_HEIGHT,
        ),
        (
            "chip",
            components::chip::HEIGHT,
            components::chip::MIN_VISUAL_HEIGHT,
        ),
        (
            "scroll_field",
            components::scroll_field::ROW_HEIGHT,
            components::scroll_field::MIN_VISUAL_HEIGHT,
        ),
        (
            "menu",
            components::menu::ITEM_HEIGHT,
            components::menu::MIN_VISUAL_HEIGHT,
        ),
        (
            "search",
            components::search::BAR_HEIGHT,
            components::search::MIN_VISUAL_HEIGHT,
        ),
        (
            "card_pad",
            components::card::CONTENT_PADDING,
            components::card::MIN_CONTENT_PADDING,
        ),
        (
            "dialog_pad",
            components::dialog::PADDING,
            components::dialog::MIN_PADDING,
        ),
        (
            "sheet_pad",
            components::sheet::PADDING,
            components::sheet::MIN_PADDING,
        ),
        (
            "side_sheet_header",
            components::sheet::SIDE_HEADER_HEIGHT,
            components::sheet::SIDE_HEADER_MIN_VISUAL_HEIGHT,
        ),
        (
            "carousel_gap",
            components::carousel::GAP,
            components::carousel::MIN_GAP,
        ),
        (
            "divider",
            components::divider::THICKNESS,
            components::divider::THICKNESS,
        ),
        (
            "list",
            components::list::ONE_LINE_HEIGHT,
            components::list::MIN_VISUAL_HEIGHT,
        ),
        (
            "tooltip",
            components::tooltip::PLAIN_MIN_HEIGHT,
            components::tooltip::MIN_VISUAL_HEIGHT,
        ),
        (
            "app_bar",
            components::app_bar::SMALL_HEIGHT,
            components::app_bar::MIN_VISUAL_HEIGHT,
        ),
        (
            "nav_bar",
            components::nav_bar::HEIGHT,
            components::nav_bar::MIN_VISUAL_HEIGHT,
        ),
        (
            "nav_rail",
            components::nav_rail::ITEM_HEIGHT,
            components::nav_rail::MIN_VISUAL_HEIGHT,
        ),
        (
            "nav_drawer",
            components::nav_drawer::ITEM_HEIGHT,
            components::nav_drawer::MIN_VISUAL_HEIGHT,
        ),
        (
            "tabs",
            components::tabs::HEIGHT,
            components::tabs::MIN_VISUAL_HEIGHT,
        ),
        (
            "toolbar",
            components::toolbar::DOCKED_HEIGHT,
            components::toolbar::MIN_VISUAL_HEIGHT,
        ),
        (
            "badge",
            components::badge::LABEL_HEIGHT,
            components::badge::MIN_VISUAL_HEIGHT,
        ),
        (
            "banner",
            components::banner::HEIGHT,
            components::banner::MIN_VISUAL_HEIGHT,
        ),
        (
            "snackbar",
            components::snackbar::SINGLE_LINE_HEIGHT,
            components::snackbar::MIN_VISUAL_HEIGHT,
        ),
        (
            "progress_circular",
            components::progress::CIRCULAR_SIZE,
            components::progress::CIRCULAR_MIN_VISUAL_HEIGHT,
        ),
        (
            "loading_indicator",
            components::progress::LOADING_SIZE,
            components::progress::LOADING_MIN_VISUAL_HEIGHT,
        ),
        (
            "table_row",
            components::table::ROW_HEIGHT,
            components::table::MIN_VISUAL_HEIGHT,
        ),
        (
            "date_picker_day",
            components::date_picker::DAY_CELL_SIZE,
            components::date_picker::MIN_VISUAL_HEIGHT,
        ),
        (
            "time_picker_input",
            components::time_picker::INPUT_HEIGHT,
            components::time_picker::MIN_VISUAL_HEIGHT,
        ),
    ];
    assert_eq!(family_heights.len(), 40);

    for &(family, base, min) in family_heights {
        assert!(base >= min, "{family}: base {base} < min {min}");
        assert!(min > 0.0, "{family}: min must be positive");
        for density in Density::ALL {
            let scaled = density.scale_height(base, min);
            assert!(
                scaled >= min && scaled <= base,
                "{family} @ {density:?}: scaled {scaled} out of [{min}, {base}]"
            );
        }
    }
}

#[test]
fn dynamic_palettes_use_only_seed_rgb_and_keep_the_requested_contrast() {
    for dark in [false, true] {
        for contrast in [
            ContrastLevel::Standard,
            ContrastLevel::Medium,
            ContrastLevel::High,
        ] {
            let expected = ColorScheme::from_seed_with_contrast(0x0548ea, dark, contrast);
            for alpha in [0, 127, 255] {
                let seed = Rgba::new(5, 72, 234, alpha);
                assert_eq!(ColorScheme::from_rgba(seed, dark, contrast), expected);
            }
        }
    }
}

#[test]
fn custom_density_steps_keep_their_authored_order_and_fractional_sizes() {
    let curve = surface_material_tokens::density::DensityCurve::new(56., 52., 49.5, 46.);
    assert_eq!(
        Density::ALL.map(|density| curve.at(density)),
        [56., 52., 49.5, 46.]
    );
}

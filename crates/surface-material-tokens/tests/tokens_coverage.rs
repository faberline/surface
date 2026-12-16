use surface_material_tokens::{
    color::{ColorScheme, ContrastLevel, Rgba, DEFAULT_SEED},
    motion::{duration, easing, Easing, MotionScheme, MotionSpeed, MotionTrack, Transition},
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

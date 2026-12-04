use surface::{FontFamily, TextStyle};
use surface_material::typography::{self as t, TypeFamilies, TypeRole};

#[test]
fn every_role_keeps_its_metrics_and_uses_the_selected_family() {
    use TypeRole::*;
    // AndroidX TypeScaleTokens v0_103, bacd394bc5be186756fbef533089f6bed368a526.
    let roles: [(TypeRole, TextStyle, TextStyle, bool); 15] = [
        (
            DisplayLarge,
            t::DISPLAY_LARGE,
            t::DISPLAY_LARGE_EMPHASIZED,
            true,
        ),
        (
            DisplayMedium,
            t::DISPLAY_MEDIUM,
            t::DISPLAY_MEDIUM_EMPHASIZED,
            true,
        ),
        (
            DisplaySmall,
            t::DISPLAY_SMALL,
            t::DISPLAY_SMALL_EMPHASIZED,
            true,
        ),
        (
            HeadlineLarge,
            t::HEADLINE_LARGE,
            t::HEADLINE_LARGE_EMPHASIZED,
            true,
        ),
        (
            HeadlineMedium,
            t::HEADLINE_MEDIUM,
            t::HEADLINE_MEDIUM_EMPHASIZED,
            true,
        ),
        (
            HeadlineSmall,
            t::HEADLINE_SMALL,
            t::HEADLINE_SMALL_EMPHASIZED,
            true,
        ),
        (TitleLarge, t::TITLE_LARGE, t::TITLE_LARGE_EMPHASIZED, true),
        (
            TitleMedium,
            t::TITLE_MEDIUM,
            t::TITLE_MEDIUM_EMPHASIZED,
            false,
        ),
        (TitleSmall, t::TITLE_SMALL, t::TITLE_SMALL_EMPHASIZED, false),
        (BodyLarge, t::BODY_LARGE, t::BODY_LARGE_EMPHASIZED, false),
        (BodyMedium, t::BODY_MEDIUM, t::BODY_MEDIUM_EMPHASIZED, false),
        (BodySmall, t::BODY_SMALL, t::BODY_SMALL_EMPHASIZED, false),
        (LabelLarge, t::LABEL_LARGE, t::LABEL_LARGE_EMPHASIZED, false),
        (
            LabelMedium,
            t::LABEL_MEDIUM,
            t::LABEL_MEDIUM_EMPHASIZED,
            false,
        ),
        (LabelSmall, t::LABEL_SMALL, t::LABEL_SMALL_EMPHASIZED, false),
    ];
    let brand = FontFamily::Named("Brand example".into());
    let plain = FontFamily::Named("Plain example".into());
    let cases = [
        (
            TypeFamilies::default(),
            FontFamily::Default,
            FontFamily::Default,
        ),
        (
            TypeFamilies::new(brand.clone(), FontFamily::Default),
            brand.clone(),
            FontFamily::Default,
        ),
        (
            TypeFamilies::new(FontFamily::Default, plain.clone()),
            FontFamily::Default,
            plain.clone(),
        ),
        (
            TypeFamilies::new(brand.clone(), plain.clone()),
            brand,
            plain,
        ),
    ];
    for (families, brand, plain) in cases {
        for (role, base, emphasized, uses_brand) in roles.clone() {
            let family = if uses_brand { &brand } else { &plain };
            for (actual, mut expected) in [
                (families.base(role), base),
                (families.emphasized(role), emphasized),
            ] {
                expected.family = family.clone();
                assert_eq!(actual, expected, "{role:?}");
            }
        }
    }
}

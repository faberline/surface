use super::*;

#[test]
fn icon_and_label_spacing_uses_the_matching_button_size() {
    use ButtonGroupSize::*;
    for (size, icon, gap) in [
        (ExtraSmall, 20., 4.),
        (Small, 20., 8.),
        (Medium, 24., 8.),
        (Large, 32., 12.),
        (ExtraLarge, 40., 16.),
    ] {
        assert_eq!(
            (size.tokens().text_icon, size.tokens().icon_gap),
            (icon, gap)
        );
    }
}

#[test]
fn disabled_button_faces_keep_the_fill_ink_and_unselected_outline() {
    use ButtonGroupAppearance::*;
    for theme in [Theme::light(), Theme::dark()] {
        let palette = theme.colors;
        for appearance in [Elevated, Filled, Tonal, Outlined] {
            for selection in [None, Some(false), Some(true)] {
                let colors = button_colors(&theme, appearance, selection, true, None);
                let stroke = (appearance == Outlined && selection != Some(true))
                    .then_some(palette.outline_variant);
                assert_eq!(
                    colors,
                    (
                        alpha(palette.on_surface, 26),
                        alpha(palette.on_surface, 97),
                        stroke
                    )
                );
            }
        }
    }
}

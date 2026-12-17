//! Read the user's text size, pointer kind and locale direction.

#[cfg(test)]
mod tests {
    use super::*;
    use surface_app::TextDirection;

    #[test]
    fn web_readings_become_preferences() {
        let large = from_web(Some(24.), Some(true), "", "ar-EG");
        assert_eq!(large.text_scale, Some(1.5));
        assert_eq!(large.coarse_pointer, Some(true));
        assert_eq!(large.direction, Some(TextDirection::RightToLeft));
        // The page's own `dir` wins over the browser language.
        let authored = from_web(None, None, "ltr", "ar-EG");
        assert_eq!(authored.text_scale, None);
        assert_eq!(authored.coarse_pointer, None);
        assert_eq!(authored.direction, Some(TextDirection::LeftToRight));
        assert_eq!(
            from_web(Some(16.), Some(false), "rtl", "en").direction,
            Some(TextDirection::RightToLeft)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_reports_a_text_scale_and_a_fine_pointer() {
        let preferences = read_macos();
        assert!(preferences.text_scale.is_some_and(|scale| scale > 0.));
        assert_eq!(preferences.coarse_pointer, Some(false));
    }
}

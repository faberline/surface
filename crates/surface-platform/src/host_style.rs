//! CSS and attributes of the hidden text element. One line box equals the
//! caret line.
use surface::{PasswordMode, TextInputHints};

pub(crate) const BASE_CSS: &str = "position:fixed;opacity:0;width:320px;padding:0;margin:0;border:0;resize:none;pointer-events:none;overflow:hidden;white-space:pre;z-index:-1;";

/// `left`/`top` are CSS pixels (canvas rect + caret x/y). `height` is the caret height.
pub(crate) fn caret_css(left: f64, top: f64, height: f32) -> String {
    let h = height.max(1.0);
    format!("{BASE_CSS}left:{left}px;top:{top}px;height:{h}px;line-height:{h}px;font-size:{h}px;")
}

/// What the web host sets on its text element for one field.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FieldAttributes {
    /// The `type` of an `<input>`. `None` keeps the `<textarea>`.
    pub input_type: Option<&'static str>,
    pub input_mode: &'static str,
    pub enter_key_hint: Option<&'static str>,
    pub autocomplete: String,
    pub spellcheck: bool,
}

pub(crate) fn field_attributes(hints: Option<&TextInputHints>) -> FieldAttributes {
    let default = TextInputHints::new();
    let hints = hints.unwrap_or(&default);
    FieldAttributes {
        input_type: match hints.password {
            PasswordMode::Off => None,
            PasswordMode::Hidden => Some("password"),
            PasswordMode::Shown => Some("text"),
        },
        input_mode: hints.input_mode.as_str(),
        enter_key_hint: hints.enter_key_hint.map(|hint| hint.as_str()),
        autocomplete: hints.autocomplete.clone().unwrap_or_else(|| "off".into()),
        spellcheck: hints.spellcheck,
    }
}

#[cfg(test)]
mod tests {
    use super::{caret_css, field_attributes};
    use surface::{EnterKeyHint, InputMode, PasswordMode, TextInputHints};

    /// The value of one CSS property in a declaration list.
    fn prop(css: &str, name: &str) -> String {
        css.split(';')
            .filter_map(|part| part.split_once(':'))
            .find(|(key, _)| key.trim() == name)
            .map(|(_, value)| value.trim().to_owned())
            .unwrap_or_else(|| panic!("missing css property {name} in {css}"))
    }

    #[test]
    fn top_and_left_follow_the_caret() {
        let css = caret_css(10.5, 200., 24.);
        assert_eq!(prop(&css, "left"), "10.5px");
        assert_eq!(prop(&css, "top"), "200px");
    }

    #[test]
    fn line_box_equals_the_caret_height_for_two_heights() {
        for h in [24., 40.] {
            let css = caret_css(0., 0., h);
            let expected = format!("{h}px");
            assert_eq!(prop(&css, "height"), expected);
            assert_eq!(prop(&css, "line-height"), expected);
            assert_eq!(prop(&css, "font-size"), expected);
        }
    }

    #[test]
    fn height_never_collapses_below_one_pixel() {
        let css = caret_css(0., 0., 0.);
        assert_eq!(prop(&css, "height"), "1px");
    }

    #[test]
    fn host_stays_invisible_and_ignores_pointer_input() {
        let css = caret_css(0., 0., 24.);
        assert_eq!(prop(&css, "opacity"), "0");
        assert_eq!(prop(&css, "pointer-events"), "none");
        assert_eq!(prop(&css, "position"), "fixed");
        assert_eq!(prop(&css, "white-space"), "pre");
    }

    #[test]
    fn a_plain_field_keeps_the_textarea_with_no_suggestions() {
        let plain = field_attributes(None);
        assert_eq!(plain.input_type, None);
        assert_eq!(plain.input_mode, "text");
        assert_eq!(plain.enter_key_hint, None);
        assert_eq!(plain.autocomplete, "off");
        assert!(!plain.spellcheck);
    }

    #[test]
    fn a_password_field_uses_an_input_element() {
        for (mode, input_type) in [
            (PasswordMode::Hidden, "password"),
            (PasswordMode::Shown, "text"),
        ] {
            let hints = TextInputHints::new().password(mode);
            assert_eq!(field_attributes(Some(&hints)).input_type, Some(input_type));
        }
    }

    #[test]
    fn hints_become_web_attributes() {
        let hints = TextInputHints::new()
            .input_mode(InputMode::Telephone)
            .enter_key_hint(EnterKeyHint::Send)
            .autocomplete("tel")
            .spellcheck(true);
        let attributes = field_attributes(Some(&hints));
        assert_eq!(attributes.input_type, None);
        assert_eq!(attributes.input_mode, "tel");
        assert_eq!(attributes.enter_key_hint, Some("send"));
        assert_eq!(attributes.autocomplete, "tel");
        assert!(attributes.spellcheck);
    }
}

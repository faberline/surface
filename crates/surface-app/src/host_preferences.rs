//! The user settings a host reports to the app.

/// The reading direction of the user's locale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextDirection {
    LeftToRight,
    RightToLeft,
}

impl TextDirection {
    /// The direction of a BCP 47 or POSIX locale tag, such as `ar-EG` or
    /// `he_IL`. `None` for an empty tag. A script subtag decides before the
    /// language does.
    pub fn from_locale(tag: &str) -> Option<Self> {
        let mut parts = tag.split(['-', '_']);
        let language = parts.next().filter(|language| !language.is_empty())?;
        let script = parts.find(|part| part.len() == 4);
        let right = match script {
            Some(script) => ["adlm", "arab", "hebr", "nkoo", "rohg", "syrc", "thaa"]
                .iter()
                .any(|known| script.eq_ignore_ascii_case(known)),
            None => [
                "ar", "ckb", "dv", "fa", "he", "iw", "ji", "ks", "ps", "sd", "ug", "ur", "yi",
            ]
            .iter()
            .any(|known| language.eq_ignore_ascii_case(known)),
        };
        Some(if right {
            Self::RightToLeft
        } else {
            Self::LeftToRight
        })
    }
}

/// The user's settings, as far as the host can tell. A field is `None` when
/// the platform cannot report it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct HostPreferences {
    /// The system text size relative to the platform default.
    pub text_scale: Option<f32>,
    /// Whether the primary pointer is coarse (touch).
    pub coarse_pointer: Option<bool>,
    /// The reading direction of the locale.
    pub direction: Option<TextDirection>,
}

impl HostPreferences {
    /// A nonfinite or nonpositive scale is not a report.
    pub fn with_text_scale(mut self, scale: f32) -> Self {
        self.text_scale = (scale.is_finite() && scale > 0.).then_some(scale);
        self
    }

    pub fn with_coarse_pointer(mut self, coarse: bool) -> Self {
        self.coarse_pointer = Some(coarse);
        self
    }

    pub fn with_direction(mut self, direction: TextDirection) -> Self {
        self.direction = Some(direction);
        self
    }
}

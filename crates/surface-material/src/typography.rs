//! The Material 3 type scale as renderer-independent text styles.
//!
//! Values come from `TypeScaleTokens.kt` in androidx-main: size, line height,
//! letter spacing and weight (androidx/compose/material3/material3/src/
//! commonMain/kotlin/androidx/compose/material3/tokens/TypeScaleTokens.kt).
//! material-web carries the same tracking values. The constants use the default font family. Callers
//! can opt into Brand and Plain families with [`TypeFamilies`]. There is no
//! per-locale scale.
//! The bundled renderer applies letter spacing during text layout.
use surface::{FontFamily, TextStyle};

const fn role(size: f32, line_height: f32, letter_spacing: f32, weight: u16) -> TextStyle {
    TextStyle {
        font_size: size,
        line_height: Some(line_height),
        weight,
        letter_spacing,
        family: FontFamily::Default,
    }
}
const REGULAR: u16 = TextStyle::WEIGHT_REGULAR;
const MEDIUM: u16 = TextStyle::WEIGHT_MEDIUM;
const BOLD: u16 = TextStyle::WEIGHT_BOLD;

pub const DISPLAY_LARGE: TextStyle = role(57., 64., -0.25, REGULAR);
pub const DISPLAY_MEDIUM: TextStyle = role(45., 52., 0., REGULAR);
pub const DISPLAY_SMALL: TextStyle = role(36., 44., 0., REGULAR);
pub const HEADLINE_LARGE: TextStyle = role(32., 40., 0., REGULAR);
pub const HEADLINE_MEDIUM: TextStyle = role(28., 36., 0., REGULAR);
pub const HEADLINE_SMALL: TextStyle = role(24., 32., 0., REGULAR);
pub const TITLE_LARGE: TextStyle = role(22., 28., 0., REGULAR);
pub const TITLE_MEDIUM: TextStyle = role(16., 24., 0.15, MEDIUM);
pub const TITLE_SMALL: TextStyle = role(14., 20., 0.1, MEDIUM);
pub const BODY_LARGE: TextStyle = role(16., 24., 0.5, REGULAR);
pub const BODY_MEDIUM: TextStyle = role(14., 20., 0.25, REGULAR);
pub const BODY_SMALL: TextStyle = role(12., 16., 0.4, REGULAR);
pub const LABEL_LARGE: TextStyle = role(14., 20., 0.1, MEDIUM);
pub const LABEL_MEDIUM: TextStyle = role(12., 16., 0.5, MEDIUM);
pub const LABEL_SMALL: TextStyle = role(11., 16., 0.5, MEDIUM);

pub const DISPLAY_LARGE_EMPHASIZED: TextStyle = role(57., 64., -0.25, MEDIUM);
pub const DISPLAY_MEDIUM_EMPHASIZED: TextStyle = role(45., 52., 0., MEDIUM);
pub const DISPLAY_SMALL_EMPHASIZED: TextStyle = role(36., 44., 0., MEDIUM);
pub const HEADLINE_LARGE_EMPHASIZED: TextStyle = role(32., 40., 0., MEDIUM);
pub const HEADLINE_MEDIUM_EMPHASIZED: TextStyle = role(28., 36., 0., MEDIUM);
pub const HEADLINE_SMALL_EMPHASIZED: TextStyle = role(24., 32., 0., MEDIUM);
pub const TITLE_LARGE_EMPHASIZED: TextStyle = role(22., 28., 0., MEDIUM);
pub const TITLE_MEDIUM_EMPHASIZED: TextStyle = role(16., 24., 0.15, BOLD);
pub const TITLE_SMALL_EMPHASIZED: TextStyle = role(14., 20., 0.1, BOLD);
pub const BODY_LARGE_EMPHASIZED: TextStyle = role(16., 24., 0.5, MEDIUM);
pub const BODY_MEDIUM_EMPHASIZED: TextStyle = role(14., 20., 0.25, MEDIUM);
pub const BODY_SMALL_EMPHASIZED: TextStyle = role(12., 16., 0.4, MEDIUM);
pub const LABEL_LARGE_EMPHASIZED: TextStyle = role(14., 20., 0.1, BOLD);
pub const LABEL_MEDIUM_EMPHASIZED: TextStyle = role(12., 16., 0.5, BOLD);
pub const LABEL_SMALL_EMPHASIZED: TextStyle = role(11., 16., 0.5, BOLD);

/// One of the fifteen Material type roles. Each also has an emphasized style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeRole {
    DisplayLarge,
    DisplayMedium,
    DisplaySmall,
    HeadlineLarge,
    HeadlineMedium,
    HeadlineSmall,
    TitleLarge,
    TitleMedium,
    TitleSmall,
    BodyLarge,
    BodyMedium,
    BodySmall,
    LabelLarge,
    LabelMedium,
    LabelSmall,
}

impl TypeRole {
    fn styles(self) -> (TextStyle, TextStyle) {
        match self {
            Self::DisplayLarge => (DISPLAY_LARGE, DISPLAY_LARGE_EMPHASIZED),
            Self::DisplayMedium => (DISPLAY_MEDIUM, DISPLAY_MEDIUM_EMPHASIZED),
            Self::DisplaySmall => (DISPLAY_SMALL, DISPLAY_SMALL_EMPHASIZED),
            Self::HeadlineLarge => (HEADLINE_LARGE, HEADLINE_LARGE_EMPHASIZED),
            Self::HeadlineMedium => (HEADLINE_MEDIUM, HEADLINE_MEDIUM_EMPHASIZED),
            Self::HeadlineSmall => (HEADLINE_SMALL, HEADLINE_SMALL_EMPHASIZED),
            Self::TitleLarge => (TITLE_LARGE, TITLE_LARGE_EMPHASIZED),
            Self::TitleMedium => (TITLE_MEDIUM, TITLE_MEDIUM_EMPHASIZED),
            Self::TitleSmall => (TITLE_SMALL, TITLE_SMALL_EMPHASIZED),
            Self::BodyLarge => (BODY_LARGE, BODY_LARGE_EMPHASIZED),
            Self::BodyMedium => (BODY_MEDIUM, BODY_MEDIUM_EMPHASIZED),
            Self::BodySmall => (BODY_SMALL, BODY_SMALL_EMPHASIZED),
            Self::LabelLarge => (LABEL_LARGE, LABEL_LARGE_EMPHASIZED),
            Self::LabelMedium => (LABEL_MEDIUM, LABEL_MEDIUM_EMPHASIZED),
            Self::LabelSmall => (LABEL_SMALL, LABEL_SMALL_EMPHASIZED),
        }
    }

    fn uses_brand(self) -> bool {
        matches!(
            self,
            Self::DisplayLarge
                | Self::DisplayMedium
                | Self::DisplaySmall
                | Self::HeadlineLarge
                | Self::HeadlineMedium
                | Self::HeadlineSmall
                | Self::TitleLarge
        )
    }
}

/// Family requests for the Material Brand and Plain type roles.
///
/// Apply these requests to the styles you select. The renderer handles font
/// lookup and falls back to the default when a named family is unavailable.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TypeFamilies {
    pub brand: FontFamily,
    pub plain: FontFamily,
}

impl TypeFamilies {
    pub fn new(brand: FontFamily, plain: FontFamily) -> Self {
        Self { brand, plain }
    }

    /// Return the base role with its Brand or Plain family request.
    pub fn base(&self, role: TypeRole) -> TextStyle {
        self.apply(role, role.styles().0)
    }

    /// Return the emphasized role with the same family category as the base.
    pub fn emphasized(&self, role: TypeRole) -> TextStyle {
        self.apply(role, role.styles().1)
    }

    fn apply(&self, role: TypeRole, mut style: TextStyle) -> TextStyle {
        style.family = if role.uses_brand() {
            self.brand.clone()
        } else {
            self.plain.clone()
        };
        style
    }
}

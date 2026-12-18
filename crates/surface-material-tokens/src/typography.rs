//! Material 3 type scale tokens matching `TypeScaleTokens.kt` (androidx-main).

/// Regular font weight (400).
pub const WEIGHT_REGULAR: u16 = 400;
/// Medium font weight (500).
pub const WEIGHT_MEDIUM: u16 = 500;
/// Bold font weight (700).
pub const WEIGHT_BOLD: u16 = 700;

/// Default plain typeface stack for HTML output.
pub const DEFAULT_TYPEFACE_PLAIN: &str = "system-ui, sans-serif";
/// Default brand typeface stack for HTML output.
pub const DEFAULT_TYPEFACE_BRAND: &str = "system-ui, sans-serif";

/// Plain-data typography measurements in logical pixels (dp).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub font_size: f32,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub weight: u16,
}

impl TypeStyle {
    pub const fn new(font_size: f32, line_height: f32, letter_spacing: f32, weight: u16) -> Self {
        Self {
            font_size,
            line_height,
            letter_spacing,
            weight,
        }
    }
}

const fn role(size: f32, line_height: f32, letter_spacing: f32, weight: u16) -> TypeStyle {
    TypeStyle::new(size, line_height, letter_spacing, weight)
}

pub const DISPLAY_LARGE: TypeStyle = role(57., 64., -0.25, WEIGHT_REGULAR);
pub const DISPLAY_MEDIUM: TypeStyle = role(45., 52., 0., WEIGHT_REGULAR);
pub const DISPLAY_SMALL: TypeStyle = role(36., 44., 0., WEIGHT_REGULAR);
pub const HEADLINE_LARGE: TypeStyle = role(32., 40., 0., WEIGHT_REGULAR);
pub const HEADLINE_MEDIUM: TypeStyle = role(28., 36., 0., WEIGHT_REGULAR);
pub const HEADLINE_SMALL: TypeStyle = role(24., 32., 0., WEIGHT_REGULAR);
pub const TITLE_LARGE: TypeStyle = role(22., 28., 0., WEIGHT_REGULAR);
pub const TITLE_MEDIUM: TypeStyle = role(16., 24., 0.15, WEIGHT_MEDIUM);
pub const TITLE_SMALL: TypeStyle = role(14., 20., 0.1, WEIGHT_MEDIUM);
pub const BODY_LARGE: TypeStyle = role(16., 24., 0.5, WEIGHT_REGULAR);
pub const BODY_MEDIUM: TypeStyle = role(14., 20., 0.25, WEIGHT_REGULAR);
pub const BODY_SMALL: TypeStyle = role(12., 16., 0.4, WEIGHT_REGULAR);
pub const LABEL_LARGE: TypeStyle = role(14., 20., 0.1, WEIGHT_MEDIUM);
pub const LABEL_MEDIUM: TypeStyle = role(12., 16., 0.5, WEIGHT_MEDIUM);
pub const LABEL_SMALL: TypeStyle = role(11., 16., 0.5, WEIGHT_MEDIUM);

pub const DISPLAY_LARGE_EMPHASIZED: TypeStyle = role(57., 64., -0.25, WEIGHT_MEDIUM);
pub const DISPLAY_MEDIUM_EMPHASIZED: TypeStyle = role(45., 52., 0., WEIGHT_MEDIUM);
pub const DISPLAY_SMALL_EMPHASIZED: TypeStyle = role(36., 44., 0., WEIGHT_MEDIUM);
pub const HEADLINE_LARGE_EMPHASIZED: TypeStyle = role(32., 40., 0., WEIGHT_MEDIUM);
pub const HEADLINE_MEDIUM_EMPHASIZED: TypeStyle = role(28., 36., 0., WEIGHT_MEDIUM);
pub const HEADLINE_SMALL_EMPHASIZED: TypeStyle = role(24., 32., 0., WEIGHT_MEDIUM);
pub const TITLE_LARGE_EMPHASIZED: TypeStyle = role(22., 28., 0., WEIGHT_MEDIUM);
pub const TITLE_MEDIUM_EMPHASIZED: TypeStyle = role(16., 24., 0.15, WEIGHT_BOLD);
pub const TITLE_SMALL_EMPHASIZED: TypeStyle = role(14., 20., 0.1, WEIGHT_BOLD);
pub const BODY_LARGE_EMPHASIZED: TypeStyle = role(16., 24., 0.5, WEIGHT_MEDIUM);
pub const BODY_MEDIUM_EMPHASIZED: TypeStyle = role(14., 20., 0.25, WEIGHT_MEDIUM);
pub const BODY_SMALL_EMPHASIZED: TypeStyle = role(12., 16., 0.4, WEIGHT_MEDIUM);
pub const LABEL_LARGE_EMPHASIZED: TypeStyle = role(14., 20., 0.1, WEIGHT_BOLD);
pub const LABEL_MEDIUM_EMPHASIZED: TypeStyle = role(12., 16., 0.5, WEIGHT_BOLD);
pub const LABEL_SMALL_EMPHASIZED: TypeStyle = role(11., 16., 0.5, WEIGHT_BOLD);

/// The fifteen Material 3 type roles. Each has a base and an emphasized style.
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
    pub const ALL: [Self; 15] = [
        Self::DisplayLarge,
        Self::DisplayMedium,
        Self::DisplaySmall,
        Self::HeadlineLarge,
        Self::HeadlineMedium,
        Self::HeadlineSmall,
        Self::TitleLarge,
        Self::TitleMedium,
        Self::TitleSmall,
        Self::BodyLarge,
        Self::BodyMedium,
        Self::BodySmall,
        Self::LabelLarge,
        Self::LabelMedium,
        Self::LabelSmall,
    ];

    pub const fn base(self) -> TypeStyle {
        match self {
            Self::DisplayLarge => DISPLAY_LARGE,
            Self::DisplayMedium => DISPLAY_MEDIUM,
            Self::DisplaySmall => DISPLAY_SMALL,
            Self::HeadlineLarge => HEADLINE_LARGE,
            Self::HeadlineMedium => HEADLINE_MEDIUM,
            Self::HeadlineSmall => HEADLINE_SMALL,
            Self::TitleLarge => TITLE_LARGE,
            Self::TitleMedium => TITLE_MEDIUM,
            Self::TitleSmall => TITLE_SMALL,
            Self::BodyLarge => BODY_LARGE,
            Self::BodyMedium => BODY_MEDIUM,
            Self::BodySmall => BODY_SMALL,
            Self::LabelLarge => LABEL_LARGE,
            Self::LabelMedium => LABEL_MEDIUM,
            Self::LabelSmall => LABEL_SMALL,
        }
    }

    pub const fn emphasized(self) -> TypeStyle {
        match self {
            Self::DisplayLarge => DISPLAY_LARGE_EMPHASIZED,
            Self::DisplayMedium => DISPLAY_MEDIUM_EMPHASIZED,
            Self::DisplaySmall => DISPLAY_SMALL_EMPHASIZED,
            Self::HeadlineLarge => HEADLINE_LARGE_EMPHASIZED,
            Self::HeadlineMedium => HEADLINE_MEDIUM_EMPHASIZED,
            Self::HeadlineSmall => HEADLINE_SMALL_EMPHASIZED,
            Self::TitleLarge => TITLE_LARGE_EMPHASIZED,
            Self::TitleMedium => TITLE_MEDIUM_EMPHASIZED,
            Self::TitleSmall => TITLE_SMALL_EMPHASIZED,
            Self::BodyLarge => BODY_LARGE_EMPHASIZED,
            Self::BodyMedium => BODY_MEDIUM_EMPHASIZED,
            Self::BodySmall => BODY_SMALL_EMPHASIZED,
            Self::LabelLarge => LABEL_LARGE_EMPHASIZED,
            Self::LabelMedium => LABEL_MEDIUM_EMPHASIZED,
            Self::LabelSmall => LABEL_SMALL_EMPHASIZED,
        }
    }

    /// True for Display, Headline and Title Large roles (Brand typeface family).
    pub const fn uses_brand(self) -> bool {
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

    /// Kebab-case role name for `--md-sys-typescale-<name>-*` custom properties.
    pub const fn css_name(self) -> &'static str {
        match self {
            Self::DisplayLarge => "display-large",
            Self::DisplayMedium => "display-medium",
            Self::DisplaySmall => "display-small",
            Self::HeadlineLarge => "headline-large",
            Self::HeadlineMedium => "headline-medium",
            Self::HeadlineSmall => "headline-small",
            Self::TitleLarge => "title-large",
            Self::TitleMedium => "title-medium",
            Self::TitleSmall => "title-small",
            Self::BodyLarge => "body-large",
            Self::BodyMedium => "body-medium",
            Self::BodySmall => "body-small",
            Self::LabelLarge => "label-large",
            Self::LabelMedium => "label-medium",
            Self::LabelSmall => "label-small",
        }
    }
}

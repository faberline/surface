//! Renderer-neutral text style values shared by layout, paint and renderers.
use serde::{Deserialize, Serialize};

/// A font family request. Renderers choose the face; `Default` is their sans.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FontFamily {
    #[default]
    Default,
    Named(String),
}

/// How a node participates in an application's text size preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextScaling {
    /// Scale typography and keep the node's layout constraints.
    #[default]
    Scale,
    /// Allow a fixed height to become a minimum height when text grows.
    Expand,
    /// Keep the size of a symbol represented by a font glyph.
    Fixed,
}

impl TextScaling {
    pub(crate) fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The complete set of text attributes a renderer needs to shape a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    pub font_size: f32,
    /// Absolute line height in logical pixels. `None` means `font_size * 1.5`.
    pub line_height: Option<f32>,
    /// CSS-style weight from 1 to 1000. Regular is 400.
    pub weight: u16,
    /// Extra advance between text units, in logical pixels.
    ///
    /// The bundled renderer applies it before wrapping. Joined cursive text
    /// and a single shaped cluster keep their internal spacing. For each
    /// paragraph, negative spacing is limited to the negative of its smallest
    /// positive glyph advance. This keeps each glyph hitbox nonnegative.
    pub letter_spacing: f32,
    pub family: FontFamily,
}
impl TextStyle {
    /// Scale the lengths that shape text. Keep font family and weight.
    pub fn scaled(mut self, factor: f32) -> Self {
        self.font_size *= factor;
        self.line_height = self.line_height.map(|height| height * factor);
        self.letter_spacing *= factor;
        self
    }
    pub const WEIGHT_REGULAR: u16 = 400;
    pub const WEIGHT_MEDIUM: u16 = 500;
    pub const WEIGHT_BOLD: u16 = 700;
    /// The line height used when a style does not set one, as a multiple of size.
    const DEFAULT_LINE_HEIGHT_FACTOR: f32 = 1.5;

    pub const fn new(font_size: f32) -> Self {
        Self {
            font_size,
            line_height: None,
            weight: Self::WEIGHT_REGULAR,
            letter_spacing: 0.,
            family: FontFamily::Default,
        }
    }
    pub fn line_height_px(&self) -> f32 {
        self.line_height
            .unwrap_or(self.font_size * Self::DEFAULT_LINE_HEIGHT_FACTOR)
    }
    /// A legacy style carries only a size. Its paint output predates this module.
    pub fn is_legacy(&self) -> bool {
        self.line_height.is_none()
            && self.weight == Self::WEIGHT_REGULAR
            && self.letter_spacing == 0.
            && self.family == FontFamily::Default
    }
    /// Ratio between this style's line height and the default 1.5 factor that
    /// a size-only measurer reports. `None` when no line height is set.
    pub(crate) fn line_height_scale(&self) -> Option<f32> {
        self.line_height
            .map(|lh| lh / (self.font_size * Self::DEFAULT_LINE_HEIGHT_FACTOR))
    }
}

pub(crate) fn is_regular_weight(weight: &u16) -> bool {
    *weight == TextStyle::WEIGHT_REGULAR
}
pub(crate) fn regular_weight() -> u16 {
    TextStyle::WEIGHT_REGULAR
}
pub(crate) fn is_zero(value: &f32) -> bool {
    *value == 0.
}
pub(crate) fn is_default_family(family: &FontFamily) -> bool {
    matches!(family, FontFamily::Default)
}

fn is_false(value: &bool) -> bool {
    !*value
}

/// One inline styled run inside a rich text node (#106).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextSpan {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<u16>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub monospace: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<crate::Color>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
}

impl TextSpan {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            weight: None,
            italic: false,
            monospace: false,
            color: None,
            link: None,
        }
    }

    pub fn weight(mut self, weight: u16) -> Self {
        self.weight = Some(weight);
        self
    }

    pub fn medium(self) -> Self {
        self.weight(TextStyle::WEIGHT_MEDIUM)
    }

    pub fn bold(self) -> Self {
        self.weight(TextStyle::WEIGHT_BOLD)
    }

    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    pub fn monospace(mut self) -> Self {
        self.monospace = true;
        self
    }

    pub fn color(mut self, color: crate::Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn link(mut self, target: impl Into<String>) -> Self {
        self.link = Some(target.into());
        self
    }
}

//! Material 3 color roles generated from a seed via the HCT tonal-spot scheme.

use material_colors::{
    color::Argb,
    dynamic_color::{DynamicScheme, Variant},
    scheme::Scheme,
    theme::ThemeBuilder,
};

/// Default Material 3 seed color (`#6750A4`) matching `Theme::light()` and `Theme::dark()`.
pub const DEFAULT_SEED: u32 = 0x6750A4;

/// Four-channel 8-bit sRGBA color value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENT: Self = Self::new(0, 0, 0, 0);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Construct an opaque color from a 24-bit `0xRRGGBB` value.
    /// Any upper alpha byte (such as `0xFFRRGGBB`) is ignored.
    pub const fn from_hex_rgb(hex: u32) -> Self {
        Self::rgb(
            ((hex >> 16) & 0xFF) as u8,
            ((hex >> 8) & 0xFF) as u8,
            (hex & 0xFF) as u8,
        )
    }

    pub const fn to_tuple(self) -> (u8, u8, u8, u8) {
        (self.r, self.g, self.b, self.a)
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Format as lowercase CSS hex (`#rrggbb` when opaque, `#rrggbbaa` otherwise).
    pub fn to_css_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// Linearly blend `overlay` over `base` using `alpha` in `[0.0, 1.0]`.
    pub fn blend(base: Self, overlay: Self, alpha: f32) -> Self {
        let channel =
            |a: u8, b: u8| (f32::from(a) * (1. - alpha) + f32::from(b) * alpha).round() as u8;
        Self::rgb(
            channel(base.r, overlay.r),
            channel(base.g, overlay.g),
            channel(base.b, overlay.b),
        )
    }

    /// Relative luminance per WCAG 2.x (sRGB channels only; ignores alpha).
    pub fn relative_luminance(self) -> f64 {
        let linear = |channel: u8| {
            let s = f64::from(channel) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// WCAG 2.x contrast ratio between two opaque colors (range `1.0..=21.0`).
    pub fn contrast_ratio(self, other: Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
        (lighter + 0.05) / (darker + 0.05)
    }
}

/// Material 3 contrast level for dynamic scheme generation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    #[default]
    Standard,
    Medium,
    High,
}

/// Complete set of 49 Material 3 color roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ColorScheme {
    pub primary: Rgba,
    pub on_primary: Rgba,
    pub primary_container: Rgba,
    pub on_primary_container: Rgba,
    pub inverse_primary: Rgba,
    pub primary_fixed: Rgba,
    pub primary_fixed_dim: Rgba,
    pub on_primary_fixed: Rgba,
    pub on_primary_fixed_variant: Rgba,
    pub secondary: Rgba,
    pub on_secondary: Rgba,
    pub secondary_container: Rgba,
    pub on_secondary_container: Rgba,
    pub secondary_fixed: Rgba,
    pub secondary_fixed_dim: Rgba,
    pub on_secondary_fixed: Rgba,
    pub on_secondary_fixed_variant: Rgba,
    pub tertiary: Rgba,
    pub on_tertiary: Rgba,
    pub tertiary_container: Rgba,
    pub on_tertiary_container: Rgba,
    pub tertiary_fixed: Rgba,
    pub tertiary_fixed_dim: Rgba,
    pub on_tertiary_fixed: Rgba,
    pub on_tertiary_fixed_variant: Rgba,
    pub error: Rgba,
    pub on_error: Rgba,
    pub error_container: Rgba,
    pub on_error_container: Rgba,
    pub surface_dim: Rgba,
    pub surface: Rgba,
    pub surface_tint: Rgba,
    pub surface_bright: Rgba,
    pub surface_container_lowest: Rgba,
    pub surface_container_low: Rgba,
    pub surface_container: Rgba,
    pub surface_container_high: Rgba,
    pub surface_container_highest: Rgba,
    pub on_surface: Rgba,
    pub on_surface_variant: Rgba,
    pub outline: Rgba,
    pub outline_variant: Rgba,
    pub inverse_surface: Rgba,
    pub inverse_on_surface: Rgba,
    pub surface_variant: Rgba,
    pub background: Rgba,
    pub on_background: Rgba,
    pub shadow: Rgba,
    pub scrim: Rgba,
}

impl ColorScheme {
    /// Generate the standard light scheme for [`DEFAULT_SEED`] (`#6750A4`).
    pub fn light() -> Self {
        Self::from_seed(DEFAULT_SEED, false)
    }

    /// Generate the standard dark scheme for [`DEFAULT_SEED`] (`#6750A4`).
    pub fn dark() -> Self {
        Self::from_seed(DEFAULT_SEED, true)
    }

    /// Generate the medium-contrast light scheme for [`DEFAULT_SEED`].
    pub fn medium_contrast_light() -> Self {
        Self::from_seed_medium_contrast(DEFAULT_SEED, false)
    }

    /// Generate the medium-contrast dark scheme for [`DEFAULT_SEED`].
    pub fn medium_contrast_dark() -> Self {
        Self::from_seed_medium_contrast(DEFAULT_SEED, true)
    }

    /// Generate the high-contrast light scheme for [`DEFAULT_SEED`].
    pub fn high_contrast_light() -> Self {
        Self::from_seed_high_contrast(DEFAULT_SEED, false)
    }

    /// Generate the high-contrast dark scheme for [`DEFAULT_SEED`].
    pub fn high_contrast_dark() -> Self {
        Self::from_seed_high_contrast(DEFAULT_SEED, true)
    }

    /// Generate a standard-contrast HCT tonal-spot scheme from a `0xRRGGBB` seed.
    pub fn from_seed(seed: u32, dark: bool) -> Self {
        let theme = ThemeBuilder::with_source(seed_argb(Rgba::from_hex_rgb(seed))).build();
        Self::from_material_scheme(if dark {
            theme.schemes.dark
        } else {
            theme.schemes.light
        })
    }

    /// Generate a medium-contrast (`0.5`) HCT tonal-spot scheme from a `0xRRGGBB` seed.
    pub fn from_seed_medium_contrast(seed: u32, dark: bool) -> Self {
        Self::from_material_scheme(
            DynamicScheme::by_variant(
                seed_argb(Rgba::from_hex_rgb(seed)),
                &Variant::TonalSpot,
                dark,
                Some(0.5),
            )
            .into(),
        )
    }

    /// Generate a high-contrast (`1.0`) HCT tonal-spot scheme from a `0xRRGGBB` seed.
    pub fn from_seed_high_contrast(seed: u32, dark: bool) -> Self {
        Self::from_material_scheme(
            DynamicScheme::by_variant(
                seed_argb(Rgba::from_hex_rgb(seed)),
                &Variant::TonalSpot,
                dark,
                Some(1.0),
            )
            .into(),
        )
    }

    /// Generate a scheme from a `0xRRGGBB` seed at the requested contrast level.
    pub fn from_seed_with_contrast(seed: u32, dark: bool, contrast: ContrastLevel) -> Self {
        match contrast {
            ContrastLevel::Standard => Self::from_seed(seed, dark),
            ContrastLevel::Medium => Self::from_seed_medium_contrast(seed, dark),
            ContrastLevel::High => Self::from_seed_high_contrast(seed, dark),
        }
    }

    /// Generate a scheme from an [`Rgba`] seed (ignoring its alpha channel).
    pub fn from_rgba(seed: Rgba, dark: bool, contrast: ContrastLevel) -> Self {
        let hex = ((seed.r as u32) << 16) | ((seed.g as u32) << 8) | (seed.b as u32);
        Self::from_seed_with_contrast(hex, dark, contrast)
    }

    /// Construct a forced-colors scheme from `(background, foreground)` system color pairs.
    pub fn forced_colors(canvas: (Rgba, Rgba), button: (Rgba, Rgba)) -> Self {
        let (surface, ink) = canvas;
        let (button_face, button_text) = button;
        Self {
            primary: ink,
            on_primary: surface,
            primary_container: button_face,
            on_primary_container: button_text,
            inverse_primary: surface,
            primary_fixed: button_face,
            primary_fixed_dim: button_face,
            on_primary_fixed: button_text,
            on_primary_fixed_variant: button_text,
            secondary: ink,
            on_secondary: surface,
            secondary_container: button_face,
            on_secondary_container: button_text,
            secondary_fixed: button_face,
            secondary_fixed_dim: button_face,
            on_secondary_fixed: button_text,
            on_secondary_fixed_variant: button_text,
            tertiary: ink,
            on_tertiary: surface,
            tertiary_container: button_face,
            on_tertiary_container: button_text,
            tertiary_fixed: button_face,
            tertiary_fixed_dim: button_face,
            on_tertiary_fixed: button_text,
            on_tertiary_fixed_variant: button_text,
            error: ink,
            on_error: surface,
            error_container: surface,
            on_error_container: ink,
            surface_dim: surface,
            surface,
            surface_tint: ink,
            surface_bright: surface,
            surface_container_lowest: surface,
            surface_container_low: surface,
            surface_container: surface,
            surface_container_high: surface,
            surface_container_highest: surface,
            on_surface: ink,
            on_surface_variant: ink,
            outline: ink,
            outline_variant: ink,
            inverse_surface: ink,
            inverse_on_surface: surface,
            surface_variant: surface,
            background: surface,
            on_background: ink,
            shadow: Rgba::TRANSPARENT,
            scrim: ink,
        }
    }

    /// Return all 49 roles as `(kebab-case-name, Rgba)` pairs for `--md-sys-color-*` generation.
    pub const fn css_roles(&self) -> [(&'static str, Rgba); 49] {
        [
            ("primary", self.primary),
            ("on-primary", self.on_primary),
            ("primary-container", self.primary_container),
            ("on-primary-container", self.on_primary_container),
            ("inverse-primary", self.inverse_primary),
            ("primary-fixed", self.primary_fixed),
            ("primary-fixed-dim", self.primary_fixed_dim),
            ("on-primary-fixed", self.on_primary_fixed),
            ("on-primary-fixed-variant", self.on_primary_fixed_variant),
            ("secondary", self.secondary),
            ("on-secondary", self.on_secondary),
            ("secondary-container", self.secondary_container),
            ("on-secondary-container", self.on_secondary_container),
            ("secondary-fixed", self.secondary_fixed),
            ("secondary-fixed-dim", self.secondary_fixed_dim),
            ("on-secondary-fixed", self.on_secondary_fixed),
            (
                "on-secondary-fixed-variant",
                self.on_secondary_fixed_variant,
            ),
            ("tertiary", self.tertiary),
            ("on-tertiary", self.on_tertiary),
            ("tertiary-container", self.tertiary_container),
            ("on-tertiary-container", self.on_tertiary_container),
            ("tertiary-fixed", self.tertiary_fixed),
            ("tertiary-fixed-dim", self.tertiary_fixed_dim),
            ("on-tertiary-fixed", self.on_tertiary_fixed),
            ("on-tertiary-fixed-variant", self.on_tertiary_fixed_variant),
            ("error", self.error),
            ("on-error", self.on_error),
            ("error-container", self.error_container),
            ("on-error-container", self.on_error_container),
            ("surface-dim", self.surface_dim),
            ("surface", self.surface),
            ("surface-tint", self.surface_tint),
            ("surface-bright", self.surface_bright),
            ("surface-container-lowest", self.surface_container_lowest),
            ("surface-container-low", self.surface_container_low),
            ("surface-container", self.surface_container),
            ("surface-container-high", self.surface_container_high),
            ("surface-container-highest", self.surface_container_highest),
            ("on-surface", self.on_surface),
            ("on-surface-variant", self.on_surface_variant),
            ("outline", self.outline),
            ("outline-variant", self.outline_variant),
            ("inverse-surface", self.inverse_surface),
            ("inverse-on-surface", self.inverse_on_surface),
            ("surface-variant", self.surface_variant),
            ("background", self.background),
            ("on-background", self.on_background),
            ("shadow", self.shadow),
            ("scrim", self.scrim),
        ]
    }

    fn from_material_scheme(scheme: Scheme) -> Self {
        let color = |c: Argb| Rgba::new(c.red, c.green, c.blue, c.alpha);
        Self {
            primary: color(scheme.primary),
            on_primary: color(scheme.on_primary),
            primary_container: color(scheme.primary_container),
            on_primary_container: color(scheme.on_primary_container),
            inverse_primary: color(scheme.inverse_primary),
            primary_fixed: color(scheme.primary_fixed),
            primary_fixed_dim: color(scheme.primary_fixed_dim),
            on_primary_fixed: color(scheme.on_primary_fixed),
            on_primary_fixed_variant: color(scheme.on_primary_fixed_variant),
            secondary: color(scheme.secondary),
            on_secondary: color(scheme.on_secondary),
            secondary_container: color(scheme.secondary_container),
            on_secondary_container: color(scheme.on_secondary_container),
            secondary_fixed: color(scheme.secondary_fixed),
            secondary_fixed_dim: color(scheme.secondary_fixed_dim),
            on_secondary_fixed: color(scheme.on_secondary_fixed),
            on_secondary_fixed_variant: color(scheme.on_secondary_fixed_variant),
            tertiary: color(scheme.tertiary),
            on_tertiary: color(scheme.on_tertiary),
            tertiary_container: color(scheme.tertiary_container),
            on_tertiary_container: color(scheme.on_tertiary_container),
            tertiary_fixed: color(scheme.tertiary_fixed),
            tertiary_fixed_dim: color(scheme.tertiary_fixed_dim),
            on_tertiary_fixed: color(scheme.on_tertiary_fixed),
            on_tertiary_fixed_variant: color(scheme.on_tertiary_fixed_variant),
            error: color(scheme.error),
            on_error: color(scheme.on_error),
            error_container: color(scheme.error_container),
            on_error_container: color(scheme.on_error_container),
            surface_dim: color(scheme.surface_dim),
            surface: color(scheme.surface),
            surface_tint: color(scheme.surface_tint),
            surface_bright: color(scheme.surface_bright),
            surface_container_lowest: color(scheme.surface_container_lowest),
            surface_container_low: color(scheme.surface_container_low),
            surface_container: color(scheme.surface_container),
            surface_container_high: color(scheme.surface_container_high),
            surface_container_highest: color(scheme.surface_container_highest),
            on_surface: color(scheme.on_surface),
            on_surface_variant: color(scheme.on_surface_variant),
            outline: color(scheme.outline),
            outline_variant: color(scheme.outline_variant),
            inverse_surface: color(scheme.inverse_surface),
            inverse_on_surface: color(scheme.inverse_on_surface),
            surface_variant: color(scheme.surface_variant),
            background: color(scheme.background),
            on_background: color(scheme.on_background),
            shadow: color(scheme.shadow),
            scrim: color(scheme.scrim),
        }
    }
}

fn seed_argb(seed: Rgba) -> Argb {
    Argb {
        alpha: 255,
        red: seed.r,
        green: seed.g,
        blue: seed.b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_seed_matches_rgb_components() {
        let seed = Rgba::from_hex_rgb(DEFAULT_SEED);
        assert_eq!(seed, Rgba::rgb(103, 80, 164));
        assert_eq!(seed.to_css_hex(), "#6750a4");
        assert_eq!(Rgba::from_hex_rgb(0xFF6750A4), seed);
        assert_eq!(Rgba::new(103, 80, 164, 128).to_css_hex(), "#6750a480");
    }

    #[test]
    fn default_schemes_meet_primary_text_contrast() {
        for scheme in [
            ColorScheme::light(),
            ColorScheme::dark(),
            ColorScheme::high_contrast_light(),
            ColorScheme::high_contrast_dark(),
        ] {
            assert!(scheme.primary.contrast_ratio(scheme.on_primary) >= 4.5);
            assert!(scheme.surface.contrast_ratio(scheme.on_surface) >= 4.5);
            assert!(scheme.error.contrast_ratio(scheme.on_error) >= 4.5);
        }
    }

    #[test]
    fn css_roles_have_unique_kebab_names() {
        let scheme = ColorScheme::light();
        let roles = scheme.css_roles();
        assert_eq!(roles.len(), 49);
        let mut names: Vec<&str> = roles.iter().map(|(name, _)| *name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 49);
    }

    #[test]
    fn custom_seed_differs_from_default() {
        let default_light = ColorScheme::light();
        let teal_light = ColorScheme::from_seed(0x006A6A, false);
        assert_ne!(default_light.primary, teal_light.primary);
    }
}

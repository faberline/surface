//! Material color roles, generated from a seed with the HCT tonal-spot scheme.
use material_colors::{
    color::Argb,
    dynamic_color::{DynamicScheme, Variant},
    scheme::Scheme,
    theme::ThemeBuilder,
};
use surface::Color;

#[derive(Clone, Copy, Debug)]
pub struct ColorScheme {
    pub primary: Color,
    pub on_primary: Color,
    pub primary_container: Color,
    pub on_primary_container: Color,
    pub inverse_primary: Color,
    pub primary_fixed: Color,
    pub primary_fixed_dim: Color,
    pub on_primary_fixed: Color,
    pub on_primary_fixed_variant: Color,
    pub secondary: Color,
    pub on_secondary: Color,
    pub secondary_container: Color,
    pub on_secondary_container: Color,
    pub secondary_fixed: Color,
    pub secondary_fixed_dim: Color,
    pub on_secondary_fixed: Color,
    pub on_secondary_fixed_variant: Color,
    pub tertiary: Color,
    pub on_tertiary: Color,
    pub tertiary_container: Color,
    pub on_tertiary_container: Color,
    pub tertiary_fixed: Color,
    pub tertiary_fixed_dim: Color,
    pub on_tertiary_fixed: Color,
    pub on_tertiary_fixed_variant: Color,
    pub error: Color,
    pub on_error: Color,
    pub error_container: Color,
    pub on_error_container: Color,
    pub surface_dim: Color,
    pub surface: Color,
    pub surface_tint: Color,
    pub surface_bright: Color,
    pub surface_container_lowest: Color,
    pub surface_container_low: Color,
    pub surface_container: Color,
    pub surface_container_high: Color,
    pub surface_container_highest: Color,
    pub on_surface: Color,
    pub on_surface_variant: Color,
    pub outline: Color,
    pub outline_variant: Color,
    pub inverse_surface: Color,
    pub inverse_on_surface: Color,
    pub surface_variant: Color,
    pub background: Color,
    pub on_background: Color,
    pub shadow: Color,
    pub scrim: Color,
}
impl ColorScheme {
    pub fn from_seed(seed: Color, dark: bool) -> Self {
        let theme = ThemeBuilder::with_source(seed_argb(seed)).build();
        Self::from_material_scheme(if dark {
            theme.schemes.dark
        } else {
            theme.schemes.light
        })
    }

    pub(super) fn medium_contrast(seed: Color, dark: bool) -> Self {
        Self::from_material_scheme(
            DynamicScheme::by_variant(seed_argb(seed), &Variant::TonalSpot, dark, Some(0.5)).into(),
        )
    }

    pub(super) fn high_contrast(seed: Color, dark: bool) -> Self {
        Self::from_material_scheme(
            DynamicScheme::by_variant(seed_argb(seed), &Variant::TonalSpot, dark, Some(1.)).into(),
        )
    }

    pub(super) fn forced_colors(canvas: (Color, Color), button: (Color, Color)) -> Self {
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
            // A transparent shadow does not substitute for a visible edge.
            shadow: Color::TRANSPARENT,
            scrim: ink,
        }
    }

    fn from_material_scheme(scheme: Scheme) -> Self {
        let color = |c: Argb| Color(c.red, c.green, c.blue, c.alpha);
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

fn seed_argb(seed: Color) -> Argb {
    Argb {
        alpha: 255,
        red: seed.0,
        green: seed.1,
        blue: seed.2,
    }
}

pub(crate) fn blend(base: Color, overlay: Color, alpha: f32) -> Color {
    let c = |a: u8, b: u8| (a as f32 * (1. - alpha) + b as f32 * alpha).round() as u8;
    Color::rgb(
        c(base.0, overlay.0),
        c(base.1, overlay.1),
        c(base.2, overlay.2),
    )
}

//! Material 3 elevation shadow levels (key and ambient layers).

use crate::color::Rgba;

/// Key shadow alpha as a percentage of the shadow color alpha (30%).
pub const KEY_ALPHA_PERCENT: u8 = 30;
/// Ambient shadow alpha as a percentage of the shadow color alpha (15%).
pub const AMBIENT_ALPHA_PERCENT: u8 = 15;

/// Material 3 elevation levels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Elevation {
    #[default]
    Level0,
    Level1,
    Level2,
    Level3,
    Level4,
    Level5,
}

/// One drop-shadow layer in logical pixels with an integer alpha percentage (`0..=100`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowLayer {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub spread: f32,
    pub alpha_percent: u8,
}

impl ShadowLayer {
    pub const NONE: Self = Self::new(0., 0., 0., 0., 0);

    pub const fn new(
        offset_x: f32,
        offset_y: f32,
        blur: f32,
        spread: f32,
        alpha_percent: u8,
    ) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            spread,
            alpha_percent,
        }
    }

    /// Resolve the final 8-bit alpha channel from a shadow color's alpha byte,
    /// using the same rounded integer scaling as `surface-material`.
    pub const fn alpha_u8(self, shadow_alpha: u8) -> u8 {
        ((shadow_alpha as u16 * self.alpha_percent as u16 + 50) / 100) as u8
    }

    /// Apply this layer's alpha percentage to `shadow`.
    pub const fn color(self, shadow: Rgba) -> Rgba {
        if self.alpha_percent == 0 {
            Rgba::TRANSPARENT
        } else {
            Rgba::new(shadow.r, shadow.g, shadow.b, self.alpha_u8(shadow.a))
        }
    }
}

impl Elevation {
    pub const ALL: [Self; 6] = [
        Self::Level0,
        Self::Level1,
        Self::Level2,
        Self::Level3,
        Self::Level4,
        Self::Level5,
    ];

    pub const fn level(self) -> u8 {
        match self {
            Self::Level0 => 0,
            Self::Level1 => 1,
            Self::Level2 => 2,
            Self::Level3 => 3,
            Self::Level4 => 4,
            Self::Level5 => 5,
        }
    }

    /// Ambient and key shadow layers in `[ambient, key]` order, matching `Theme::elevation`.
    pub const fn shadows(self) -> [ShadowLayer; 2] {
        shadows(self)
    }

    pub const fn ambient(self) -> ShadowLayer {
        self.shadows()[0]
    }

    pub const fn key(self) -> ShadowLayer {
        self.shadows()[1]
    }
}

/// Ambient and key shadow layers in `[ambient, key]` order for `level`.
pub const fn shadows(level: Elevation) -> [ShadowLayer; 2] {
    match level {
        Elevation::Level0 => [ShadowLayer::NONE, ShadowLayer::NONE],
        Elevation::Level1 => [
            ShadowLayer::new(0., 1., 3., 1., AMBIENT_ALPHA_PERCENT),
            ShadowLayer::new(0., 1., 2., 0., KEY_ALPHA_PERCENT),
        ],
        Elevation::Level2 => [
            ShadowLayer::new(0., 2., 6., 2., AMBIENT_ALPHA_PERCENT),
            ShadowLayer::new(0., 1., 2., 0., KEY_ALPHA_PERCENT),
        ],
        Elevation::Level3 => [
            ShadowLayer::new(0., 4., 8., 3., AMBIENT_ALPHA_PERCENT),
            ShadowLayer::new(0., 1., 3., 0., KEY_ALPHA_PERCENT),
        ],
        Elevation::Level4 => [
            ShadowLayer::new(0., 6., 10., 4., AMBIENT_ALPHA_PERCENT),
            ShadowLayer::new(0., 2., 3., 0., KEY_ALPHA_PERCENT),
        ],
        Elevation::Level5 => [
            ShadowLayer::new(0., 8., 12., 6., AMBIENT_ALPHA_PERCENT),
            ShadowLayer::new(0., 4., 4., 0., KEY_ALPHA_PERCENT),
        ],
    }
}

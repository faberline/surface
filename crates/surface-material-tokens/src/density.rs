//! Material Design 3 density scale (`0` / `-1` / `-2` / `-3`) and hit-target
//! routing (`TargetMode::Auto` / `Touch` / `Pointer`).
//!
//! Every density step shifts visual control height by `-4.0 dp`, clamped to
//! each component family's minimum safe visual height so text and icons stay
//! legible. Hit targets adapt automatically between fine desktop pointers and
//! coarse touch pointers via [`TargetMode`].

use core::fmt;

/// Material Design 3 density scale in `-4 dp` steps (`0` down to `-3`).
#[repr(i8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Density {
    /// High-density data grids, inspector toolbars, and dense tables (`-12 dp`).
    Dense = -3,
    /// Desktop apps and developer tools (`-8 dp`).
    Compact = -2,
    /// Content-rich dashboards and moderate desktop panels (`-4 dp`).
    Comfortable = -1,
    /// Default Material 3 layout, touch-first and balanced web pages (`0 dp`).
    #[default]
    Standard = 0,
}

impl Density {
    /// All density steps ordered from standard (`0`) to dense (`-3`).
    pub const ALL: [Self; 4] = [
        Self::Standard,
        Self::Comfortable,
        Self::Compact,
        Self::Dense,
    ];

    /// Logical pixel decrement per density step.
    pub const STEP_PX: f32 = 4.0;

    /// Signed integer density step (`0`, `-1`, `-2`, or `-3`).
    pub const fn step(self) -> i8 {
        self as i8
    }

    /// Construct a [`Density`] from its signed integer step (`0`, `-1`, `-2`, `-3`).
    pub const fn from_step(step: i8) -> Option<Self> {
        match step {
            0 => Some(Self::Standard),
            -1 => Some(Self::Comfortable),
            -2 => Some(Self::Compact),
            -3 => Some(Self::Dense),
            _ => None,
        }
    }

    /// Logical pixel height offset for this density (`0.0`, `-4.0`, `-8.0`, `-12.0`).
    pub const fn offset_px(self) -> f32 {
        match self {
            Self::Standard => 0.0,
            Self::Comfortable => -4.0,
            Self::Compact => -8.0,
            Self::Dense => -12.0,
        }
    }

    /// Canonical HTML `data-sm-density` attribute value (`"0"`, `"-1"`, `"-2"`, `"-3"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "0",
            Self::Comfortable => "-1",
            Self::Compact => "-2",
            Self::Dense => "-3",
        }
    }

    /// Parse a density string (`"0"`, `"-1"`, `"-2"`, `"-3"`, or case-insensitive
    /// variant names `"standard"`, `"comfortable"`, `"compact"`, `"dense"`).
    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        match trimmed {
            "0" => Some(Self::Standard),
            "-1" => Some(Self::Comfortable),
            "-2" => Some(Self::Compact),
            "-3" => Some(Self::Dense),
            _ if trimmed.eq_ignore_ascii_case("standard") => Some(Self::Standard),
            _ if trimmed.eq_ignore_ascii_case("comfortable") => Some(Self::Comfortable),
            _ if trimmed.eq_ignore_ascii_case("compact") => Some(Self::Compact),
            _ if trimmed.eq_ignore_ascii_case("dense") => Some(Self::Dense),
            _ => None,
        }
    }

    /// Scale a base visual height by [`Self::offset_px`], clamped to `min_px`.
    pub fn scale_height(self, base_px: f32, min_px: f32) -> f32 {
        (base_px + self.offset_px()).max(min_px)
    }

    /// Scale a base padding value at half the density step (`offset_px * 0.5`),
    /// clamped to `min_px`.
    pub fn scale_padding(self, base_px: f32, min_px: f32) -> f32 {
        (base_px + self.offset_px() * 0.5).max(min_px)
    }
}

/// The visual size of one component family at each density step.
///
/// Most families follow [`Density::scale_height`] (`-4 dp` per step). The
/// MD3 UX contract gives some families a different curve (tables, toolbars,
/// banners, navigation items). Each such curve is defined once here, and
/// both the Canvas components and the generated `tokens.css`
/// (`--sm-<family>-density-height` per `data-sm-density`) read it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityCurve {
    pub standard: f32,
    pub comfortable: f32,
    pub compact: f32,
    pub dense: f32,
}

impl DensityCurve {
    pub const fn new(standard: f32, comfortable: f32, compact: f32, dense: f32) -> Self {
        Self {
            standard,
            comfortable,
            compact,
            dense,
        }
    }

    /// The size at `density`.
    pub const fn at(self, density: Density) -> f32 {
        match density {
            Density::Standard => self.standard,
            Density::Comfortable => self.comfortable,
            Density::Compact => self.compact,
            Density::Dense => self.dense,
        }
    }
}

impl Density {
    /// The size of a family with a contract-defined curve at this density.
    pub const fn resolve(self, curve: DensityCurve) -> f32 {
        curve.at(self)
    }
}

impl fmt::Display for Density {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Controls how interactive hit targets expand relative to compact visual bounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TargetMode {
    /// Fine pointer uses compact visual bounds; coarse/touch expands to `48 dp`.
    #[default]
    Auto,
    /// Always expand hit targets to at least `MIN_TOUCH_TARGET` (`48 dp`).
    Touch,
    /// Always match compact visual bounds even on coarse pointers.
    Pointer,
}

impl TargetMode {
    /// Canonical HTML `data-sm-target` attribute value (`"auto"`, `"touch"`, `"pointer"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Touch => "touch",
            Self::Pointer => "pointer",
        }
    }

    /// Parse a target mode string (`"auto"`, `"touch"`, or `"pointer"`).
    pub fn parse(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed.eq_ignore_ascii_case("auto") {
            Some(Self::Auto)
        } else if trimmed.eq_ignore_ascii_case("touch") {
            Some(Self::Touch)
        } else if trimmed.eq_ignore_ascii_case("pointer") {
            Some(Self::Pointer)
        } else {
            None
        }
    }

    /// Whether the `48 dp` minimum touch target applies for this mode and pointer type.
    pub const fn enforces_touch_target(self, is_coarse_pointer: bool) -> bool {
        match self {
            Self::Touch => true,
            Self::Auto => is_coarse_pointer,
            Self::Pointer => false,
        }
    }

    /// Resolve the interactive hit-target size from a visual size and pointer coarseness.
    ///
    /// Returns `visual_size.max(MIN_TOUCH_TARGET)` when [`Self::Touch`] or
    /// (`Self::Auto && is_coarse_pointer`); otherwise returns `visual_size`.
    pub fn hit_target_size(self, visual_size: f32, is_coarse_pointer: bool) -> f32 {
        if self.enforces_touch_target(is_coarse_pointer) {
            visual_size.max(crate::components::state::MIN_TOUCH_TARGET)
        } else {
            visual_size
        }
    }
}

impl fmt::Display for TargetMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

use glyphon::{
    cosmic_text::{Align, AttrsList, BufferLine, LineEnding},
    fontdb::{Stretch, Style},
};
use glyphon::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};
use std::sync::Arc;
use surface::{FontFamily, Rect, TextAlignment, TextCluster, TextLayout, TextMeasurer, TextStyle};

/// The family that the sans-serif alias names. `FontFamily::Default` shapes
/// with it, and `add_font` only widens the default family's weights for faces
/// that carry this name.
const DEFAULT_FAMILY: &str = "Tuffy";
const CJK_FAMILY: &str = "Noto Sans CJK TC";
// This in-memory name is not an OpenType family name. It keeps the bundled
// face distinct from a caller's subsequently added same-family face.
const BUNDLED_MEDIUM_FAMILY: &str = "\0surface-bundled-cjk-medium";
#[cfg(target_arch = "wasm32")]
const CJK_FONT: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Subset.otf");
#[cfg(not(target_arch = "wasm32"))]
const CJK_FONT: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Regular.otf");
#[cfg(target_arch = "wasm32")]
const CJK_MEDIUM: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Medium-Subset.otf");
#[cfg(not(target_arch = "wasm32"))]
const CJK_MEDIUM: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Medium.otf");
#[cfg(target_arch = "wasm32")]
const CJK_BOLD: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Bold-Subset.otf");
#[cfg(not(target_arch = "wasm32"))]
const CJK_BOLD: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Bold.otf");

/// Shared deterministic fonts and shaping for layout and both renderer hosts.
///
/// Line height, weight and family reach the shaper. Letter spacing is part of
/// `TextStyle` but cosmic-text 0.12 cannot apply it, so it does not change
/// measurement or painting.
///
/// The default font database includes a CJK Bold face. How a request reaches
/// a face follows from how cosmic-text 0.12.1 matches faces.
/// `FontSystem::get_font_matches` keeps every face with
/// the right style and stretch and orders them by weight distance. Family
/// lookup then uses only faces at distance zero: `default_font_match_key`, the
/// script fallbacks and the common fallbacks all filter on
/// `font_weight_diff == 0`. Only the last resort, which ignores the family
/// name, takes a nearer weight. So a family is honored only when its face is
/// asked for by the exact weight the face declares. This type resolves the
/// weight itself, so that choice is explicit and deterministic.
///
/// * `FontFamily::Named(name)` takes the faces that carry `name` and asks for
///   the declared weight nearest to the request, preferring the lighter one on
///   a tie. `Named("Tuffy")` therefore shapes with Tuffy at any weight. Tuffy
///   declares weight 500, so a plain request for 400 would have missed it and
///   shaped with Noto Sans CJK TC. A name that no face carries shapes like the
///   default family.
/// * `FontFamily::Default` keeps the shaping that text had before text styles
///   existed: regular text uses Noto Sans CJK TC for Latin and CJK alike. The
///   Bold requests use the same family's Bold face. Tuffy declares weight 500,
///   but it is a separate typeface from Noto. A face
///   added with `add_font` joins the default family when it carries the name
///   Tuffy, and then a request for its weight selects it. Otherwise a request
///   nearest 700 selects the bundled Noto Bold. An exact weight 500 request
///   uses bundled Noto Medium when no custom default face supplies it.
///   Other weight requests retain the previous nearest-weight behavior.
pub struct TextSystem {
    pub(crate) fonts: FontSystem,
    /// Sorted weights for the sans-serif alias, including the regular fallback.
    weights: Vec<u16>,
    bundled_bold: bool,
    bundled_medium: Option<glyphon::fontdb::ID>,
}
impl TextSystem {
    /// Build the default font database with `cjk` as the CJK face, without copying it.
    pub fn with_cjk_font(cjk: &'static [u8]) -> Self {
        let mut db = glyphon::fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/Tuffy.ttf").to_vec());
        db.load_font_source(glyphon::fontdb::Source::Binary(Arc::new(cjk)));
        db.set_sans_serif_family(DEFAULT_FAMILY);
        Self {
            fonts: FontSystem::new_with_locale_and_db("zh-TW".to_owned(), db),
            weights: vec![TextStyle::WEIGHT_REGULAR],
            bundled_bold: false,
            bundled_medium: None,
        }
    }
}
impl Default for TextSystem {
    fn default() -> Self {
        let mut system = Self::with_cjk_font(CJK_FONT);
        system
            .fonts
            .db_mut()
            .load_font_source(glyphon::fontdb::Source::Binary(Arc::new(CJK_BOLD)));
        system.bundled_bold = true;
        let db = system.fonts.db_mut();
        let ids = db.load_font_source(glyphon::fontdb::Source::Binary(Arc::new(CJK_MEDIUM)));
        let medium = ids.into_iter().find(|id| {
            db.face(*id).is_some_and(|face| {
                face.weight.0 == TextStyle::WEIGHT_MEDIUM
                    && face.families.iter().any(|(name, _)| name == CJK_FAMILY)
            })
        });
        if let Some(id) = medium {
            let mut face = db.face(id).expect("loaded Medium face").clone();
            let language = face.families[0].1;
            db.remove_face(id);
            face.families = vec![(BUNDLED_MEDIUM_FAMILY.to_owned(), language)];
            db.push_face_info(face);
            system.bundled_medium = db
                .faces()
                .find(|face| {
                    face.families
                        .iter()
                        .any(|(name, _)| name == BUNDLED_MEDIUM_FAMILY)
                })
                .map(|face| face.id);
        }
        system
    }
}
/// cosmic-text rejects a zero line height. Layout validation already refuses
/// one, but direct callers get the default instead of a panic.
fn usable_line_height(style: &TextStyle) -> f32 {
    let line_height = style.line_height_px();
    if line_height.is_finite() && line_height > 0. {
        line_height
    } else {
        style.font_size * 1.5
    }
}
/// The weight nearest to `requested`. A tie goes to the lighter weight.
fn nearest(weights: impl Iterator<Item = u16>, requested: u16) -> Option<u16> {
    weights.min_by_key(|weight| (weight.abs_diff(requested), *weight))
}
impl TextSystem {
    /// Add font bytes for scripts outside the bundled font's coverage, or a
    /// heavier face. A face reaches text by name with `FontFamily::Named`, and
    /// as glyph fallback. A face that carries the default family's name also
    /// adds the weight it declares to the weights that default text can
    /// request.
    pub fn add_font(&mut self, bytes: Vec<u8>) {
        let db = self.fonts.db_mut();
        let ids = db.load_font_source(glyphon::fontdb::Source::Binary(Arc::new(bytes)));
        let added = ids
            .iter()
            .filter_map(|id| db.face(*id))
            .filter(|face| face.families.iter().any(|(name, _)| name == DEFAULT_FAMILY))
            .map(|face| face.weight.0);
        self.weights.extend(added.collect::<Vec<_>>());
        self.weights.sort_unstable();
        self.weights.dedup();
    }
    pub fn missing_glyphs(&mut self, text: &str) -> usize {
        self.buffer(text, &TextStyle::new(16.), None)
            .layout_runs()
            .flat_map(|r| r.glyphs)
            .filter(|g| g.glyph_id == 0)
            .count()
    }
    /// The family and the exact face weight to hand to the shaper. See the
    /// type documentation for why the weight is resolved here.
    fn resolve<'a>(&self, family: &'a FontFamily, requested: u16) -> (Family<'a>, u16) {
        let default_face = || {
            if requested == TextStyle::WEIGHT_MEDIUM
                && self.bundled_medium.is_some()
                && !self.weights.contains(&requested)
            {
                return (Family::Name(BUNDLED_MEDIUM_FAMILY), requested);
            }
            let weight = nearest(
                self.weights
                    .iter()
                    .copied()
                    .chain(self.bundled_bold.then_some(TextStyle::WEIGHT_BOLD)),
                requested,
            )
            .unwrap_or(TextStyle::WEIGHT_REGULAR);
            if self.bundled_bold
                && weight == TextStyle::WEIGHT_BOLD
                && !self.weights.contains(&weight)
            {
                (Family::Name(CJK_FAMILY), weight)
            } else {
                (Family::SansSerif, weight)
            }
        };
        match family {
            FontFamily::Default => default_face(),
            FontFamily::Named(name) => {
                // cosmic-text only matches faces of normal style and stretch.
                // The bundled Medium face serves the default alias only.
                let own = self
                    .fonts
                    .db()
                    .faces()
                    .filter(|face| Some(face.id) != self.bundled_medium)
                    .filter(|face| face.style == Style::Normal && face.stretch == Stretch::Normal)
                    .filter(|face| face.families.iter().any(|(family, _)| family == name))
                    .map(|face| face.weight.0);
                nearest(own, requested)
                    .map_or_else(default_face, |weight| (Family::Name(name), weight))
            }
        }
    }
    /// Shape `text` with the size, line height, weight and family of `style`.
    pub(crate) fn buffer(&mut self, text: &str, style: &TextStyle, width: Option<f32>) -> Buffer {
        self.buffer_with_alignment(text, style, width, None)
    }

    pub(crate) fn buffer_with_alignment(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
        alignment: Option<TextAlignment>,
    ) -> Buffer {
        let (family, weight) = self.resolve(&style.family, style.weight);
        let mut buffer = Buffer::new(
            &mut self.fonts,
            Metrics::new(style.font_size, usable_line_height(style)),
        );
        buffer.set_size(&mut self.fonts, width.map(|w| w.max(0.01)), None);
        buffer.set_wrap(&mut self.fonts, Wrap::WordOrGlyph);
        let attrs = Attrs::new().family(family).weight(Weight(weight));
        buffer.set_text(&mut self.fonts, text, attrs, Shaping::Advanced);
        // cosmic-text keeps the terminator on the previous line and omits
        // the final empty row. Give measure, paint and caret geometry that row.
        if text.ends_with(['\n', '\r']) {
            buffer.lines.push(BufferLine::new(
                "",
                LineEnding::None,
                AttrsList::new(attrs),
                Shaping::Advanced,
            ));
        }
        if let Some(alignment) = alignment {
            let align = match alignment {
                TextAlignment::Left => Align::Left,
                TextAlignment::Center => Align::Center,
                TextAlignment::Right => Align::Right,
            };
            for line in &mut buffer.lines {
                line.set_align(Some(align));
            }
        }
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }
}
impl TextMeasurer for TextSystem {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        self.measure_text(text, &TextStyle::new(size), width)
    }
    fn measure_text(&mut self, text: &str, style: &TextStyle, width: Option<f32>) -> (f32, f32) {
        let buffer = self.buffer(text, style, width);
        let (width, height) = buffer.layout_runs().fold((0f32, 0f32), |(w, h), run| {
            (w.max(run.line_w), h.max(run.line_top + run.line_height))
        });
        // Reserve the last fractional pixel before Taffy rounds node bounds.
        // Rounding down here can wrap a word during painting and clip it.
        (width.ceil(), height.ceil())
    }
    fn text_layout(&mut self, text: &str, size: f32, width: Option<f32>) -> TextLayout {
        self.text_layout_styled(text, &TextStyle::new(size), width)
    }
    fn text_layout_styled(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
    ) -> TextLayout {
        self.shaped_text_layout(text, style, width, None)
    }

    fn text_layout_aligned_styled(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: f32,
        alignment: TextAlignment,
    ) -> TextLayout {
        self.shaped_text_layout(text, style, Some(width), Some(alignment))
    }
}

impl TextSystem {
    fn shaped_text_layout(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
        alignment: Option<TextAlignment>,
    ) -> TextLayout {
        let buffer = self.buffer_with_alignment(text, style, width, alignment);
        let empty_line_space = (width.unwrap_or_default() - 1.).max(0.);
        let empty_line_x = match alignment {
            Some(TextAlignment::Right) => empty_line_space,
            Some(TextAlignment::Center) => empty_line_space / 2.,
            _ => 0.,
        };
        // Glyph ranges are local to the original paragraph, even on a soft
        // wrapped row. Count each original terminator's bytes once.
        let starts: Vec<_> = buffer
            .lines
            .iter()
            .scan(0, |offset, line| {
                let start = *offset;
                *offset += line.text().len() + line.ending().as_str().len();
                Some(start)
            })
            .collect();
        let mut clusters = Vec::new();
        let line_height = usable_line_height(style);
        let mut height = line_height;
        for run in buffer.layout_runs() {
            let base = starts[run.line_i];
            height = height.max(run.line_top + run.line_height);
            if run.glyphs.is_empty() {
                clusters.push(TextCluster {
                    bytes: base..base,
                    bounds: Rect::new(empty_line_x, run.line_top, 0., run.line_height),
                    rtl: run.rtl,
                });
            }
            for glyph in run.glyphs {
                clusters.push(TextCluster {
                    bytes: base + glyph.start..base + glyph.end,
                    bounds: Rect::new(glyph.x, run.line_top, glyph.w, run.line_height),
                    rtl: glyph.level.is_rtl(),
                });
            }
        }
        TextLayout {
            clusters,
            line_height,
            text_len: text.len(),
            height,
        }
    }
}

#[cfg(test)]
mod bundled_weight_tests {
    use super::*;

    fn face_ids(
        system: &mut TextSystem,
        text: &str,
        family: FontFamily,
    ) -> Vec<glyphon::fontdb::ID> {
        let style = TextStyle {
            family,
            weight: 500,
            ..TextStyle::new(18.)
        };
        system
            .buffer(text, &style, None)
            .layout_runs()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
            .collect()
    }

    #[test]
    fn caller_same_family_medium_is_distinct_from_the_private_default_face() {
        let sample = "Surface 繁體中文";
        let mut system = TextSystem::default();
        let bundled = system.bundled_medium.expect("bundled Medium face");
        let before = face_ids(&mut system, sample, FontFamily::Default);
        assert!(!before.is_empty() && before.iter().all(|id| *id == bundled));

        // The bytes are the same, but the independently inserted database
        // face must win explicit family lookup instead of the bundled ID.
        system.add_font(CJK_MEDIUM.to_vec());
        let caller = system
            .fonts
            .db()
            .faces()
            .find(|face| {
                face.weight.0 == 500 && face.families.iter().any(|(name, _)| name == CJK_FAMILY)
            })
            .expect("caller Medium face")
            .id;
        assert_ne!(caller, bundled);
        let named = face_ids(
            &mut system,
            sample,
            FontFamily::Named(CJK_FAMILY.to_owned()),
        );
        assert!(!named.is_empty() && named.iter().all(|id| *id == caller));
        let default = face_ids(&mut system, sample, FontFamily::Default);
        assert_eq!(default, before);
    }

    fn faces(system: &mut TextSystem, text: &str, weight: u16) -> Vec<(String, u16, u16)> {
        let style = TextStyle {
            weight,
            ..TextStyle::new(18.)
        };
        let buffer = system.buffer(text, &style, None);
        buffer
            .layout_runs()
            .flat_map(|run| run.glyphs.iter())
            .map(|glyph| {
                let face = system
                    .fonts
                    .db()
                    .face(glyph.font_id)
                    .expect("resolved face");
                (face.families[0].0.clone(), face.weight.0, glyph.glyph_id)
            })
            .collect()
    }

    #[test]
    fn bundled_default_weights_select_real_faces_without_changing_legacy_weights() {
        let sample = "Surface 繁體中文";
        let mut bundled = TextSystem::default();
        let mut legacy = TextSystem::with_cjk_font(CJK_FONT);
        let regular = faces(&mut bundled, sample, 400);
        assert!(!regular.is_empty());
        assert_eq!(regular, faces(&mut legacy, sample, 400));
        let medium = faces(&mut bundled, sample, 500);
        assert!(!medium.is_empty());
        assert!(medium
            .iter()
            .all(|(family, weight, glyph)| family == BUNDLED_MEDIUM_FAMILY
                && *weight == 500
                && *glyph != 0));
        assert_ne!(regular, medium);
        assert_eq!(regular, faces(&mut legacy, sample, 500));
        assert_eq!(regular, faces(&mut bundled, sample, 550));
        assert_eq!(regular, faces(&mut bundled, sample, 499));
        assert_eq!(
            bundled.resolve(&FontFamily::Named(CJK_FAMILY.into()), 500),
            (Family::Name(CJK_FAMILY), 400)
        );
        let medium_style = TextStyle {
            weight: 500,
            ..TextStyle::new(18.)
        };
        let measured = bundled.measure_text(sample, &medium_style, Some(80.));
        let layout = bundled.text_layout_styled(sample, &medium_style, Some(80.));
        assert_eq!(measured.1, layout.height.ceil());
        assert!(!layout.clusters.is_empty());
        let bold = faces(&mut bundled, sample, 700);
        assert!(!bold.is_empty());
        assert!(
            bold.iter()
                .all(|(family, weight, glyph)| family == CJK_FAMILY
                    && *weight == 700
                    && *glyph != 0),
            "{bold:?}"
        );
        assert_eq!(bold, faces(&mut bundled, sample, 900));
        assert_eq!(bold, faces(&mut bundled, sample, 600));
        assert_eq!(
            bundled.resolve(&FontFamily::Named("Missing Family".into()), 700),
            bundled.resolve(&FontFamily::Default, 700)
        );
        let named = TextStyle {
            weight: 700,
            family: FontFamily::Named(CJK_FAMILY.to_owned()),
            ..TextStyle::new(18.)
        };
        let default_bold = TextStyle {
            weight: 700,
            ..TextStyle::new(18.)
        };
        assert_eq!(
            bundled.measure_text(sample, &named, Some(80.)),
            bundled.measure_text(sample, &default_bold, Some(80.))
        );
        assert_eq!(
            bundled.measure_text(sample, &TextStyle::new(18.), None),
            legacy.measure_text(sample, &TextStyle::new(18.), None)
        );
        let current = bundled.text_layout_styled(sample, &TextStyle::new(18.), None);
        let old = legacy.text_layout_styled(sample, &TextStyle::new(18.), None);
        assert_eq!(current.height, old.height);
        assert_eq!(current.line_height, old.line_height);
        assert_eq!(current.clusters.len(), old.clusters.len());
        for (a, b) in current.clusters.iter().zip(&old.clusters) {
            assert_eq!(a.bytes, b.bytes);
            assert_eq!(
                [a.bounds.x, a.bounds.y, a.bounds.width, a.bounds.height],
                [b.bounds.x, b.bounds.y, b.bounds.width, b.bounds.height]
            );
            assert_eq!(a.rtl, b.rtl);
        }
    }
}

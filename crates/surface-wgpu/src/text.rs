use crate::cell_grid::Strike;
use glyphon::{
    cosmic_text::{Align, AttrsList, BufferLine, CacheKeyFlags, LineEnding, LineIter},
    fontdb::{Stretch, Style},
};
use glyphon::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight, Wrap};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use surface::{
    CellMetrics, Color, FontFamily, Rect, TextAlignment, TextCluster, TextLayout, TextMeasurer,
    TextStyle,
};
use unicode_segmentation::UnicodeSegmentation;

/// The bundled default family. The sans-serif alias names the default family:
/// `FontFamily::Default` shapes with it, and `add_font` only widens its
/// weights for faces that carry its name. Without `bundled-fonts` the first
/// face a caller adds names the default family.
#[cfg(feature = "bundled-fonts")]
const DEFAULT_FAMILY: &str = "Tuffy";
const CJK_FAMILY: &str = "Noto Sans CJK TC";
// This in-memory name is not an OpenType family name. It keeps the bundled
// face distinct from a caller's subsequently added same-family face.
const BUNDLED_MEDIUM_FAMILY: &str = "\0surface-bundled-cjk-medium";
#[cfg(feature = "bundled-fonts")]
#[cfg(target_arch = "wasm32")]
const CJK_FONT: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Subset.otf");
#[cfg(feature = "bundled-fonts")]
#[cfg(not(target_arch = "wasm32"))]
const CJK_FONT: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Regular.otf");
#[cfg(feature = "bundled-fonts")]
#[cfg(target_arch = "wasm32")]
const CJK_MEDIUM: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Medium-Subset.otf");
#[cfg(feature = "bundled-fonts")]
#[cfg(not(target_arch = "wasm32"))]
const CJK_MEDIUM: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Medium.otf");
#[cfg(feature = "bundled-fonts")]
#[cfg(target_arch = "wasm32")]
const CJK_BOLD: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Bold-Subset.otf");
#[cfg(feature = "bundled-fonts")]
#[cfg(not(target_arch = "wasm32"))]
const CJK_BOLD: &[u8] = include_bytes!("../assets/NotoSansCJKtc-Bold.otf");

/// Shared deterministic fonts and shaping for layout and both renderer hosts.
///
/// System fonts are never loaded, on native or in the browser, so a frame does
/// not depend on the machine. To use an installed font, read its file and pass
/// the bytes to `add_font`.
///
/// # Without `bundled-fonts`
///
/// `TextSystem::default()` holds no font and embeds no font bytes.
///
/// * The first face added with normal style and stretch names the default
///   family, which `FontFamily::Default` and a missing `FontFamily::Named` use.
///   Add the font meant as the default first. Every later face of that family
///   adds its weight to the weights default text can request. Other faces are
///   reached by name and as glyph fallback, for example a CJK font.
/// * Until such a face is added, nothing panics and nothing is drawn. Each
///   hard line is one row of the line height and no width, without soft
///   wrapping. Each grapheme still has a caret stop, at the row's alignment
///   edge. `missing_glyphs` counts every grapheme except line breaks, and a
///   cell grid column is 0.6 of the font size.
/// * With fonts that lack a glyph, the shaper draws the fallback glyph of one
///   of them (usually an empty box) and `missing_glyphs` counts it.
///
/// The rest of this comment describes the bundled fonts.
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
const SHAPED_CACHE_CAPACITY: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ShapedStyleKey {
    font_size_bits: u32,
    line_height_bits: u32,
    weight: u16,
    letter_spacing_bits: u32,
    family: Option<String>,
    width_bits: Option<u32>,
    alignment: Option<u8>,
}

struct ShapedEntry {
    text: Arc<str>,
    style: ShapedStyleKey,
    buffer: Arc<Buffer>,
    last_used: u64,
}

fn shaped_style_key(
    style: &TextStyle,
    width: Option<f32>,
    alignment: Option<TextAlignment>,
) -> ShapedStyleKey {
    ShapedStyleKey {
        font_size_bits: style.font_size.to_bits(),
        line_height_bits: usable_line_height(style).to_bits(),
        weight: style.weight,
        letter_spacing_bits: style.letter_spacing.to_bits(),
        family: match &style.family {
            FontFamily::Default => None,
            FontFamily::Named(name) => Some(name.clone()),
        },
        width_bits: width.map(|w| w.max(0.01).to_bits()),
        alignment: alignment.map(|a| match a {
            TextAlignment::Left => 0,
            TextAlignment::Center => 1,
            TextAlignment::Right => 2,
        }),
    }
}

fn shaped_cache_hash(text: &str, style: &ShapedStyleKey) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    style.hash(&mut hasher);
    hasher.finish()
}

pub struct TextSystem {
    pub(crate) fonts: FontSystem,
    /// Sorted weights for the sans-serif alias, including the regular fallback.
    weights: Vec<u16>,
    bundled_bold: bool,
    bundled_medium: Option<glyphon::fontdb::ID>,
    /// `None` only without `bundled-fonts`, until a usable face is added.
    /// Nothing can be shaped while it is `None`.
    default_family: Option<String>,
    /// Bounded LRU cache of shaped `Buffer`s shared across layout and render.
    shaped_cache: HashMap<u64, ShapedEntry>,
    shaped_cache_tick: u64,
    #[cfg(all(test, feature = "bundled-fonts"))]
    shaped_cache_hits: u64,
    #[cfg(all(test, feature = "bundled-fonts"))]
    shaped_cache_misses: u64,
}
impl TextSystem {
    fn from_database(
        db: glyphon::fontdb::Database,
        weights: Vec<u16>,
        default_family: Option<String>,
    ) -> Self {
        Self {
            fonts: FontSystem::new_with_locale_and_db("zh-TW".to_owned(), db),
            weights,
            bundled_bold: false,
            bundled_medium: None,
            default_family,
            shaped_cache: HashMap::new(),
            shaped_cache_tick: 0,
            #[cfg(all(test, feature = "bundled-fonts"))]
            shaped_cache_hits: 0,
            #[cfg(all(test, feature = "bundled-fonts"))]
            shaped_cache_misses: 0,
        }
    }
    /// Build the default font database with `cjk` as the CJK face, without
    /// copying it. Without `bundled-fonts`, `cjk` is the only face.
    #[cfg(feature = "bundled-fonts")]
    pub fn with_cjk_font(cjk: &'static [u8]) -> Self {
        let mut db = glyphon::fontdb::Database::new();
        db.load_font_data(include_bytes!("../assets/Tuffy.ttf").to_vec());
        db.load_font_source(glyphon::fontdb::Source::Binary(Arc::new(cjk)));
        db.set_sans_serif_family(DEFAULT_FAMILY);
        Self::from_database(
            db,
            vec![TextStyle::WEIGHT_REGULAR],
            Some(DEFAULT_FAMILY.to_owned()),
        )
    }
    /// Build the default font database with `cjk` as the CJK face, without
    /// copying it. Without `bundled-fonts`, `cjk` is the only face.
    #[cfg(not(feature = "bundled-fonts"))]
    pub fn with_cjk_font(cjk: &'static [u8]) -> Self {
        let mut system = Self::default();
        system.add_shared_font(Arc::new(cjk));
        system
    }
}
#[cfg(not(feature = "bundled-fonts"))]
impl Default for TextSystem {
    fn default() -> Self {
        Self::from_database(glyphon::fontdb::Database::new(), Vec::new(), None)
    }
}
#[cfg(feature = "bundled-fonts")]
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
/// Whether cosmic-text can select `face` for text of normal style and stretch.
fn matches_normal(face: &glyphon::fontdb::FaceInfo) -> bool {
    face.post_script_name.contains("Emoji")
        || (face.style == Style::Normal && face.stretch == Stretch::Normal)
}
/// The layout of text that has no font: one row per hard line, and a
/// caret stop of no width for each grapheme.
fn blank_layout(text: &str, line_height: f32, x: f32) -> TextLayout {
    let mut rows: Vec<_> = LineIter::new(text).map(|(range, _)| range).collect();
    if text.is_empty() || text.ends_with(['\n', '\r']) {
        rows.push(text.len()..text.len());
    }
    let mut clusters = Vec::new();
    for (row, range) in rows.iter().enumerate() {
        let bounds = Rect::new(x, row as f32 * line_height, 0., line_height);
        let cluster = |bytes| TextCluster {
            bytes,
            bounds,
            rtl: false,
        };
        if range.is_empty() {
            clusters.push(cluster(range.clone()));
        }
        clusters.extend(
            text[range.clone()]
                .grapheme_indices(true)
                .map(|(at, g)| cluster(range.start + at..range.start + at + g.len())),
        );
    }
    TextLayout {
        clusters,
        line_height,
        text_len: text.len(),
        height: rows.len() as f32 * line_height,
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
    /// request. Without `bundled-fonts` the first usable face added names the
    /// default family; see the type documentation.
    pub fn add_font(&mut self, bytes: Vec<u8>) {
        self.add_shared_font(Arc::new(bytes));
    }
    /// Like `add_font`, but the font database shares `bytes` with the caller
    /// and does not copy them. A host uses this to give the same application
    /// font to every text system it builds.
    pub fn add_shared_font(&mut self, bytes: Arc<dyn AsRef<[u8]> + Send + Sync>) {
        let ids = self
            .fonts
            .db_mut()
            .load_font_source(glyphon::fontdb::Source::Binary(bytes));
        self.register_loaded_faces(&ids);
    }
    /// Load a font file or collection from disk without copying its contents
    /// into memory (using `fontdb`'s memory-mapped file loader).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn add_font_file(&mut self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        let before = self.fonts.db().len();
        self.fonts.db_mut().load_font_file(path.as_ref())?;
        let ids: Vec<_> = self
            .fonts
            .db()
            .faces()
            .skip(before)
            .map(|face| face.id)
            .collect();
        self.register_loaded_faces(&ids);
        Ok(())
    }
    fn register_loaded_faces(&mut self, ids: &[glyphon::fontdb::ID]) {
        self.shaped_cache.clear();
        if self.default_family.is_none() {
            self.default_family = ids.iter().find_map(|id| self.usable_family(*id));
            if let Some(name) = self.default_family.clone() {
                self.fonts.db_mut().set_sans_serif_family(name);
            }
        }
        let Some(default) = &self.default_family else {
            return;
        };
        let db = self.fonts.db();
        let added = ids
            .iter()
            .filter_map(|id| db.face(*id))
            .filter(|face| face.families.iter().any(|(name, _)| name == default))
            // A lean default family has no other source of weights, so a
            // weight counts only when the shaper can use its face.
            .filter(|face| cfg!(feature = "bundled-fonts") || matches_normal(face))
            .map(|face| face.weight.0);
        self.weights.extend(added.collect::<Vec<_>>());
        self.weights.sort_unstable();
        self.weights.dedup();
    }
    /// The family name of a face that plain text can be shaped with.
    fn usable_family(&mut self, id: glyphon::fontdb::ID) -> Option<String> {
        let face = self
            .fonts
            .db()
            .face(id)
            .filter(|face| matches_normal(face))?;
        let name = face.families.first()?.0.clone();
        self.fonts.get_font(id).map(|_| name)
    }
    pub fn missing_glyphs(&mut self, text: &str) -> usize {
        self.missing_glyphs_styled(text, &TextStyle::new(16.))
    }
    /// Count glyphs that shaped to `.notdef` (`glyph_id == 0`) under `style`.
    pub fn missing_glyphs_styled(&mut self, text: &str, style: &TextStyle) -> usize {
        if self.default_family.is_none() {
            return text
                .graphemes(true)
                .filter(|g| !matches!(*g, "\n" | "\r" | "\r\n"))
                .count();
        }
        self.buffer(text, style, None)
            .layout_runs()
            .flat_map(|r| r.glyphs)
            .filter(|g| g.glyph_id == 0)
            .count()
    }
    /// Count glyphs that shaped to `.notdef` (`glyph_id == 0`) across every
    /// row of a `CellGrid` using the exact same row-shaping path as the renderer.
    pub fn missing_cell_grid_glyphs(&mut self, grid: &surface::CellGrid) -> usize {
        if self.default_family.is_none() {
            return grid
                .cells()
                .iter()
                .filter(|cell| cell.has_glyph() && !cell.character.is_control())
                .count();
        }
        let (style, cell) = crate::cell_grid::metrics(self, grid);
        let mut rows = crate::cell_grid::Rows::default();
        rows.begin_frame();
        let mut missing = 0;
        for row in 0..grid.rows() {
            if let Some(key) = rows.prepare(self, &style, cell.width, grid, row) {
                for segment in rows.segments(key) {
                    missing += segment
                        .buffer
                        .layout_runs()
                        .flat_map(|r| r.glyphs)
                        .filter(|g| g.glyph_id == 0)
                        .count();
                }
            }
        }
        missing
    }
    /// Count glyphs across every row of a `CellGrid` that rasterize to a
    /// non-empty color RGBA bitmap (`SwashContent::Color`).
    pub fn color_cell_grid_glyphs(&mut self, grid: &surface::CellGrid) -> usize {
        if self.default_family.is_none() {
            return 0;
        }
        let (style, cell) = crate::cell_grid::metrics(self, grid);
        let mut rows = crate::cell_grid::Rows::default();
        rows.begin_frame();
        let mut keys = Vec::new();
        for row in 0..grid.rows() {
            if let Some(key) = rows.prepare(self, &style, cell.width, grid, row) {
                keys.push(key);
            }
        }
        let mut swash = glyphon::SwashCache::new();
        let mut color_count = 0;
        for key in keys {
            for segment in rows.segments(key) {
                for run in segment.buffer.layout_runs() {
                    for glyph in run.glyphs {
                        let physical = glyph.physical((0., 0.), 2.0);
                        if let Some(image) =
                            swash.get_image_uncached(&mut self.fonts, physical.cache_key)
                        {
                            if image.content == glyphon::SwashContent::Color
                                && image.placement.width > 0
                                && image.placement.height > 0
                                && image.data.iter().any(|&b| b != 0)
                            {
                                color_count += 1;
                            }
                        }
                    }
                }
            }
        }
        color_count
    }
    /// The family and the exact face weight to hand to the shaper. See the
    /// type documentation for why the weight is resolved here.
    pub(crate) fn resolve<'a>(&self, family: &'a FontFamily, requested: u16) -> (Family<'a>, u16) {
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
    /// Like [`Self::resolve`], also resolving italic style. When `italic` is
    /// false this matches [`Self::resolve`] identically. When `italic` is true,
    /// selects a real italic or oblique face of the target family if loaded;
    /// otherwise keeps the upright face and requests synthesized skew via
    /// `CacheKeyFlags::FAKE_ITALIC`.
    pub(crate) fn resolve_styled<'a>(
        &self,
        family: &'a FontFamily,
        requested: u16,
        italic: bool,
    ) -> (Family<'a>, u16, Style, CacheKeyFlags) {
        if !italic {
            let (family, weight) = self.resolve(family, requested);
            return (family, weight, Style::Normal, CacheKeyFlags::empty());
        }
        let find_slanted = |target_name: &str| {
            for candidate_style in [Style::Italic, Style::Oblique] {
                let weights = self
                    .fonts
                    .db()
                    .faces()
                    .filter(|face| Some(face.id) != self.bundled_medium)
                    .filter(|face| face.style == candidate_style && face.stretch == Stretch::Normal)
                    .filter(|face| face.families.iter().any(|(name, _)| name == target_name))
                    .map(|face| face.weight.0);
                if let Some(weight) = nearest(weights, requested) {
                    return Some((weight, candidate_style));
                }
            }
            None
        };
        match family {
            FontFamily::Named(name) => {
                if let Some((weight, style)) = find_slanted(name) {
                    return (Family::Name(name), weight, style, CacheKeyFlags::empty());
                }
                let has_upright = self.fonts.db().faces().any(|face| {
                    Some(face.id) != self.bundled_medium
                        && face.style == Style::Normal
                        && face.stretch == Stretch::Normal
                        && face.families.iter().any(|(f, _)| f == name)
                });
                if has_upright {
                    let (family, weight) = self.resolve(family, requested);
                    return (family, weight, Style::Normal, CacheKeyFlags::FAKE_ITALIC);
                }
            }
            FontFamily::Default => {}
        }
        if let Some(default) = self.default_family.as_deref() {
            if let Some((weight, style)) = find_slanted(default) {
                return (Family::SansSerif, weight, style, CacheKeyFlags::empty());
            }
        }
        let (family, weight) = self.resolve(family, requested);
        (family, weight, Style::Normal, CacheKeyFlags::FAKE_ITALIC)
    }

    /// Shape `text` with the size, line height, weight and family of `style`.
    pub(crate) fn buffer(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
    ) -> Arc<Buffer> {
        self.buffer_with_alignment(text, style, width, None)
    }

    pub(crate) fn buffer_with_alignment(
        &mut self,
        text: &str,
        style: &TextStyle,
        width: Option<f32>,
        alignment: Option<TextAlignment>,
    ) -> Arc<Buffer> {
        if self.default_family.is_none() {
            return Arc::new(self.shape_buffer(text, style, width, alignment));
        }
        let style_key = shaped_style_key(style, width, alignment);
        let hash = shaped_cache_hash(text, &style_key);
        self.shaped_cache_tick = self.shaped_cache_tick.wrapping_add(1);
        let tick = self.shaped_cache_tick;
        if let Some(entry) = self.shaped_cache.get_mut(&hash) {
            if entry.text.as_ref() == text && entry.style == style_key {
                entry.last_used = tick;
                #[cfg(all(test, feature = "bundled-fonts"))]
                {
                    self.shaped_cache_hits += 1;
                }
                return entry.buffer.clone();
            }
        }
        #[cfg(all(test, feature = "bundled-fonts"))]
        {
            self.shaped_cache_misses += 1;
        }
        let buffer = Arc::new(self.shape_buffer(text, style, width, alignment));
        if self.shaped_cache.len() >= SHAPED_CACHE_CAPACITY {
            if let Some(evict_key) = self
                .shaped_cache
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| *k)
            {
                self.shaped_cache.remove(&evict_key);
            }
        }
        self.shaped_cache.insert(
            hash,
            ShapedEntry {
                text: Arc::from(text),
                style: style_key,
                buffer: buffer.clone(),
                last_used: tick,
            },
        );
        buffer
    }

    #[cfg(all(test, feature = "bundled-fonts"))]
    fn shaped_cache_hits(&self) -> u64 {
        self.shaped_cache_hits
    }

    #[cfg(all(test, feature = "bundled-fonts"))]
    fn shaped_cache_misses(&self) -> u64 {
        self.shaped_cache_misses
    }

    #[cfg(all(test, feature = "bundled-fonts"))]
    fn shaped_cache_len(&self) -> usize {
        self.shaped_cache.len()
    }

    fn shape_buffer(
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
        // cosmic-text panics when it shapes without a font.
        if self.default_family.is_none() {
            return buffer;
        }
        buffer.set_size(&mut self.fonts, width.map(|w| w.max(0.01)), None);
        buffer.set_wrap(&mut self.fonts, Wrap::WordOrGlyph);
        let attrs = Attrs::new()
            .family(family)
            .weight(Weight(weight))
            .with_letter_spacing(style.letter_spacing);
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
    /// Shape inline styled text spans with per-span weight, italic, monospace,
    /// and color attributes (#106).
    pub(crate) fn rich_buffer(
        &mut self,
        spans: &[surface::TextSpan],
        style: &TextStyle,
        default_color: Color,
        width: Option<f32>,
    ) -> Buffer {
        let (base_family, base_weight) = self.resolve(&style.family, style.weight);
        let mut buffer = Buffer::new(
            &mut self.fonts,
            Metrics::new(style.font_size, usable_line_height(style)),
        );
        if self.default_family.is_none() {
            return buffer;
        }
        buffer.set_size(&mut self.fonts, width.map(|w| w.max(0.01)), None);
        buffer.set_wrap(&mut self.fonts, Wrap::WordOrGlyph);
        let default_ink = glyphon::Color::rgba(
            default_color.0,
            default_color.1,
            default_color.2,
            default_color.3,
        );
        let default_attrs = Attrs::new()
            .family(base_family)
            .weight(Weight(base_weight))
            .color(default_ink)
            .with_letter_spacing(style.letter_spacing);
        let has_italic = self
            .fonts
            .db()
            .faces()
            .any(|face| face.style == Style::Italic);
        let mono_family = FontFamily::Named("monospace".to_owned());
        let resolved: Vec<(&str, Attrs<'_>)> = spans
            .iter()
            .map(|span| {
                let req_weight = span.weight.unwrap_or(style.weight);
                let (family, weight) = if span.monospace {
                    self.resolve(&mono_family, req_weight)
                } else {
                    self.resolve(&style.family, req_weight)
                };
                let ink = span.color.unwrap_or(default_color);
                let mut attrs = Attrs::new()
                    .family(family)
                    .weight(Weight(weight))
                    .color(glyphon::Color::rgba(ink.0, ink.1, ink.2, ink.3))
                    .with_letter_spacing(style.letter_spacing);
                if span.italic && has_italic {
                    attrs = attrs.style(Style::Italic);
                }
                (span.text.as_str(), attrs)
            })
            .collect();
        buffer.set_rich_text(&mut self.fonts, resolved, default_attrs, Shaping::Advanced);
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }
}
impl TextSystem {
    /// Shape one unwrapped run of grid cells. Each span has its own ink and
    /// may use bold and/or italic variants of the style's family.
    pub(crate) fn cell_run(
        &mut self,
        style: &TextStyle,
        ligatures: bool,
        spans: &[(&str, Color, bool, bool)],
    ) -> Buffer {
        let regular = self.resolve_styled(&style.family, style.weight, false);
        let bold = self.resolve_styled(&style.family, TextStyle::WEIGHT_BOLD, false);
        let italic = self.resolve_styled(&style.family, style.weight, true);
        let bold_italic = self.resolve_styled(&style.family, TextStyle::WEIGHT_BOLD, true);
        fn make_attrs<'a>(
            (family, weight, font_style, flags): (Family<'a>, u16, Style, CacheKeyFlags),
            ligatures: bool,
        ) -> Attrs<'a> {
            Attrs::new()
                .family(family)
                .weight(Weight(weight))
                .style(font_style)
                .cache_key_flags(flags)
                .with_ligatures(ligatures)
        }
        let attrs = |is_bold: bool, is_italic: bool, synthesize_italic: bool| match (
            is_bold,
            is_italic,
            synthesize_italic,
        ) {
            (false, false, _) => make_attrs(regular, ligatures),
            (true, false, _) => make_attrs(bold, ligatures),
            (false, true, false) => make_attrs(italic, ligatures),
            (true, true, false) => make_attrs(bold_italic, ligatures),
            (false, true, true) => make_attrs(
                (
                    regular.0,
                    regular.1,
                    Style::Normal,
                    CacheKeyFlags::FAKE_ITALIC,
                ),
                ligatures,
            ),
            (true, true, true) => make_attrs(
                (bold.0, bold.1, Style::Normal, CacheKeyFlags::FAKE_ITALIC),
                ligatures,
            ),
        };
        let mut buffer = Buffer::new(
            &mut self.fonts,
            Metrics::new(style.font_size, usable_line_height(style)),
        );
        if self.default_family.is_none() {
            return buffer;
        }
        buffer.set_size(&mut self.fonts, None, None);
        buffer.set_wrap(&mut self.fonts, Wrap::None);
        buffer.set_rich_text(
            &mut self.fonts,
            spans.iter().map(|(text, color, is_bold, is_italic)| {
                let ink = glyphon::Color::rgba(color.0, color.1, color.2, color.3);
                (*text, attrs(*is_bold, *is_italic, false).color(ink))
            }),
            attrs(false, false, false),
            Shaping::Advanced,
        );
        buffer.shape_until_scroll(&mut self.fonts, false);
        let used_real_italic = spans.iter().any(|(_, _, is_bold, is_italic)| {
            *is_italic && if *is_bold { bold_italic.2 } else { italic.2 } != Style::Normal
        });
        if used_real_italic
            && buffer
                .layout_runs()
                .any(|run| run.glyphs.iter().any(|glyph| glyph.glyph_id == 0))
        {
            // A real italic face lacked a glyph (e.g. CJK where only an upright
            // fallback face exists); re-shape italic spans with upright fallback +
            // synthesized slant so fallback glyphs remain visible and slanted.
            buffer.set_rich_text(
                &mut self.fonts,
                spans.iter().map(|(text, color, is_bold, is_italic)| {
                    let ink = glyphon::Color::rgba(color.0, color.1, color.2, color.3);
                    (*text, attrs(*is_bold, *is_italic, true).color(ink))
                }),
                attrs(false, false, false),
                Shaping::Advanced,
            );
            buffer.shape_until_scroll(&mut self.fonts, false);
        }
        buffer
    }
}
impl TextSystem {
    /// Where to strike through a row of a character grid: the baseline of
    /// its face and half the x-height above it.
    pub(crate) fn strike(&mut self, style: &TextStyle) -> Strike {
        let line = usable_line_height(style);
        let buffer = self.buffer("x", style, None);
        let shaped = buffer
            .layout_runs()
            .next()
            .and_then(|run| run.glyphs.first().map(|glyph| (run.line_y, glyph.font_id)));
        let (baseline, x_height) = match shaped {
            Some((baseline, id)) => {
                let x_height = self.fonts.get_font(id).and_then(|font| {
                    let metrics = font.as_swash().metrics(&[]);
                    let units = f32::from(metrics.units_per_em);
                    (units > 0. && metrics.x_height > 0.).then(|| metrics.x_height / units)
                });
                (baseline, x_height.unwrap_or(0.5))
            }
            // No font: the middle of the row.
            None => (line / 2. + style.font_size / 4., 0.5),
        };
        Strike {
            baseline,
            rise: x_height * style.font_size / 2.,
        }
    }
}

impl TextMeasurer for TextSystem {
    fn measure(&mut self, text: &str, size: f32, width: Option<f32>) -> (f32, f32) {
        self.measure_text(text, &TextStyle::new(size), width)
    }
    /// The exact advance of "0". `measure_text` rounds a width up, which
    /// would drift over the columns of a grid.
    fn cell_metrics(&mut self, style: &TextStyle) -> CellMetrics {
        let buffer = self.buffer("0", style, None);
        let width = buffer.layout_runs().fold(0f32, |w, run| w.max(run.line_w));
        CellMetrics {
            width: if width > 0. {
                width
            } else {
                style.font_size * 0.6
            },
            height: usable_line_height(style),
        }
    }
    fn measure_text(&mut self, text: &str, style: &TextStyle, width: Option<f32>) -> (f32, f32) {
        if self.default_family.is_none() {
            return (
                0.,
                blank_layout(text, usable_line_height(style), 0.)
                    .height
                    .ceil(),
            );
        }
        let buffer = self.buffer(text, style, width);
        let (width, height) = buffer.layout_runs().fold((0f32, 0f32), |(w, h), run| {
            (w.max(run.line_w), h.max(run.line_top + run.line_height))
        });
        // Reserve the last fractional pixel before Taffy rounds node bounds.
        // Rounding down here can wrap a word during painting and clip it.
        (width.ceil(), height.ceil())
    }
    fn measure_spans(
        &mut self,
        spans: &[surface::TextSpan],
        style: &TextStyle,
        width: Option<f32>,
    ) -> (f32, f32) {
        if self.default_family.is_none() {
            let joined: String = spans.iter().map(|s| s.text.as_str()).collect();
            return (
                0.,
                blank_layout(&joined, usable_line_height(style), 0.)
                    .height
                    .ceil(),
            );
        }
        let buffer = self.rich_buffer(spans, style, Color::rgb(0, 0, 0), width);
        let (w, h) = buffer.layout_runs().fold((0f32, 0f32), |(w, h), run| {
            (w.max(run.line_w), h.max(run.line_top + run.line_height))
        });
        (w.ceil(), h.ceil())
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
        let empty_line_space = (width.unwrap_or_default() - 1.).max(0.);
        let empty_line_x = match alignment {
            Some(TextAlignment::Right) => empty_line_space,
            Some(TextAlignment::Center) => empty_line_space / 2.,
            _ => 0.,
        };
        if self.default_family.is_none() {
            return blank_layout(text, usable_line_height(style), empty_line_x);
        }
        let buffer = self.buffer_with_alignment(text, style, width, alignment);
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

#[cfg(all(test, feature = "bundled-fonts"))]
mod bundled_weight_tests {
    use super::*;

    fn tracking_style(spacing: f32) -> TextStyle {
        TextStyle {
            letter_spacing: spacing,
            ..TextStyle::new(20.)
        }
    }

    #[test]
    fn tracked_width_has_no_trailing_gap_and_matches_caret_and_selection() {
        let mut system = TextSystem::default();
        let ordinary = tracking_style(0.);
        let original = system.buffer("ABC", &ordinary, None);
        let run = original.layout_runs().next().unwrap();
        let base_width = run.line_w;
        let base_a = run.glyphs[0].w;
        for spacing in [1., -0.2] {
            let tracked = tracking_style(spacing);
            let buffer = system.buffer("ABC", &tracked, None);
            let run = buffer.layout_runs().next().unwrap();
            assert!((run.line_w - (base_width + spacing * 2.)).abs() < 0.001);
            let final_glyph = run.glyphs.last().unwrap();
            assert!((final_glyph.x + final_glyph.w - run.line_w).abs() < 0.001);
            let layout = system.text_layout_styled("ABC", &tracked, None);
            assert!((layout.caret(3).x - run.line_w).abs() < 0.001);
            let boundary = layout.caret(1).x;
            assert!((boundary - (base_a + spacing)).abs() < 0.001);
            assert!((layout.selection(0..1)[0].width - boundary).abs() < 0.001);
            assert_eq!(layout.hit(boundary - 0.1, 8.), 1);

            let width = (base_width + spacing * 2.) + 0.05;
            let wrapped = system.buffer("ABC ABC", &tracked, Some(width));
            let runs: Vec<_> = wrapped.layout_runs().collect();
            assert_eq!(runs.len(), 2, "{spacing} px: {runs:#?}");
            assert!(runs
                .iter()
                .all(|run| run.glyphs.len() == 3 && run.line_w <= width));
        }
    }

    #[test]
    fn tracked_fallback_keeps_an_overwide_grapheme_on_one_line() {
        let mut system = TextSystem::default();
        let text = "a\u{20dd}B";
        let tracked = tracking_style(1.);
        let buffer = system.buffer(text, &tracked, Some(5.));
        let runs: Vec<_> = buffer.layout_runs().collect();
        assert_eq!(runs.len(), 2);
        assert!(runs[0].glyphs.len() > 1);
        assert!(runs[0]
            .glyphs
            .iter()
            .all(|glyph| glyph.start == 0 && glyph.end == 4));
        assert!(runs[1]
            .glyphs
            .iter()
            .all(|glyph| glyph.start == 4 && glyph.end == 5));
        let layout = system.text_layout_styled(text, &tracked, Some(5.));
        assert_eq!(layout.selection(0..4).len(), 1);
        assert!(matches!(layout.hit(4., 8.), 0 | 4));
    }

    #[test]
    fn invisible_formatting_does_not_add_a_spacing_gap() {
        let mut system = TextSystem::default();
        for sample in ["AB", "A\u{200b}B"] {
            let plain = system.buffer(sample, &tracking_style(0.), None);
            let tracked = system.buffer(sample, &tracking_style(1.), None);
            let base = plain.layout_runs().next().unwrap().line_w;
            let width = tracked.layout_runs().next().unwrap().line_w;
            assert!(
                (width - base - 1.).abs() < 0.001,
                "{sample:?}: {base} → {width}"
            );
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn tracked_mixed_rtl_preserves_cursive_and_matches_row_advance() {
        let mut fonts = FontSystem::new();
        let track = |fonts: &mut FontSystem, text: &str, px| {
            let mut buffer = Buffer::new(fonts, Metrics::new(20., 24.));
            let attrs = Attrs::new().with_letter_spacing(px);
            buffer.set_size(fonts, Some(300.), None);
            buffer.set_text(fonts, text, attrs, Shaping::Advanced);
            buffer
        };
        let plain = track(&mut fonts, "سلام", 0.);
        let spaced = track(&mut fonts, "سلام", 1.);
        let base = plain.layout_runs().next().unwrap();
        let run = spaced.layout_runs().next().unwrap();
        assert!(run.rtl && run.glyphs.iter().all(|glyph| glyph.glyph_id != 0));
        assert_eq!(base.line_w, run.line_w);
        assert_eq!(
            base.glyphs
                .iter()
                .map(|glyph| glyph.glyph_id)
                .collect::<Vec<_>>(),
            run.glyphs
                .iter()
                .map(|glyph| glyph.glyph_id)
                .collect::<Vec<_>>(),
        );
        let plain = track(&mut fonts, "سلام ABC", 0.);
        let spaced = track(&mut fonts, "سلام ABC", 1.);
        let base = plain.layout_runs().next().unwrap();
        let run = spaced.layout_runs().next().unwrap();
        // An Arabic word, a space and three Latin glyphs make four gaps.
        assert!((run.line_w - base.line_w - 4.).abs() < 0.001);
        let left = run.glyphs.iter().map(|g| g.x).fold(f32::INFINITY, f32::min);
        assert!((left - (300. - run.line_w)).abs() < 0.001);
    }

    #[test]
    fn tracking_groups_keep_shaped_graphemes_and_count_only_internal_row_gaps() {
        use glyphon::cosmic_text::{tracking_glyph_groups, ShapeGlyph};
        fn shaped(system: &mut TextSystem, text: &str) -> Vec<ShapeGlyph> {
            let mut buffer = system.shape_buffer(text, &TextStyle::new(20.), None, None);
            buffer
                .line_shape(&mut system.fonts, 0)
                .unwrap()
                .spans
                .iter()
                .flat_map(|span| span.words.iter())
                .flat_map(|word| word.glyphs.iter().cloned())
                .collect()
        }
        fn row_width(
            glyphs: &[ShapeGlyph],
            groups: &[glyphon::cosmic_text::TrackingGlyphGroup],
            spacing: f32,
            reverse: bool,
            count: usize,
        ) -> f32 {
            let iter: Box<dyn Iterator<Item = _>> = if reverse {
                Box::new(groups.iter().rev())
            } else {
                Box::new(groups.iter())
            };
            let chosen: Vec<_> = iter.take(count).collect();
            let widths: f32 = chosen
                .iter()
                .flat_map(|group| glyphs[group.glyphs.clone()].iter())
                .map(|glyph| glyph.width(20.))
                .sum();
            let gaps = chosen
                .windows(2)
                .filter(|pair| !pair[0].cursive && !pair[1].cursive)
                .count();
            widths + gaps as f32 * spacing
        }
        let mut system = TextSystem::default();
        let letters = shaped(&mut system, "ABC");
        let groups = tracking_glyph_groups("ABC", &letters);
        assert_eq!(
            groups.iter().map(|g| g.glyphs.clone()).collect::<Vec<_>>(),
            [0..1, 1..2, 2..3]
        );
        for reverse in [false, true] {
            for spacing in [-1., 1.] {
                let base = row_width(&letters, &groups, 0., reverse, 3);
                assert!(
                    (row_width(&letters, &groups, spacing, reverse, 3) - (base + 2. * spacing))
                        .abs()
                        < 0.001
                );
                let limit = base + 1.5 * spacing;
                let fits = row_width(&letters, &groups, spacing, reverse, 3) <= limit;
                assert_eq!(
                    fits,
                    spacing < 0.,
                    "candidate fitting counts exactly two internal gaps"
                );
                let one = row_width(&letters, &groups, 0., reverse, 1);
                assert_eq!(row_width(&letters, &groups, spacing, reverse, 1), one);
                let two = row_width(&letters, &groups, 0., reverse, 2);
                assert!(
                    (row_width(&letters, &groups, spacing, reverse, 2) - (two + spacing)).abs()
                        < 0.001
                );
            }
        }
        let text = "a\u{20dd}";
        let mut combining = shaped(&mut system, text);
        assert!(
            combining.len() >= 2,
            "fixture must shape to multiple glyphs"
        );
        for _ in 0..2 {
            let grouped = tracking_glyph_groups(text, &combining);
            assert_eq!(grouped.len(), 1, "all glyphs of one grapheme stay together");
            assert_eq!(grouped[0].glyphs, 0..combining.len());
            for spacing in [-1., 1.] {
                assert_eq!(
                    row_width(&combining, &grouped, spacing, false, 1),
                    row_width(&combining, &grouped, 0., false, 1)
                );
            }
            combining.reverse();
        }
        let arabic = "سلام";
        let glyphs = shaped(&mut system, arabic);
        let grouped = tracking_glyph_groups(arabic, &glyphs);
        assert!(!grouped.is_empty() && grouped.iter().all(|g| g.cursive));
        for reverse in [false, true] {
            for spacing in [-1., 1.] {
                assert_eq!(
                    row_width(&glyphs, &grouped, spacing, reverse, grouped.len()),
                    row_width(&glyphs, &grouped, 0., reverse, grouped.len())
                );
            }
        }
    }

    #[test]
    fn tracking_groups_cover_positional_joining_scripts_without_font_fixtures() {
        use glyphon::cosmic_text::tracking_glyph_groups;
        let mut system = TextSystem::default();
        let mut buffer = system.shape_buffer("AB", &TextStyle::new(20.), None, None);
        let source: Vec<_> = buffer
            .line_shape(&mut system.fonts, 0)
            .unwrap()
            .spans
            .iter()
            .flat_map(|span| span.words.iter())
            .flat_map(|word| word.glyphs.iter().cloned())
            .collect();
        assert_eq!(source.len(), 2, "bundled font must shape two glyphs");
        // Both pairs are dual-joining in Unicode ArabicShaping.txt. Use the
        // real glyph records with stable substituted byte ranges; no platform
        // font is needed to test script detection and grouping.
        for text in ["\u{a840}\u{a841}", "\u{10fb0}\u{10fb2}", "A\u{a840}B"] {
            let mut glyphs: Vec<_> = text
                .char_indices()
                .enumerate()
                .map(|(i, (start, c))| {
                    let mut glyph = source[i % source.len()].clone();
                    glyph.start = start;
                    glyph.end = start + c.len_utf8();
                    glyph
                })
                .collect();
            for _ in 0..2 {
                let groups = tracking_glyph_groups(text, &glyphs);
                assert_eq!(groups.len(), text.chars().count());
                assert!(
                    groups.iter().all(|group| group.cursive),
                    "whole word: {text:?}"
                );
                glyphs.reverse();
            }
        }
        let plain = tracking_glyph_groups("AB", &source);
        assert!(plain.iter().all(|group| !group.cursive));
    }

    #[test]
    fn tracking_groups_keep_a_long_shared_cluster_together() {
        use glyphon::cosmic_text::tracking_glyph_groups;
        let mut system = TextSystem::default();
        let mut buffer = system.shape_buffer("a\u{20dd}", &TextStyle::new(20.), None, None);
        let shaped: Vec<_> = buffer
            .line_shape(&mut system.fonts, 0)
            .unwrap()
            .spans
            .iter()
            .flat_map(|span| span.words.iter())
            .flat_map(|word| word.glyphs.iter().cloned())
            .collect();
        assert!(shaped.len() >= 2);
        let text = format!("a{}", "\u{20dd}".repeat(1024));
        let glyphs: Vec<_> = (0..1025)
            .map(|index| {
                let mut glyph = shaped[index % shaped.len()].clone();
                glyph.start = 0;
                glyph.end = text.len();
                glyph
            })
            .collect();
        let grouped = tracking_glyph_groups(&text, &glyphs);
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].glyphs, 0..glyphs.len());
        assert!(!grouped[0].cursive);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn tracking_groups_suppress_gaps_in_real_joined_arabic() {
        use glyphon::cosmic_text::tracking_glyph_groups;
        let mut fonts = FontSystem::new();
        let mut buffer = Buffer::new(&mut fonts, Metrics::new(20., 24.));
        let text = "سلام";
        buffer.set_text(&mut fonts, text, Attrs::new(), Shaping::Advanced);
        let line = buffer.line_shape(&mut fonts, 0).unwrap();
        let glyphs: Vec<_> = line
            .spans
            .iter()
            .flat_map(|span| span.words.iter())
            .flat_map(|word| word.glyphs.iter().cloned())
            .collect();
        assert!(!glyphs.is_empty() && glyphs.iter().all(|glyph| glyph.glyph_id != 0));
        let groups = tracking_glyph_groups(text, &glyphs);
        assert!(groups.iter().all(|group| group.cursive));
        for reverse in [false, true] {
            let mut ordered = groups.clone();
            if reverse {
                ordered.reverse();
            }
            let width: f32 = ordered
                .iter()
                .flat_map(|g| glyphs[g.glyphs.clone()].iter())
                .map(|glyph| glyph.width(20.))
                .sum();
            for spacing in [-1., 1.] {
                let gap_count = ordered
                    .windows(2)
                    .filter(|pair| !pair[0].cursive && !pair[1].cursive)
                    .count();
                assert_eq!(width + gap_count as f32 * spacing, width);
            }
        }
        assert!(
            glyphs.len() < text.chars().count(),
            "the system font shapes a joined ligature"
        );
    }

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

    #[cfg(target_os = "macos")]
    #[test]
    fn apple_color_emoji_mmap_rasterizes_color_bitmaps_for_single_vs16_and_zwj() {
        use glyphon::{SwashCache, SwashContent};
        use std::path::Path;
        use std::time::Instant;

        let system_fonts = [
            "/System/Library/Fonts/Apple Color Emoji.ttc",
            "/System/Library/Fonts/Menlo.ttc",
            "/System/Library/Fonts/Apple Symbols.ttf",
            "/System/Library/Fonts/Supplemental/STIXTwoMath.otf",
            "/System/Library/Fonts/ZapfDingbats.ttf",
            "/System/Library/Fonts/Apple Braille.ttf",
        ];

        let mut system = TextSystem::default();
        let start = Instant::now();
        for path in system_fonts {
            let p = Path::new(path);
            assert!(p.is_file(), "{path} expected on macOS");
            system
                .add_font_file(p)
                .unwrap_or_else(|e| panic!("mmap load {path}: {e}"));
        }
        let load_ms = start.elapsed().as_millis();
        assert!(
            load_ms < 250,
            "mmap load of macOS system fonts took {load_ms}ms (expected < 250ms)"
        );

        let mut swash = SwashCache::new();
        for (weight_name, weight) in [
            ("regular", TextStyle::WEIGHT_REGULAR),
            ("bold", TextStyle::WEIGHT_BOLD),
        ] {
            let style = TextStyle {
                family: FontFamily::Named("Menlo".to_owned()),
                weight,
                line_height: Some(17.),
                ..TextStyle::new(13.)
            };
            for sample in [
                "🚀",
                "🔥",
                "✅",
                "🤖",
                "⚠️",
                "⏸️",
                "⏺️",
                "▶️",
                "❤️",
                "👨‍💻",
                "🇹🇼",
            ] {
                let buffer = system.buffer(sample, &style, None);
                let glyphs: Vec<_> = buffer
                    .layout_runs()
                    .flat_map(|run| run.glyphs.iter().cloned())
                    .collect();
                assert!(
                    !glyphs.is_empty(),
                    "{weight_name} {sample:?}: expected shaped glyphs"
                );
                let mut saw_color = false;
                for glyph in &glyphs {
                    let phys = glyph.physical((0., 0.), 2.0);
                    let img = swash.get_image_uncached(&mut system.fonts, phys.cache_key);
                    assert_ne!(
                        glyph.glyph_id, 0,
                        "{weight_name} {sample:?}: shaped to .notdef"
                    );
                    if let Some(image) = img {
                        if image.content == SwashContent::Color
                            && image.placement.width > 0
                            && image.placement.height > 0
                            && image.data.iter().any(|&b| b != 0)
                        {
                            // At 13px / 2x scale, emoji bitmap must fit inside a 2-column cell (~31px x 34px).
                            assert!(
                                image.placement.width <= 32 && image.placement.height <= 34,
                                "{weight_name} {sample:?}: unexpected emoji bitmap size {:?}",
                                image.placement
                            );
                            saw_color = true;
                        }
                    }
                }
                assert!(
                    saw_color,
                    "{weight_name} {sample:?}: expected non-empty SwashContent::Color RGBA image"
                );
            }
        }
    }

    #[cfg(feature = "bundled-fonts")]
    #[test]
    fn shaped_buffer_cache_reuses_identical_runs_and_invalidates_on_add_font() {
        let mut system = TextSystem::default();
        let style = TextStyle {
            line_height: Some(24.),
            ..TextStyle::new(16.)
        };
        let sample = "的一是不了人我在有他這中大來上國個到說們，為子和你地出道也時年。";

        let first = system.measure_text(sample, &style, Some(160.));
        assert_eq!(system.shaped_cache_misses(), 1);
        assert_eq!(system.shaped_cache_hits(), 0);

        // Identical measure + layout + buffer_with_alignment(None) all hit the cache.
        let second = system.measure_text(sample, &style, Some(160.));
        assert_eq!(first, second);
        let layout = system.text_layout_styled(sample, &style, Some(160.));
        assert_eq!(first.1, layout.height.ceil());
        let _buf = system.buffer_with_alignment(sample, &style, Some(160.), None);
        assert_eq!(system.shaped_cache_misses(), 1);
        assert_eq!(system.shaped_cache_hits(), 3);

        // Different width or alignment misses and shapes fresh.
        let _narrow = system.measure_text(sample, &style, Some(80.));
        let _centered =
            system.buffer_with_alignment(sample, &style, Some(160.), Some(TextAlignment::Center));
        assert_eq!(system.shaped_cache_misses(), 3);

        // Adding a font invalidates the cache.
        system.add_font(include_bytes!("../assets/Tuffy.ttf").to_vec());
        assert_eq!(system.shaped_cache_len(), 0);
        let after_font = system.measure_text(sample, &style, Some(160.));
        assert_eq!(first, after_font);
        assert_eq!(system.shaped_cache_misses(), 4);
    }

    #[cfg(feature = "bundled-fonts")]
    #[test]
    fn shaped_buffer_cache_is_bounded() {
        let mut system = TextSystem::default();
        let style = TextStyle::new(16.);
        for i in 0..(SHAPED_CACHE_CAPACITY + 32) {
            let text = format!("line {i} 測試文字");
            let _ = system.measure_text(&text, &style, Some(200.));
        }
        assert!(system.shaped_cache_len() <= SHAPED_CACHE_CAPACITY);
    }

    #[cfg(feature = "bundled-fonts")]
    #[test]
    fn rich_spans_cell_run_strike_metrics_and_alignment_cover_cpu_shaping() {
        let mut system = TextSystem::default();
        let style = TextStyle::new(14.);

        // measure, cell_metrics, strike, missing_glyphs, add_shared_font.
        let (w, h) = system.measure("Hello", 14., None);
        assert!(w > 0. && h > 0.);
        let metrics = system.cell_metrics(&style);
        assert!(metrics.width > 0. && metrics.height > 0.);
        let strike = system.strike(&style);
        assert!(strike.baseline > 0. && strike.rise > 0.);
        assert_eq!(system.missing_glyphs("Hello"), 0);
        system.add_shared_font(std::sync::Arc::new(
            include_bytes!("../assets/Tuffy.ttf").to_vec(),
        ));

        // rich_buffer & measure_spans with weight/color/family overrides.
        let spans = vec![
            surface::TextSpan::new("plain "),
            surface::TextSpan::new("bold").weight(TextStyle::WEIGHT_BOLD),
            surface::TextSpan::new(" red").color(Color::rgb(200, 10, 10)),
        ];
        let (sw, sh) = system.measure_spans(&spans, &style, Some(200.));
        assert!(sw > 0. && sh > 0.);

        // cell_run with normal and bold spans.
        let run = system.cell_run(
            &style,
            false,
            &[
                ("ab", Color::rgb(255, 255, 255), false, false),
                ("cd", Color::rgb(100, 200, 50), true, false),
            ],
        );
        assert!(run.layout_runs().count() >= 1);

        // text_layout and text_layout_aligned_styled (Left, Center, Right, empty).
        let l0 = system.text_layout("abc", 14., Some(120.));
        assert!(l0.height > 0.);
        for align in [
            TextAlignment::Left,
            TextAlignment::Center,
            TextAlignment::Right,
        ] {
            let l_nonempty = system.text_layout_aligned_styled("hi", &style, 120., align);
            assert!(l_nonempty.height > 0.);
            let l_empty = system.text_layout_aligned_styled("", &style, 120., align);
            assert!(l_empty.height > 0.);
        }

        // Empty font database fallback paths (blank_layout, strike, cell_metrics, measure_spans).
        let mut empty =
            TextSystem::from_database(glyphon::fontdb::Database::new(), Vec::new(), None);
        let (ew, eh) = empty.measure_text("a\nb", &style, None);
        assert_eq!(ew, 0.);
        assert!(eh > 0.);
        let (esw, esh) = empty.measure_spans(&spans, &style, None);
        assert_eq!(esw, 0.);
        assert!(esh > 0.);
        let em = empty.cell_metrics(&style);
        assert!((em.width - style.font_size * 0.6).abs() < 1e-3);
        let es = empty.strike(&style);
        assert!(es.baseline > 0. && es.rise > 0.);
        let _ = empty.cell_run(&style, false, &[("x", Color::rgb(0, 0, 0), false, false)]);
    }
}

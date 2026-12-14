//! A fixed-width character grid, such as a terminal screen, and its
//! renderer-neutral paint geometry.

use std::{fmt, sync::Arc};

use crate::{Color, FontFamily, Rect, TextStyle};

/// Per-cell attributes. Combine them with `|`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CellFlags(u8);

impl CellFlags {
    pub const NONE: Self = Self(0);
    /// Shape the character with the bold weight of the grid's family.
    pub const BOLD: Self = Self(1);
    /// Draw a line under the cell in its foreground color.
    pub const UNDERLINE: Self = Self(1 << 1);
    /// Swap the foreground and background of the cell. The two colors swap
    /// as given: a transparent background then gives an invisible glyph, so
    /// the application must pass an opaque background with this flag.
    pub const INVERSE: Self = Self(1 << 2);
    /// The character covers this column and the next one. The renderer does
    /// not draw the character of the next cell. It still draws that cell's
    /// own background.
    pub const WIDE: Self = Self(1 << 3);
    /// Draw a line through the cell in its foreground color, at the middle
    /// of the lowercase letters. On a `WIDE` cell it covers both columns.
    pub const STRIKETHROUGH: Self = Self(1 << 4);
    /// Shape the character with the italic style of the grid's family.
    pub const ITALIC: Self = Self(1 << 5);

    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// The raw bits, for hashing and storage.
    pub const fn bits(self) -> u8 {
        self.0
    }
}

impl std::ops::BitOr for CellFlags {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for CellFlags {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// One character cell. A space or `'\0'` draws no glyph. A background with
/// zero alpha draws no fill, so the node's own background shows.
///
/// The renderer draws the box-drawing and block characters, U+2500 to
/// U+259F, as shapes that fill the cell. They need no font, neighbors join at
/// every row height and scale, and `BOLD` does not change them. With `WIDE`,
/// the shape fills both columns. [`CellGrid::text`] still reports the
/// character.
#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub character: char,
    pub foreground: Color,
    pub background: Color,
    pub flags: CellFlags,
    extra: Option<Arc<str>>,
}

impl Cell {
    /// A blank cell with a transparent background.
    pub const EMPTY: Self = Self {
        character: ' ',
        foreground: Color(0, 0, 0, 255),
        background: Color::TRANSPARENT,
        flags: CellFlags::NONE,
        extra: None,
    };

    pub const fn new(character: char, foreground: Color, background: Color) -> Self {
        Self {
            character,
            foreground,
            background,
            flags: CellFlags::NONE,
            extra: None,
        }
    }

    pub const fn flags(mut self, flags: CellFlags) -> Self {
        self.flags = flags;
        self
    }

    /// Trailing zero-width codepoints (such as variation selectors `U+FE0F`,
    /// combining marks, or ZWJ `U+200D`) attached to this cell, if any.
    pub fn extra(&self) -> Option<&str> {
        self.extra.as_deref()
    }

    /// Attach trailing zero-width codepoints to this cell. An empty string
    /// clears any attached codepoints without allocating.
    pub fn with_extra(mut self, extra: impl Into<Arc<str>>) -> Self {
        let extra = extra.into();
        self.extra = (!extra.is_empty()).then_some(extra);
        self
    }

    /// Attach trailing zero-width characters (such as from a terminal emulator's
    /// cell zerowidth slice) to this cell.
    pub fn with_zerowidth(mut self, chars: &[char]) -> Self {
        if chars.is_empty() {
            self.extra = None;
        } else {
            let s: String = chars.iter().copied().collect();
            self.extra = Some(Arc::from(s));
        }
        self
    }

    /// The foreground and background as drawn, after `INVERSE`. The swap
    /// keeps each color as given, alpha included, so a transparent
    /// background becomes a transparent foreground and the glyph does not
    /// show. Pass an opaque background with `INVERSE`.
    pub fn drawn_colors(&self) -> (Color, Color) {
        if self.flags.contains(CellFlags::INVERSE) {
            (self.background, self.foreground)
        } else {
            (self.foreground, self.background)
        }
    }

    /// Whether the cell draws a glyph.
    pub fn has_glyph(&self) -> bool {
        !matches!(self.character, ' ' | '\0')
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::EMPTY
    }
}

/// How the cursor is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellCursorShape {
    /// Fill the cell. The character is drawn in `CellCursor::text_color`.
    #[default]
    Block,
    /// The outline of the cell, for a grid without keyboard focus.
    HollowBlock,
    /// A vertical bar at the left edge of the cell.
    Bar,
    /// A horizontal bar at the bottom of the cell.
    Underline,
}

/// The cursor of a grid. The grid does not blink it: the application shows
/// and hides it with [`CellGrid::cursor`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellCursor {
    pub column: u32,
    pub row: u32,
    pub shape: CellCursorShape,
    pub color: Color,
    /// The color of the character under a `Block` cursor.
    pub text_color: Color,
}

/// The size of one cell in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellMetrics {
    pub width: f32,
    pub height: f32,
}

impl CellMetrics {
    /// The whole columns and rows that fit an area of this size. Each count
    /// is at least one, so a terminal never gets a zero size, and at most
    /// [`CellGrid::MAX_SIDE`].
    pub fn fit(self, width: f32, height: f32) -> (u32, u32) {
        let count = |extent: f32, cell: f32| {
            if extent.is_finite() && cell.is_finite() && cell > 0. {
                // The small tolerance absorbs rounding in layout.
                ((extent / cell + 1e-3).floor() as u32).clamp(1, CellGrid::MAX_SIDE)
            } else {
                1
            }
        };
        (count(width, self.width), count(height, self.height))
    }
}

/// The columns and rows that fit a grid node, and the cell size used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellGridFit {
    pub columns: u32,
    pub rows: u32,
    pub cell: CellMetrics,
}

/// An immutable grid of character cells in row order. Clones share the cell
/// allocation. Build a new grid for each screen update; rows that did not
/// change keep their shaped glyphs in the renderer.
#[derive(Clone, PartialEq)]
pub struct CellGrid {
    columns: u32,
    rows: u32,
    cells: Arc<[Cell]>,
    cursor: Option<CellCursor>,
    family: FontFamily,
    font_size: f32,
    line_height: Option<f32>,
    ligatures: bool,
}

impl CellGrid {
    /// The largest supported number of columns or rows.
    pub const MAX_SIDE: u32 = 4096;
    /// The font size of a new grid, in logical pixels.
    pub const DEFAULT_FONT_SIZE: f32 = 13.;

    /// Create a grid from `columns * rows` cells in row order. Reject a zero
    /// side, a side above `MAX_SIDE`, or a mismatched cell count.
    pub fn new(columns: u32, rows: u32, cells: impl Into<Arc<[Cell]>>) -> Option<Self> {
        if !(1..=Self::MAX_SIDE).contains(&columns) || !(1..=Self::MAX_SIDE).contains(&rows) {
            return None;
        }
        let cells = cells.into();
        (cells.len() == columns as usize * rows as usize).then_some(Self {
            columns,
            rows,
            cells,
            cursor: None,
            family: FontFamily::Default,
            font_size: Self::DEFAULT_FONT_SIZE,
            line_height: None,
            ligatures: true,
        })
    }

    /// Set the font family. Use a monospace face that the application added
    /// to the text system. With a proportional face the renderer places each
    /// character at its own cell, which is slower.
    pub fn font_family(mut self, family: FontFamily) -> Self {
        self.family = family;
        self
    }

    /// Set the font size in logical pixels. A nonfinite or nonpositive size
    /// keeps the current one.
    pub fn font_size(mut self, size: f32) -> Self {
        if size.is_finite() && size > 0. {
            self.font_size = size;
        }
        self
    }

    /// Set the row height in logical pixels. The default is 1.25 times the
    /// font size, rounded up to a whole pixel.
    pub fn line_height(mut self, height: f32) -> Self {
        if height.is_finite() && height > 0. {
            self.line_height = Some(height);
        }
        self
    }

    /// Show the cursor, or hide it with `None`.
    pub fn cursor(mut self, cursor: Option<CellCursor>) -> Self {
        self.cursor = cursor;
        self
    }

    /// Enable or disable OpenType ligatures (including contextual alternates
    /// `calt`) when shaping cells. Enabled by default.
    pub fn ligatures(mut self, enabled: bool) -> Self {
        self.ligatures = enabled;
        self
    }

    /// Whether OpenType ligatures are enabled when shaping cells.
    pub fn ligatures_enabled(&self) -> bool {
        self.ligatures
    }

    pub fn columns(&self) -> u32 {
        self.columns
    }

    pub fn rows(&self) -> u32 {
        self.rows
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// The cells of one row. Panics if `row` is out of range.
    pub fn row(&self, row: u32) -> &[Cell] {
        let start = row as usize * self.columns as usize;
        &self.cells[start..start + self.columns as usize]
    }

    pub fn cursor_state(&self) -> Option<CellCursor> {
        self.cursor
    }

    pub fn family(&self) -> &FontFamily {
        &self.family
    }

    pub fn size(&self) -> f32 {
        self.font_size
    }

    /// The row height in logical pixels.
    pub fn row_height(&self) -> f32 {
        self.line_height
            .unwrap_or_else(|| (self.font_size * 1.25).ceil())
    }

    /// The text style a renderer shapes regular cells with. Pass it to
    /// [`crate::TextMeasurer::cell_metrics`] for the cell size.
    pub fn text_style(&self) -> TextStyle {
        let mut style = TextStyle::new(self.font_size);
        style.line_height = Some(self.row_height());
        style.family = self.family.clone();
        style
    }

    /// The size of the whole grid for a cell size.
    pub fn extent(&self, cell: CellMetrics) -> (f32, f32) {
        (
            self.columns as f32 * cell.width,
            self.rows as f32 * cell.height,
        )
    }

    /// Whether two grids use the same cell allocation and dimensions.
    pub fn shares_cells(&self, other: &Self) -> bool {
        self.columns == other.columns
            && self.rows == other.rows
            && Arc::ptr_eq(&self.cells, &other.cells)
    }

    /// The characters of the grid as lines of text, without trailing blanks.
    /// Use it for copy, for search, or as an accessibility description.
    pub fn text(&self) -> String {
        let mut text = String::new();
        for row in 0..self.rows {
            if row > 0 {
                text.push('\n');
            }
            let start = text.len();
            let mut skip = false;
            for cell in self.row(row) {
                if std::mem::take(&mut skip) {
                    continue;
                }
                skip = cell.flags.contains(CellFlags::WIDE);
                if cell.has_glyph() {
                    text.push(cell.character);
                    if let Some(extra) = cell.extra() {
                        text.push_str(extra);
                    }
                } else {
                    text.push(' ');
                }
            }
            text.truncate(start + text[start..].trim_end_matches(' ').len());
        }
        text
    }
}

impl fmt::Debug for CellGrid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CellGrid")
            .field("columns", &self.columns)
            .field("rows", &self.rows)
            .field("cursor", &self.cursor)
            .field("family", &self.family)
            .field("font_size", &self.font_size)
            .field("ligatures", &self.ligatures)
            .finish_non_exhaustive()
    }
}

/// A grid draw with its node bounds and ancestor clip. Cells start at the
/// top left of `rect`. The renderer supplies the cell size.
#[derive(Clone, Debug, PartialEq)]
pub struct CellGridPaint {
    grid: CellGrid,
    rect: Rect,
    clip: Rect,
}

impl CellGridPaint {
    /// Reject invalid geometry or a grid with no visible intersection.
    pub fn new(grid: CellGrid, rect: Rect, clip: Rect) -> Option<Self> {
        let valid = |r: Rect| {
            [r.x, r.y, r.width, r.height]
                .into_iter()
                .all(f32::is_finite)
                && r.width >= 0.
                && r.height >= 0.
        };
        if !valid(rect) || !valid(clip) {
            return None;
        }
        let visible = rect.intersect(clip);
        (visible.width > 0. && visible.height > 0.).then_some(Self { grid, rect, clip })
    }

    pub fn grid(&self) -> &CellGrid {
        &self.grid
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    /// The node bounds intersected with the ancestor clip. Cells that do not
    /// fit the node are cut off here.
    pub fn clip(&self) -> Rect {
        self.rect.intersect(self.clip)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(text: &[&str]) -> CellGrid {
        let columns = text[0].chars().count() as u32;
        let cells: Vec<Cell> = text
            .iter()
            .flat_map(|row| row.chars())
            .map(|c| Cell::new(c, Color::rgb(255, 255, 255), Color::TRANSPARENT))
            .collect();
        CellGrid::new(columns, text.len() as u32, cells).expect("valid grid")
    }

    #[test]
    fn a_grid_rejects_a_wrong_cell_count_and_a_zero_side() {
        assert!(CellGrid::new(2, 2, vec![Cell::EMPTY; 3]).is_none());
        assert!(CellGrid::new(0, 2, Vec::<Cell>::new()).is_none());
        assert!(CellGrid::new(CellGrid::MAX_SIDE + 1, 1, Vec::<Cell>::new()).is_none());
        assert!(CellGrid::new(2, 2, vec![Cell::EMPTY; 4]).is_some());
    }

    #[test]
    fn text_drops_trailing_blanks_and_the_second_half_of_a_wide_cell() {
        let mut cells = vec![Cell::EMPTY; 8];
        cells[0] = Cell::new('中', Color::rgb(0, 0, 0), Color::TRANSPARENT).flags(CellFlags::WIDE);
        cells[1].character = 'x';
        cells[2].character = 'a';
        cells[5].character = 'b';
        let grid = CellGrid::new(4, 2, cells).expect("valid grid");
        assert_eq!(grid.text(), "中a\n b");
    }

    #[test]
    fn metrics_fit_whole_cells_and_never_zero() {
        let cell = CellMetrics {
            width: 8.,
            height: 17.,
        };
        assert_eq!(cell.fit(640., 408.), (80, 24));
        assert_eq!(cell.fit(647.9, 424.9), (80, 24));
        assert_eq!(cell.fit(3., 0.), (1, 1));
        assert_eq!(cell.fit(f32::NAN, 100.), (1, 5));
    }

    #[test]
    fn the_default_row_height_is_a_whole_pixel() {
        let g = grid(&["ab"]).font_size(13.);
        assert_eq!(g.row_height(), 17.);
        assert_eq!(g.clone().line_height(20.).row_height(), 20.);
        assert_eq!(
            g.extent(CellMetrics {
                width: 8.,
                height: 17.
            }),
            (16., 17.)
        );
    }

    #[test]
    fn inverse_swaps_the_drawn_colors() {
        let cell =
            Cell::new('a', Color::rgb(1, 2, 3), Color::rgb(4, 5, 6)).flags(CellFlags::INVERSE);
        assert_eq!(
            cell.drawn_colors(),
            (Color::rgb(4, 5, 6), Color::rgb(1, 2, 3))
        );
    }

    #[test]
    fn a_paint_needs_a_visible_area() {
        let g = grid(&["ab"]);
        let rect = Rect {
            x: 0.,
            y: 0.,
            width: 100.,
            height: 50.,
        };
        let outside = Rect {
            x: 200.,
            y: 0.,
            width: 10.,
            height: 10.,
        };
        assert!(CellGridPaint::new(g.clone(), rect, rect).is_some());
        assert!(CellGridPaint::new(g, rect, outside).is_none());
    }

    #[test]
    fn a_grid_node_compiles_to_one_extended_op_and_no_legacy_op() {
        use crate::{
            DisplayList, ExtendedDisplayList, ExtendedPaintOp, LayoutEngine, Length, MicroDom,
            Node, Rect, Role, Style, TextMeasurer,
        };
        struct Metrics;
        impl TextMeasurer for Metrics {
            fn measure(&mut self, text: &str, size: f32, _: Option<f32>) -> (f32, f32) {
                (text.len() as f32 * size / 2., size * 1.25)
            }
        }
        let cell = Cell::new('a', Color::rgb(255, 255, 255), Color::TRANSPARENT);
        let grid = CellGrid::new(2, 1, vec![cell; 2]).unwrap();
        let mut dom = MicroDom::new(Node::new(Role::Window, ""));
        dom.append(
            dom.root(),
            Node::new(Role::Group, "Terminal")
                .cell_grid(grid.clone())
                .styled(
                    Style::column()
                        .width(Length::Px(100.))
                        .height(Length::Px(40.)),
                ),
        )
        .unwrap();
        let layout = LayoutEngine::default()
            .compute(&dom, 200., 100., &mut Metrics)
            .unwrap();
        let extended = ExtendedDisplayList::compile_with_interaction(
            &dom,
            &layout,
            None,
            &Default::default(),
            crate::InteractionState::default(),
        );
        let grids: Vec<_> = extended
            .ops()
            .iter()
            .filter_map(|op| match op {
                ExtendedPaintOp::CellGrid(paint) => Some(paint),
                _ => None,
            })
            .collect();
        assert_eq!(grids.len(), 1);
        assert_eq!(grids[0].rect(), Rect::new(0., 0., 100., 40.));
        assert!(grids[0].grid().shares_cells(&grid));
        // The imported display list has no grid operation.
        let legacy = DisplayList::compile(&dom, &layout, None);
        assert_eq!(legacy.ops.len(), extended.ops().len() - 1);
        assert_eq!(
            CellMetrics {
                width: 0.001,
                height: 10.
            }
            .fit(100., 100.),
            (CellGrid::MAX_SIDE, 10)
        );
    }

    #[test]
    fn italic_flag_and_ligatures_option_have_expected_defaults_and_bits() {
        assert_eq!(CellFlags::ITALIC.bits(), 1 << 5);
        let combined = CellFlags::BOLD | CellFlags::ITALIC | CellFlags::UNDERLINE;
        assert!(combined.contains(CellFlags::ITALIC));
        assert!(combined.contains(CellFlags::BOLD));
        assert!(!CellFlags::BOLD.contains(CellFlags::ITALIC));

        let g = grid(&["->"]);
        assert!(g.ligatures_enabled(), "ligatures default to enabled");
        let disabled = g.clone().ligatures(false);
        assert!(!disabled.ligatures_enabled());
        assert_ne!(g, disabled);
        assert_eq!(disabled.ligatures(true), g);
    }

    #[test]
    fn cell_extra_preserves_zerowidth_selectors_and_zwj_in_grid_text() {
        let fg = Color::rgb(255, 255, 255);
        let warn = Cell::new('⚠', fg, Color::TRANSPARENT).with_zerowidth(&['\u{fe0f}']);
        assert_eq!(warn.extra(), Some("\u{fe0f}"));
        let empty = Cell::new('a', fg, Color::TRANSPARENT).with_zerowidth(&[]);
        assert_eq!(empty.extra(), None);
        let man = Cell::new('👨', fg, Color::TRANSPARENT)
            .flags(CellFlags::WIDE)
            .with_extra("\u{200d}");
        let laptop = Cell::new('💻', fg, Color::TRANSPARENT).flags(CellFlags::WIDE);
        let grid = CellGrid::new(
            6,
            1,
            vec![warn, empty, man, Cell::EMPTY, laptop, Cell::EMPTY],
        )
        .unwrap();
        assert_eq!(grid.text(), "⚠️a👨‍💻");
    }
}

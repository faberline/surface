//! Row shaping, the row cache and quad geometry for a character grid.
//!
//! Box-drawing and block characters are not shaped: `cell_shapes` turns them
//! into quads, and their columns are blank in the row's text.
//!
//! A row of cells is shaped as one run when its glyphs land on the cell
//! columns, as they do with a monospace face. Otherwise the row is split
//! and each part starts at its own column. Shaped rows are kept by content,
//! so a frame only shapes the rows that changed.

use std::{
    collections::{hash_map::DefaultHasher, HashMap},
    hash::{Hash, Hasher},
    ops::Range,
    sync::Arc,
};

use glyphon::Buffer;
use surface::{
    CellCursorShape, CellFlags, CellGrid, CellGridPaint, CellMetrics, Color, TextMeasurer,
    TextStyle,
};

use crate::{cell_shapes, TextSystem};

/// The farthest a glyph may sit from its column, in logical pixels.
const COLUMN_TOLERANCE: f32 = 0.25;
/// Rows kept after a frame that did not use them, up to this many in all.
const MAX_CACHED_ROWS: usize = 4096;

/// What one column contributes to the glyphs of its row.
#[derive(Clone, PartialEq)]
struct Ink {
    character: char,
    extra: Option<Arc<str>>,
    color: Color,
    bold: bool,
    italic: bool,
    wide: bool,
}

impl Ink {
    const BLANK: Self = Self {
        character: ' ',
        extra: None,
        color: Color::TRANSPARENT,
        bold: false,
        italic: false,
        wide: false,
    };

    fn has_glyph(&self) -> bool {
        self.character != ' '
    }
}

/// A shaped run that starts at a column of its row.
pub(crate) struct Segment {
    pub column: u32,
    pub buffer: Buffer,
}

struct Row {
    segments: Vec<Segment>,
    used: u64,
}

/// Shaped rows by content, shared by every grid the renderer draws.
#[derive(Default)]
pub(crate) struct Rows {
    rows: HashMap<u64, Row>,
    frame: u64,
    shaped: u64,
}

impl Rows {
    pub(crate) fn begin_frame(&mut self) {
        self.frame += 1;
    }

    /// Drop rows that this frame did not use once the cache is full.
    pub(crate) fn end_frame(&mut self) {
        if self.rows.len() > MAX_CACHED_ROWS {
            let frame = self.frame;
            self.rows.retain(|_, row| row.used == frame);
        }
    }

    /// The number of rows shaped since the renderer was created.
    pub(crate) fn shaped(&self) -> u64 {
        self.shaped
    }

    /// Shape one row if it is not cached. Returns its key, or `None` for a
    /// row without glyphs.
    pub(crate) fn prepare(
        &mut self,
        text: &mut TextSystem,
        style: &TextStyle,
        cell_width: f32,
        grid: &CellGrid,
        row: u32,
    ) -> Option<u64> {
        let inks = inks(grid, row);
        let last = inks.iter().rposition(Ink::has_glyph)?;
        let inks = &inks[..=last];
        let ligatures = grid.ligatures_enabled();
        let key = key(inks, style, cell_width, ligatures);
        let frame = self.frame;
        let entry = self.rows.entry(key).or_insert_with(|| {
            self.shaped += 1;
            let mut segments = Vec::new();
            shape(text, style, cell_width, ligatures, inks, 0, &mut segments);
            Row { segments, used: 0 }
        });
        entry.used = frame;
        Some(key)
    }

    pub(crate) fn segments(&self, key: u64) -> &[Segment] {
        self.rows.get(&key).map_or(&[], |row| &row.segments)
    }
}

fn inks(grid: &CellGrid, row: u32) -> Vec<Ink> {
    let block = grid
        .cursor_state()
        .filter(|cursor| cursor.row == row && cursor.shape == CellCursorShape::Block);
    let mut covered = false;
    grid.row(row)
        .iter()
        .enumerate()
        .map(|(column, cell)| {
            if std::mem::take(&mut covered) {
                return Ink::BLANK;
            }
            // A wide cell covers the next column even when it draws nothing,
            // as `CellGrid::text` reads it.
            let wide = cell.flags.contains(CellFlags::WIDE);
            covered = wide;
            if !cell.has_glyph()
                || cell.character.is_control()
                || cell_shapes::is_shape(cell.character)
            {
                return Ink::BLANK;
            }
            let color = match block {
                Some(cursor) if cursor.column as usize == column => cursor.text_color,
                _ => cell.drawn_colors().0,
            };
            Ink {
                character: cell.character,
                extra: cell.extra().map(Arc::from),
                color,
                bold: cell.flags.contains(CellFlags::BOLD),
                italic: cell.flags.contains(CellFlags::ITALIC),
                wide,
            }
        })
        .collect()
}

fn key(inks: &[Ink], style: &TextStyle, cell_width: f32, ligatures: bool) -> u64 {
    let mut hasher = DefaultHasher::new();
    style.family.hash(&mut hasher);
    style.font_size.to_bits().hash(&mut hasher);
    style.line_height.map(f32::to_bits).hash(&mut hasher);
    style.weight.hash(&mut hasher);
    cell_width.to_bits().hash(&mut hasher);
    ligatures.hash(&mut hasher);
    for ink in inks {
        ink.character.hash(&mut hasher);
        ink.extra.hash(&mut hasher);
        let Color(r, g, b, a) = ink.color;
        [r, g, b, a].hash(&mut hasher);
        (ink.bold, ink.italic, ink.wide).hash(&mut hasher);
    }
    hasher.finish()
}

/// Shape `inks` as one run. The flag says whether every glyph starts at
/// its column.
fn run(
    text: &mut TextSystem,
    style: &TextStyle,
    cell_width: f32,
    ligatures: bool,
    inks: &[Ink],
) -> (Buffer, bool) {
    let mut string = String::new();
    // The byte offset and the column of each character.
    let mut columns = Vec::with_capacity(inks.len());
    let mut spans: Vec<(Range<usize>, Color, bool, bool)> = Vec::new();
    for (column, ink) in inks.iter().enumerate() {
        if column > 0 && inks[column - 1].wide {
            continue;
        }
        let start = string.len();
        columns.push((start, column));
        string.push(ink.character);
        if let Some(extra) = &ink.extra {
            string.push_str(extra);
        }
        match spans.last_mut() {
            // A blank has no ink of its own.
            Some((range, color, bold, italic))
                if !ink.has_glyph()
                    || (*color == ink.color && *bold == ink.bold && *italic == ink.italic) =>
            {
                range.end = string.len();
            }
            _ => spans.push((start..string.len(), ink.color, ink.bold, ink.italic)),
        }
    }
    let spans: Vec<(&str, Color, bool, bool)> = spans
        .iter()
        .map(|(range, color, bold, italic)| (&string[range.clone()], *color, *bold, *italic))
        .collect();
    let buffer = text.cell_run(style, ligatures, &spans);
    let mut lines = 0;
    let mut aligned = true;
    for line in buffer.layout_runs() {
        lines += 1;
        for glyph in line.glyphs {
            let Ok(index) = columns.binary_search_by_key(&glyph.start, |(start, _)| *start) else {
                continue;
            };
            let expected = columns[index].1 as f32 * cell_width;
            aligned &= (glyph.x - expected).abs() <= COLUMN_TOLERANCE;
        }
    }
    (buffer, aligned && lines <= 1)
}

fn shape(
    text: &mut TextSystem,
    style: &TextStyle,
    cell_width: f32,
    ligatures: bool,
    inks: &[Ink],
    column: u32,
    out: &mut Vec<Segment>,
) {
    let Some(first) = inks.iter().position(Ink::has_glyph) else {
        return;
    };
    let last = inks.iter().rposition(Ink::has_glyph).unwrap_or(first);
    let inks = &inks[first..=last];
    let column = column + first as u32;
    let (buffer, aligned) = run(text, style, cell_width, ligatures, inks);
    if aligned || inks.len() == 1 {
        out.push(Segment { column, buffer });
        return;
    }
    let ascii = |ink: &Ink| ink.character.is_ascii() && ink.extra.is_none();
    if inks.iter().all(ascii) {
        // A proportional face: give every character its own cell.
        for (offset, ink) in inks.iter().enumerate().filter(|(_, ink)| ink.has_glyph()) {
            let (buffer, _) = run(
                text,
                style,
                cell_width,
                ligatures,
                std::slice::from_ref(ink),
            );
            out.push(Segment {
                column: column + offset as u32,
                buffer,
            });
        }
        return;
    }
    // A fallback face drew some characters. Keep the runs that the grid's
    // own face can draw, and anchor every other character (or multi-cell
    // emoji cluster such as ZWJ sequences, regional-indicator flags, or
    // skin-tone modifiers) at its starting column.
    let mut start = 0;
    while start < inks.len() {
        if ascii(&inks[start]) {
            let end = inks[start..]
                .iter()
                .position(|ink| !ascii(ink))
                .map_or(inks.len(), |offset| start + offset);
            shape(
                text,
                style,
                cell_width,
                ligatures,
                &inks[start..end],
                column + start as u32,
                out,
            );
            start = end;
        } else {
            let mut end = (start + if inks[start].wide { 2 } else { 1 }).min(inks.len());
            let mut last_idx = start;
            // Keep Regional Indicator flag pairs (e.g. 🇹🇼) together in one run.
            if matches!(inks[start].character, '\u{1F1E6}'..='\u{1F1FF}')
                && end < inks.len()
                && matches!(inks[end].character, '\u{1F1E6}'..='\u{1F1FF}')
            {
                last_idx = end;
                end = (end + if inks[end].wide { 2 } else { 1 }).min(inks.len());
            }
            // Keep ZWJ chains (e.g. 👨‍💻) and trailing emoji skin-tone modifiers together.
            while end < inks.len() {
                let ends_with_zwj = inks[last_idx]
                    .extra
                    .as_deref()
                    .is_some_and(|extra| extra.ends_with('\u{200D}'));
                let next_is_skin_tone = matches!(inks[end].character, '\u{1F3FB}'..='\u{1F3FF}');
                if (ends_with_zwj || next_is_skin_tone) && inks[end].has_glyph() {
                    last_idx = end;
                    end = (end + if inks[end].wide { 2 } else { 1 }).min(inks.len());
                } else {
                    break;
                }
            }
            let (buffer, _) = run(text, style, cell_width, ligatures, &inks[start..end]);
            out.push(Segment {
                column: column + start as u32,
                buffer,
            });
            start = end;
        }
    }
}

/// The cell size the renderer draws `grid` with.
pub(crate) fn metrics(text: &mut TextSystem, grid: &CellGrid) -> (TextStyle, CellMetrics) {
    let style = grid.text_style();
    let cell = text.cell_metrics(&style);
    (style, cell)
}

/// The rows that intersect the visible part of the grid.
pub(crate) fn visible_rows(paint: &CellGridPaint, cell: CellMetrics) -> Range<u32> {
    let rows = paint.grid().rows();
    let clip = paint.clip();
    let top = paint.rect().y;
    if cell.height <= 0. || !cell.height.is_finite() {
        return 0..0;
    }
    let first = ((clip.y - top) / cell.height).floor().max(0.) as u32;
    let end = ((clip.y + clip.height - top) / cell.height).ceil().max(0.) as u32;
    first.min(rows)..end.min(rows)
}

/// A piece of paint with edges on physical pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Quad {
    /// Left, top, right and bottom in physical pixels.
    pub edges: [f32; 4],
    pub color: Color,
    pub kind: Kind,
}

/// How a quad covers its edges.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    /// Every pixel inside the edges, with no soft border.
    Fill,
    /// An outline of this width inside the edges.
    Outline(f32),
    /// The part inside the edges of a rounded outline around `frame`.
    Arc {
        frame: [f32; 4],
        radius: f32,
        width: f32,
    },
    /// A slanted line of `width`, cut to a convex polygon. Each point has
    /// its distance from one side of the line.
    Line {
        points: Vec<([f32; 2], f32)>,
        width: f32,
    },
}

/// Where a strikethrough runs, in logical pixels from the top of a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Strike {
    /// The baseline of the grid's face.
    pub baseline: f32,
    /// How far the middle of a lowercase letter is above the baseline.
    pub rise: f32,
}

/// The rectangles under and over the glyphs of the visible rows.
/// Backgrounds, a block cursor and then the box and block shapes are under.
/// Underlines, strikethroughs and the other cursor shapes are over.
/// Neighboring cells with one color share a background or a line.
pub(crate) fn quads(
    paint: &CellGridPaint,
    cell: CellMetrics,
    scale: f32,
    rows: Range<u32>,
    strike: Strike,
) -> (Vec<Quad>, Vec<Quad>) {
    let grid = paint.grid();
    let rect = paint.rect();
    let x = |column: u32| ((rect.x + column as f32 * cell.width) * scale).round();
    let y = |row: u32| ((rect.y + row as f32 * cell.height) * scale).round();
    let thin = scale.round().max(1.);
    let mut under = Vec::new();
    let mut shapes = Vec::new();
    let mut over = Vec::new();
    let fill_quad = |edges, color| Quad {
        edges,
        color,
        kind: Kind::Fill,
    };
    for row in rows {
        let cells = grid.row(row);
        let (top, bottom) = (y(row), y(row + 1));
        let line = (top + (bottom - top) * 0.88).round().min(bottom - thin);
        let middle = top + (strike.baseline * scale).round() - strike.rise * scale;
        let struck = (middle - thin / 2.)
            .round()
            .clamp(top, (bottom - thin).max(top));
        let block = grid
            .cursor_state()
            .filter(|cursor| cursor.row == row && cursor.shape == CellCursorShape::Block);
        // The drawn foreground of a column, as `inks` picks it.
        let ink = |column: u32| match block {
            Some(cursor) if cursor.column == column => cursor.text_color,
            _ => cells[column as usize].drawn_colors().0,
        };
        let mut fill: Option<(u32, Color)> = None;
        let mut rule: Option<(u32, Color)> = None;
        let mut through: Option<(u32, Color)> = None;
        // The strikethrough color of a wide cell, for the column it covers.
        let mut covered: Option<Option<Color>> = None;
        for column in 0..=grid.columns() {
            let cell = cells.get(column as usize);
            let background = cell
                .map(|cell| cell.drawn_colors().1)
                .filter(|color| color.3 != 0);
            if fill.map(|(_, color)| color) != background {
                if let Some((start, color)) = fill {
                    under.push(fill_quad([x(start), top, x(column), bottom], color));
                }
                fill = background.map(|color| (column, color));
            }
            let underline = cell
                .filter(|cell| cell.flags.contains(CellFlags::UNDERLINE))
                .map(|cell| cell.drawn_colors().0);
            if rule.map(|(_, color)| color) != underline {
                if let Some((start, color)) = rule {
                    over.push(fill_quad([x(start), line, x(column), line + thin], color));
                }
                rule = underline.map(|color| (column, color));
            }
            let strikethrough = match (covered.take(), cell) {
                (Some(leader), Some(_)) => leader,
                (_, Some(cell)) => {
                    let wide = cell.flags.contains(CellFlags::WIDE);
                    let own = cell
                        .flags
                        .contains(CellFlags::STRIKETHROUGH)
                        .then(|| ink(column));
                    if wide {
                        covered = Some(own);
                    }
                    if cell_shapes::is_shape(cell.character) {
                        let end = (column + if wide { 2 } else { 1 }).min(grid.columns());
                        let color = ink(column);
                        if color.3 != 0 {
                            cell_shapes::push(
                                cell.character,
                                [x(column), top, x(end), bottom],
                                thin,
                                color,
                                &mut shapes,
                            );
                        }
                    }
                    own
                }
                (_, None) => None,
            };
            if through.map(|(_, color)| color) != strikethrough {
                if let Some((start, color)) = through {
                    over.push(fill_quad(
                        [x(start), struck, x(column), struck + thin],
                        color,
                    ));
                }
                through = strikethrough.map(|color| (column, color));
            }
        }
        let Some(cursor) = grid
            .cursor_state()
            .filter(|cursor| cursor.row == row && cursor.column < grid.columns())
        else {
            continue;
        };
        let wide = cells[cursor.column as usize]
            .flags
            .contains(CellFlags::WIDE);
        let left = x(cursor.column);
        let right = x((cursor.column + if wide { 2 } else { 1 }).min(grid.columns()));
        let bar = (2. * scale).round().max(1.);
        let (list, edges, kind) = match cursor.shape {
            CellCursorShape::Block => (&mut under, [left, top, right, bottom], Kind::Fill),
            CellCursorShape::HollowBlock => {
                (&mut over, [left, top, right, bottom], Kind::Outline(thin))
            }
            CellCursorShape::Bar => (
                &mut over,
                [left, top, (left + bar).min(right), bottom],
                Kind::Fill,
            ),
            CellCursorShape::Underline => (
                &mut over,
                [left, (bottom - bar).max(top), right, bottom],
                Kind::Fill,
            ),
        };
        list.push(Quad {
            edges,
            color: cursor.color,
            kind,
        });
    }
    // After every background and block cursor.
    under.append(&mut shapes);
    let visible = |quad: &Quad| quad.edges[2] > quad.edges[0] && quad.edges[3] > quad.edges[1];
    under.retain(visible);
    over.retain(visible);
    (under, over)
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface::{Cell, CellCursor, FontFamily, Rect};

    const INK: Color = Color(220, 220, 220, 255);
    const STRIKE: Strike = Strike {
        baseline: 12.,
        rise: 4.,
    };

    /// The bundled sans with one advance for every glyph and a new family
    /// name. Surface bundles no monospace face.
    fn mono_font() -> Vec<u8> {
        let mut bytes = include_bytes!("../assets/Tuffy.ttf").to_vec();
        let table = |bytes: &[u8], tag: &[u8; 4]| -> (usize, usize) {
            let count = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
            let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            (0..count)
                .map(|i| 12 + 16 * i)
                .find(|record| &bytes[*record..*record + 4] == tag)
                .map(|record| (word(record + 8) as usize, word(record + 12) as usize))
                .expect("font table")
        };
        let (head, _) = table(&bytes, b"head");
        let units = u16::from_be_bytes([bytes[head + 18], bytes[head + 19]]);
        let (hhea, _) = table(&bytes, b"hhea");
        let metrics = u16::from_be_bytes([bytes[hhea + 34], bytes[hhea + 35]]) as usize;
        let (hmtx, _) = table(&bytes, b"hmtx");
        for glyph in 0..metrics {
            let at = hmtx + 4 * glyph;
            bytes[at..at + 2].copy_from_slice(&(units * 6 / 10).to_be_bytes());
        }
        // The name table stores the family as single-byte and as UTF-16BE text.
        let (name, len) = table(&bytes, b"name");
        let wide: Vec<u8> = b"Tuffy".iter().flat_map(|b| [0, *b]).collect();
        let mut renamed = 0;
        for at in name..name + len {
            if bytes[at..].starts_with(b"Tuffy") {
                bytes[at + 4] = b'm';
                renamed += 1;
            } else if bytes[at..].starts_with(&wide) {
                bytes[at + 9] = b'm';
                renamed += 1;
            }
        }
        assert!(renamed > 0, "the font names its family");
        bytes
    }

    fn mono_text() -> (TextSystem, FontFamily) {
        let mut text = TextSystem::default();
        text.add_font(mono_font());
        (text, FontFamily::Named("Tuffm".into()))
    }

    fn grid(lines: &[&str], family: FontFamily) -> CellGrid {
        let columns = lines.iter().map(|line| line.chars().count()).max().unwrap();
        let mut cells = Vec::new();
        for line in lines {
            let mut row: Vec<Cell> = line
                .chars()
                .map(|c| Cell::new(c, INK, Color::TRANSPARENT))
                .collect();
            row.resize(columns, Cell::EMPTY);
            cells.extend(row);
        }
        CellGrid::new(columns as u32, lines.len() as u32, cells)
            .unwrap()
            .font_family(family)
            .font_size(20.)
    }

    fn prepare(rows: &mut Rows, text: &mut TextSystem, grid: &CellGrid) -> Vec<Option<u64>> {
        let (style, cell) = metrics(text, grid);
        rows.begin_frame();
        let keys = (0..grid.rows())
            .map(|row| rows.prepare(text, &style, cell.width, grid, row))
            .collect();
        rows.end_frame();
        keys
    }

    /// The column and the logical x of every glyph in a row.
    fn glyphs(rows: &Rows, key: u64, cell_width: f32) -> Vec<f32> {
        let mut xs = Vec::new();
        for segment in rows.segments(key) {
            for line in segment.buffer.layout_runs() {
                for glyph in line.glyphs {
                    if glyph.w > 0. && &line.text[glyph.start..glyph.end] != " " {
                        xs.push(segment.column as f32 * cell_width + glyph.x);
                    }
                }
            }
        }
        xs.sort_by(f32::total_cmp);
        xs
    }

    #[test]
    fn the_cell_width_is_the_exact_advance_of_the_grid_face() {
        let (mut text, family) = mono_text();
        let (_, cell) = metrics(&mut text, &grid(&["0"], family));
        // 1228 of 2048 units at 20 pixels. `measure_text` would report 12.
        assert!((cell.width - 11.992).abs() < 1e-3, "{cell:?}");
        assert_eq!(cell.height, 25.);
    }

    #[test]
    fn a_monospace_row_is_one_run_on_the_cell_columns() {
        let (mut text, family) = mono_text();
        let grid = grid(&["  ls -la 0123", ""], family);
        let mut rows = Rows::default();
        let keys = prepare(&mut rows, &mut text, &grid);
        assert_eq!(keys[1], None, "a blank row has no glyphs");
        let key = keys[0].unwrap();
        assert_eq!(rows.segments(key).len(), 1);
        assert_eq!(rows.segments(key)[0].column, 2);
        let xs = glyphs(&rows, key, 12.);
        let expected: Vec<f32> = [2, 3, 5, 6, 7, 9, 10, 11, 12]
            .iter()
            .map(|column| *column as f32 * 12.)
            .collect();
        assert_eq!(xs.len(), expected.len());
        for (x, expected) in xs.iter().zip(&expected) {
            assert!((x - expected).abs() <= COLUMN_TOLERANCE, "{xs:?}");
        }
    }

    #[cfg(feature = "bundled-fonts")]
    #[test]
    fn a_proportional_face_still_puts_every_character_on_its_column() {
        let mut text = TextSystem::default();
        let grid = grid(&["Will it fit"], FontFamily::Default);
        let (_, cell) = metrics(&mut text, &grid);
        let mut rows = Rows::default();
        let key = prepare(&mut rows, &mut text, &grid)[0].unwrap();
        assert_eq!(rows.segments(key).len(), 9, "one segment for each letter");
        let xs = glyphs(&rows, key, cell.width);
        let expected = [0, 1, 2, 3, 5, 6, 8, 9, 10].map(|column| column as f32 * cell.width);
        for (x, expected) in xs.iter().zip(&expected) {
            assert!((x - expected).abs() <= COLUMN_TOLERANCE, "{xs:?}");
        }
    }

    #[test]
    fn a_fallback_character_does_not_move_the_rest_of_the_row() {
        let (mut text, family) = mono_text();
        let mut cells: Vec<Cell> = "ab中 cd"
            .chars()
            .map(|c| Cell::new(c, INK, Color::TRANSPARENT))
            .collect();
        cells[2].flags = CellFlags::WIDE;
        let grid = CellGrid::new(6, 1, cells)
            .unwrap()
            .font_family(family)
            .font_size(20.);
        let mut rows = Rows::default();
        let key = prepare(&mut rows, &mut text, &grid)[0].unwrap();
        let columns: Vec<u32> = rows
            .segments(key)
            .iter()
            .map(|segment| segment.column)
            .collect();
        assert_eq!(columns, [0, 2, 4]);
    }

    #[test]
    fn a_blank_wide_cell_still_covers_the_next_column() {
        let mut cells = vec![Cell::new('x', INK, Color::TRANSPARENT); 3];
        cells[0] = Cell::EMPTY.flags(CellFlags::WIDE);
        let grid = CellGrid::new(3, 1, cells).unwrap();
        let drawn: String = inks(&grid, 0).iter().map(|ink| ink.character).collect();
        assert_eq!(drawn, "  x");
        assert_eq!(grid.text(), " x");
    }

    #[test]
    fn only_a_changed_row_is_shaped_again() {
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let lines: Vec<String> = (0..24)
            .map(|row| format!("line {row} 0123456789"))
            .collect();
        let mut lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        prepare(&mut rows, &mut text, &grid(&lines, family.clone()));
        assert_eq!(rows.shaped(), 24);
        prepare(&mut rows, &mut text, &grid(&lines, family.clone()));
        assert_eq!(rows.shaped(), 24, "an equal screen shapes nothing");
        lines[7] = "changed";
        prepare(&mut rows, &mut text, &grid(&lines, family.clone()));
        assert_eq!(rows.shaped(), 25);
        // A scroll by one line moves rows. Their content is already shaped.
        lines.rotate_left(1);
        prepare(&mut rows, &mut text, &grid(&lines, family));
        assert_eq!(rows.shaped(), 25);
    }

    #[test]
    fn a_background_change_keeps_the_shaped_row() {
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let plain = grid(&["abc"], family.clone());
        prepare(&mut rows, &mut text, &plain);
        let mut cells = plain.cells().to_vec();
        cells[1].background = Color::rgb(90, 0, 0);
        let filled = CellGrid::new(3, 1, cells)
            .unwrap()
            .font_family(family)
            .font_size(20.);
        prepare(&mut rows, &mut text, &filled);
        assert_eq!(rows.shaped(), 1);
    }

    fn paint(grid: CellGrid) -> CellGridPaint {
        let rect = Rect::new(10., 20., 400., 300.);
        CellGridPaint::new(grid, rect, rect).unwrap()
    }

    #[test]
    fn neighboring_cells_with_one_background_share_a_quad() {
        let red = Color::rgb(200, 0, 0);
        let blue = Color::rgb(0, 0, 200);
        let mut cells = vec![Cell::EMPTY; 8];
        for (column, color) in [(1, red), (2, red), (3, blue)] {
            cells[column].background = color;
        }
        cells[5] = Cell::new('x', red, Color::TRANSPARENT).flags(CellFlags::INVERSE);
        let paint = paint(CellGrid::new(4, 2, cells).unwrap());
        let cell = CellMetrics {
            width: 8.,
            height: 16.,
        };
        let (under, over) = quads(&paint, cell, 2., 0..2, STRIKE);
        assert!(over.is_empty());
        let fill = |edges, color| Quad {
            edges,
            color,
            kind: Kind::Fill,
        };
        assert_eq!(
            under,
            [
                fill([36., 40., 68., 72.], red),
                fill([68., 40., 84., 72.], blue),
                fill([36., 72., 52., 104.], red),
            ]
        );
    }

    #[test]
    fn the_cursor_and_underlines_follow_their_cells() {
        let cyan = Color::rgb(0, 200, 200);
        let mut cells = vec![Cell::new('a', INK, Color::TRANSPARENT); 4];
        cells[2].flags = CellFlags::UNDERLINE;
        cells[3].flags = CellFlags::UNDERLINE;
        let cursor = |shape| CellCursor {
            column: 1,
            row: 0,
            shape,
            color: cyan,
            text_color: Color::rgb(0, 0, 0),
        };
        let cell = CellMetrics {
            width: 8.,
            height: 16.,
        };
        let grid = CellGrid::new(4, 1, cells).unwrap();
        let block = paint(grid.clone().cursor(Some(cursor(CellCursorShape::Block))));
        let (under, over) = quads(&block, cell, 1., 0..1, STRIKE);
        assert_eq!(under.len(), 1);
        assert_eq!(under[0].edges, [18., 20., 26., 36.]);
        assert_eq!(under[0].color, cyan);
        assert_eq!(over.len(), 1, "one underline for the two cells");
        assert_eq!(over[0].edges, [26., 34., 42., 35.]);
        assert_eq!(over[0].color, INK);
        // The character under a block cursor takes the cursor's text color.
        assert_eq!(inks(block.grid(), 0)[1].color, Color::rgb(0, 0, 0));

        let bar = paint(grid.clone().cursor(Some(cursor(CellCursorShape::Bar))));
        let (under, over) = quads(&bar, cell, 1., 0..1, STRIKE);
        assert!(under.is_empty());
        assert_eq!(over[1].edges, [18., 20., 20., 36.]);
        let hollow = paint(grid.cursor(Some(cursor(CellCursorShape::HollowBlock))));
        let (_, over) = quads(&hollow, cell, 1., 0..1, STRIKE);
        assert_eq!(over[1].kind, Kind::Outline(1.));
    }

    #[test]
    fn only_rows_inside_the_clip_are_visible() {
        let grid = CellGrid::new(2, 100, vec![Cell::EMPTY; 200]).unwrap();
        let rect = Rect::new(0., -160., 100., 1600.);
        let clip = Rect::new(0., 0., 100., 40.);
        let paint = CellGridPaint::new(grid, rect, clip).unwrap();
        let cell = CellMetrics {
            width: 8.,
            height: 16.,
        };
        assert_eq!(visible_rows(&paint, cell), 10..13);
    }

    const CELL_17: CellMetrics = CellMetrics {
        width: 7.8,
        height: 17.,
    };

    /// Every quad of a grid at this scale.
    fn all_quads(grid: CellGrid, cell: CellMetrics, scale: f32) -> (Vec<Quad>, Vec<Quad>) {
        let rows = 0..grid.rows();
        quads(&paint(grid), cell, scale, rows, STRIKE)
    }

    fn filled(columns: u32, rows: u32, character: char) -> CellGrid {
        let cell = Cell::new(character, INK, Color::TRANSPARENT);
        CellGrid::new(columns, rows, vec![cell; (columns * rows) as usize]).unwrap()
    }

    #[test]
    fn box_and_block_characters_are_not_shaped_and_keep_their_columns() {
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let only = grid(&["┌──┐█▒╳"], family.clone());
        assert_eq!(prepare(&mut rows, &mut text, &only), [None]);
        assert_eq!(rows.shaped(), 0);
        assert_eq!(only.text(), "┌──┐█▒╳", "the semantic text is unchanged");

        let mixed = grid(&["ab│cd█e"], family);
        let key = prepare(&mut rows, &mut text, &mixed)[0].unwrap();
        assert_eq!(rows.segments(key).len(), 1, "no fallback face is needed");
        let xs = glyphs(&rows, key, 12.);
        let expected = [0., 12., 36., 48., 72.];
        assert_eq!(xs.len(), expected.len(), "{xs:?}");
        for (x, expected) in xs.iter().zip(expected) {
            assert!((x - expected).abs() <= COLUMN_TOLERANCE, "{xs:?}");
        }
    }

    #[test]
    fn full_blocks_tile_the_grid_exactly_at_fractional_scales() {
        for scale in [1f32, 1.25, 1.5, 2.] {
            for height in [17., 20.] {
                let cell = CellMetrics { height, ..CELL_17 };
                let (under, over) = all_quads(filled(5, 4, '█'), cell, scale);
                assert!(over.is_empty());
                assert_eq!(under.len(), 20);
                let edge = |origin: f32, cells: f32, size: f32| {
                    ((origin + cells * size) * scale).round() as i32
                };
                // The paint helper puts the grid at 10,20.
                for y in edge(20., 0., height)..edge(20., 4., height) {
                    for x in edge(10., 0., cell.width)..edge(10., 5., cell.width) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        let covering = under
                            .iter()
                            .filter(|q| {
                                px > q.edges[0]
                                    && px < q.edges[2]
                                    && py > q.edges[1]
                                    && py < q.edges[3]
                            })
                            .count();
                        assert_eq!(covering, 1, "{x},{y} at scale {scale}, rows {height}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_vertical_line_runs_unbroken_down_the_rows() {
        for scale in [1f32, 1.25, 1.5, 2.] {
            for (character, lines) in [('│', 1), ('┃', 1), ('║', 2)] {
                for height in [17., 20.] {
                    let cell = CellMetrics { height, ..CELL_17 };
                    let (under, _) = all_quads(filled(1, 6, character), cell, scale);
                    assert_eq!(under.len(), 6 * lines);
                    for line in 0..lines {
                        let parts: Vec<&Quad> = under.iter().skip(line).step_by(lines).collect();
                        for pair in parts.windows(2) {
                            assert_eq!(pair[0].edges[0], pair[1].edges[0]);
                            assert_eq!(pair[0].edges[2], pair[1].edges[2]);
                            assert_eq!(pair[0].edges[3], pair[1].edges[1], "no gap, no overlap");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_shape_takes_the_cell_colors_and_both_columns_of_a_wide_cell() {
        let red = Color::rgb(200, 0, 0);
        let blue = Color::rgb(0, 0, 200);
        let mut cells = vec![Cell::new('█', red, blue); 4];
        cells[0].flags = CellFlags::INVERSE;
        cells[1].flags = CellFlags::WIDE;
        let cursor = CellCursor {
            column: 3,
            row: 0,
            shape: CellCursorShape::Block,
            color: INK,
            text_color: Color::rgb(0, 1, 0),
        };
        let cell = CellMetrics {
            width: 8.,
            height: 17.,
        };
        let grid = CellGrid::new(4, 1, cells).unwrap().cursor(Some(cursor));
        let (under, _) = all_quads(grid, cell, 1.);
        // One background, the cursor, then the shapes over both.
        let drawn: Vec<([f32; 4], Color)> = under.iter().map(|q| (q.edges, q.color)).collect();
        assert_eq!(
            drawn,
            [
                ([10., 20., 18., 37.], red),
                ([18., 20., 42., 37.], blue),
                ([34., 20., 42., 37.], INK),
                ([10., 20., 18., 37.], blue),
                ([18., 20., 34., 37.], red),
                ([34., 20., 42., 37.], Color::rgb(0, 1, 0)),
            ]
        );
    }

    #[test]
    fn a_strikethrough_crosses_whole_cells_at_the_middle_of_lowercase() {
        let red = Color::rgb(200, 0, 0);
        let mut cells = vec![Cell::new('a', INK, Color::TRANSPARENT); 6];
        cells[0].flags = CellFlags::STRIKETHROUGH;
        cells[1] = Cell::EMPTY.flags(CellFlags::STRIKETHROUGH);
        cells[1].foreground = INK;
        // A wide cell strikes the column it covers, whatever that one holds.
        cells[3] = Cell::new('中', red, Color::TRANSPARENT)
            .flags(CellFlags::STRIKETHROUGH | CellFlags::WIDE);
        let cell = CellMetrics {
            width: 8.,
            height: 20.,
        };
        let grid = CellGrid::new(6, 1, cells).unwrap();
        // The baseline is 12 pixels down and lowercase reaches 8 above it.
        let (under, over) = all_quads(grid.clone(), cell, 1.);
        assert!(under.is_empty());
        let lines: Vec<([f32; 4], Color)> = over.iter().map(|q| (q.edges, q.color)).collect();
        assert_eq!(
            lines,
            [([10., 28., 26., 29.], INK), ([34., 28., 50., 29.], red),]
        );
        let (_, over) = all_quads(grid.clone(), cell, 2.);
        assert_eq!(over[0].edges, [20., 55., 52., 57.]);
        // The line stays visible on a block cursor.
        let cursor = CellCursor {
            column: 0,
            row: 0,
            shape: CellCursorShape::Block,
            color: INK,
            text_color: Color::rgb(0, 0, 0),
        };
        let (_, over) = all_quads(grid.cursor(Some(cursor)), cell, 1.);
        assert_eq!(over[0].color, Color::rgb(0, 0, 0));
    }

    #[test]
    fn the_strike_height_comes_from_the_grid_face() {
        let (mut text, family) = mono_text();
        let style = grid(&["x"], family).text_style();
        let strike = text.strike(&style);
        assert!(strike.rise > 3. && strike.rise < 8., "{strike:?}");
        let middle = strike.baseline - strike.rise;
        assert!(middle > 6. && middle < strike.baseline, "{strike:?}");
    }

    #[test]
    fn a_changed_shape_redraws_without_shaping_again() {
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let base = grid(&["ab─"], family.clone());
        prepare(&mut rows, &mut text, &base);
        let draw = |grid: CellGrid, scale, height| {
            all_quads(grid, CellMetrics { height, ..CELL_17 }, scale)
        };
        let before = draw(base.clone(), 1., 17.);
        let change = |edit: &dyn Fn(&mut Cell)| {
            let mut cells = base.cells().to_vec();
            edit(&mut cells[2]);
            CellGrid::new(3, 1, cells)
                .unwrap()
                .font_family(family.clone())
                .font_size(20.)
        };
        for (name, next) in [
            ("character", change(&|cell| cell.character = '━')),
            (
                "color",
                change(&|cell| cell.foreground = Color::rgb(1, 2, 3)),
            ),
            (
                "flag",
                change(&|cell| cell.flags = CellFlags::STRIKETHROUGH),
            ),
        ] {
            assert_ne!(draw(next.clone(), 1., 17.), before, "{name}");
            prepare(&mut rows, &mut text, &next);
        }
        assert_eq!(rows.shaped(), 1, "the glyphs of the row did not change");
        assert_ne!(draw(base.clone(), 2., 17.), before, "scale");
        assert_ne!(draw(base, 1., 20.), before, "cell size");
    }

    /// Build a synthetic italic monospace face by flipping OS/2 fsSelection
    /// and head.macStyle italic bits on `mono_font()`.
    fn mono_italic_font() -> Vec<u8> {
        let mut bytes = mono_font();
        let table = |bytes: &[u8], tag: &[u8; 4]| -> (usize, usize) {
            let count = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
            let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            (0..count)
                .map(|i| 12 + 16 * i)
                .find(|record| &bytes[*record..*record + 4] == tag)
                .map(|record| (word(record + 8) as usize, word(record + 12) as usize))
                .expect("font table")
        };
        let (head, _) = table(&bytes, b"head");
        let mac_style = u16::from_be_bytes([bytes[head + 44], bytes[head + 45]]) | 0x0002;
        bytes[head + 44..head + 46].copy_from_slice(&mac_style.to_be_bytes());
        let (os2, _) = table(&bytes, b"OS/2");
        let fs_sel = (u16::from_be_bytes([bytes[os2 + 62], bytes[os2 + 63]]) & !0x0040) | 0x0001;
        bytes[os2 + 62..os2 + 64].copy_from_slice(&fs_sel.to_be_bytes());
        bytes
    }

    #[test]
    fn italic_cells_synthesize_italic_without_italic_face_and_use_real_italic_when_loaded() {
        use glyphon::cosmic_text::CacheKeyFlags;
        use glyphon::fontdb::Style as FontStyle;

        // Without an italic face: italic cells get FAKE_ITALIC and a distinct cache key.
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let plain = grid(&["abc"], family.clone());
        let plain_key = prepare(&mut rows, &mut text, &plain)[0].unwrap();
        assert_eq!(rows.shaped(), 1);
        for segment in rows.segments(plain_key) {
            for run in segment.buffer.layout_runs() {
                for glyph in run.glyphs {
                    assert!(!glyph.cache_key_flags.contains(CacheKeyFlags::FAKE_ITALIC));
                }
            }
        }

        let mut italic_cells = plain.cells().to_vec();
        italic_cells[1].flags = CellFlags::ITALIC;
        let italic_grid = CellGrid::new(3, 1, italic_cells)
            .unwrap()
            .font_family(family.clone())
            .font_size(20.);
        let italic_key = prepare(&mut rows, &mut text, &italic_grid)[0].unwrap();
        assert_ne!(plain_key, italic_key);
        assert_eq!(rows.shaped(), 2);
        let flags: Vec<bool> = rows
            .segments(italic_key)
            .iter()
            .flat_map(|s| s.buffer.layout_runs())
            .flat_map(|r| r.glyphs.iter())
            .map(|g| g.cache_key_flags.contains(CacheKeyFlags::FAKE_ITALIC))
            .collect();
        assert_eq!(flags, vec![false, true, false]);

        // With a real italic face loaded: resolve_styled selects Style::Italic
        // with no FAKE_ITALIC, while upright resolution stays unchanged.
        text.add_font(mono_italic_font());
        let (_, _, upright_style, upright_flags) =
            text.resolve_styled(&family, TextStyle::WEIGHT_REGULAR, false);
        assert_eq!(upright_style, FontStyle::Normal);
        assert!(upright_flags.is_empty());

        let (_, _, italic_style, italic_flags) =
            text.resolve_styled(&family, TextStyle::WEIGHT_REGULAR, true);
        assert_eq!(italic_style, FontStyle::Italic);
        assert!(italic_flags.is_empty());

        let mut rows2 = Rows::default();
        let real_key = prepare(&mut rows2, &mut text, &italic_grid)[0].unwrap();
        let font_ids: Vec<_> = rows2
            .segments(real_key)
            .iter()
            .flat_map(|s| s.buffer.layout_runs())
            .flat_map(|r| r.glyphs.iter())
            .map(|g| (g.font_id, g.cache_key_flags))
            .collect();
        assert_eq!(font_ids.len(), 3);
        // Middle cell ('b') used the distinct italic face without FAKE_ITALIC.
        assert_ne!(font_ids[1].0, font_ids[0].0);
        assert_eq!(font_ids[0].0, font_ids[2].0);
        assert!(font_ids.iter().all(|(_, flags)| flags.is_empty()));
    }

    #[test]
    fn toggling_ligatures_uses_distinct_row_cache_entries_and_shapes_cleanly() {
        let (mut text, family) = mono_text();
        let mut rows = Rows::default();
        let with_lig = grid(&["-> != ==="], family.clone()).ligatures(true);
        let without_lig = with_lig.clone().ligatures(false);

        let k1 = prepare(&mut rows, &mut text, &with_lig)[0].unwrap();
        assert_eq!(rows.shaped(), 1);
        let k2 = prepare(&mut rows, &mut text, &without_lig)[0].unwrap();
        assert_ne!(k1, k2, "ligatures toggle must bust row cache");
        assert_eq!(rows.shaped(), 2);

        // Repeated prepare hits cache for both settings.
        assert_eq!(prepare(&mut rows, &mut text, &with_lig)[0], Some(k1));
        assert_eq!(prepare(&mut rows, &mut text, &without_lig)[0], Some(k2));
        assert_eq!(rows.shaped(), 2);
    }
}

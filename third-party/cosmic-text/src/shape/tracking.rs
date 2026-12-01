// SPDX-License-Identifier: MIT OR Apache-2.0

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

use core::ops::Range;

use super::{grapheme_starts, group_tracked_glyphs, ShapeLine, VisualLine, Wrap};

pub(super) struct Tracking {
    pub(super) spacing: f32,
    spans: Vec<Vec<Word>>,
}

struct Word {
    groups: Vec<Segment>,
    glyphs: Vec<TrackedGlyph>,
}

#[derive(Clone, Default)]
pub(super) struct TrackedGlyph {
    pub(super) unit: Option<usize>,
    pub(super) logical: Range<usize>,
}

#[derive(Clone, Copy)]
struct Segment {
    span: usize,
    start: (usize, usize),
    end: (usize, usize),
    advance: f32,
    unit: Option<usize>,
    blank: bool,
}

#[derive(Clone, Copy, Default)]
struct Measure {
    width: f32,
    last_unit: Option<usize>,
}

impl Measure {
    fn append(&mut self, segment: Segment, spacing: f32) {
        if let Some(unit) = segment.unit {
            if self.last_unit.is_some_and(|last| last != unit) {
                self.width += spacing;
            }
            self.last_unit = Some(unit);
        }
        self.width += segment.advance;
    }
}

#[derive(Default)]
struct Line {
    segments: Vec<Segment>,
    measure: Measure,
}

impl Line {
    fn push(&mut self, segment: Segment, spacing: f32) {
        self.measure.append(segment, spacing);
        self.segments.push(segment);
    }

    fn finish(&mut self, output: &mut Vec<VisualLine>, spacing: f32, trim: bool) {
        if trim {
            while self.segments.last().is_some_and(|segment| segment.blank) {
                self.segments.pop();
            }
        }
        if !self.segments.is_empty() {
            let mut row = VisualLine::default();
            let mut measure = Measure::default();
            let mut last_blank = None;
            for segment in self.segments.drain(..) {
                measure.append(segment, spacing);
                let blank = (segment.span, segment.start.0);
                if segment.blank && last_blank != Some(blank) {
                    row.spaces += 1;
                    last_blank = Some(blank);
                }
                // Keep each span in its stored glyph order for the existing bidi
                // reorder and placement pass, even if fitting walked it backwards.
                if let Some(&(span, _, _)) = row.ranges.last() {
                    if span == segment.span {
                        let previous = row.ranges.last_mut().expect("span range");
                        previous.1 = previous.1.min(segment.start);
                        previous.2 = previous.2.max(segment.end);
                        continue;
                    }
                }
                row.ranges.push((segment.span, segment.start, segment.end));
            }
            row.w = measure.width;
            output.push(row);
        }
        self.measure = Measure::default();
    }
}

impl Tracking {
    pub(super) fn new(
        shape: &ShapeLine,
        text: &str,
        font_size: f32,
        match_mono_width: Option<f32>,
        spacing: f32,
    ) -> Option<Self> {
        if spacing == 0. || !spacing.is_finite() {
            return None;
        }
        let edges = grapheme_starts(text);
        let mut next_unit = 0;
        let mut smallest_advance = f32::INFINITY;
        let mut spans = Vec::with_capacity(shape.spans.len());
        for (span_index, span) in shape.spans.iter().enumerate() {
            let mut words = Vec::with_capacity(span.words.len());
            for (word_index, word) in span.words.iter().enumerate() {
                let mut cursive_unit = None;
                let mut glyphs = vec![TrackedGlyph::default(); word.glyphs.len()];
                let mut groups = Vec::new();
                for group in group_tracked_glyphs(text, &edges, &word.glyphs) {
                    let mut advance = 0.;
                    for glyph in &word.glyphs[group.glyphs.clone()] {
                        let width =
                            glyph.layout_font_size(font_size, match_mono_width) * glyph.x_advance;
                        advance += width;
                        if width > 0. {
                            smallest_advance = smallest_advance.min(width);
                        }
                    }
                    // Invisible controls are still positioned for byte mapping.
                    // Their zero advance does not create an extra spacing unit.
                    let unit = if advance > 0. {
                        let id = cursive_unit.unwrap_or_else(|| {
                            let id = next_unit;
                            next_unit += 1;
                            id
                        });
                        if group.cursive {
                            cursive_unit = Some(id);
                        }
                        Some(id)
                    } else {
                        None
                    };
                    glyphs[group.glyphs.clone()].fill(TrackedGlyph {
                        unit,
                        logical: group.logical,
                    });
                    let end = if group.glyphs.end == word.glyphs.len() {
                        (word_index + 1, 0)
                    } else {
                        (word_index, group.glyphs.end)
                    };
                    groups.push(Segment {
                        span: span_index,
                        start: (word_index, group.glyphs.start),
                        end,
                        advance,
                        unit,
                        blank: word.blank,
                    });
                }
                words.push(Word { groups, glyphs });
            }
            spans.push(words);
        }
        // The hitbox receiving the gap must remain nonnegative, even with a
        // caller-provided negative spacing much larger than a glyph advance.
        let spacing = spacing.max(-smallest_advance);
        Some(Self { spacing, spans })
    }

    pub(super) fn glyph(&self, span: usize, word: usize, glyph: usize) -> &TrackedGlyph {
        &self.spans[span][word].glyphs[glyph]
    }

    pub(super) fn fit(
        &self,
        shape: &ShapeLine,
        width: f32,
        wrap: Wrap,
        output: &mut Vec<VisualLine>,
    ) {
        let mut line = Line::default();
        for (span, words) in self.spans.iter().enumerate() {
            let reverse = shape.rtl != shape.spans[span].level.is_rtl();
            for ordinal in 0..words.len() {
                let word = &words[ordered(ordinal, words.len(), reverse)];
                let segments = (0..word.groups.len())
                    .map(|index| word.groups[ordered(index, word.groups.len(), reverse)]);
                let mut with_word = line.measure;
                let mut standalone = Measure::default();
                for segment in segments.clone() {
                    with_word.append(segment, self.spacing);
                    standalone.append(segment, self.spacing);
                }
                let blank = segments.clone().next().is_some_and(|segment| segment.blank);
                if wrap == Wrap::None
                    || (wrap != Wrap::Glyph
                        && (with_word.width <= width || (blank && line.measure.width <= width)))
                {
                    for segment in segments {
                        line.push(segment, self.spacing);
                    }
                    continue;
                }
                let by_group =
                    wrap == Wrap::Glyph || (wrap == Wrap::WordOrGlyph && standalone.width > width);
                if wrap != Wrap::Glyph {
                    line.finish(output, self.spacing, true);
                    if blank {
                        continue;
                    }
                }
                for segment in segments {
                    let mut candidate = line.measure;
                    candidate.append(segment, self.spacing);
                    if by_group
                        && candidate.width > width
                        && line.measure.last_unit.is_some()
                        && (!segment.blank || line.measure.width > width)
                    {
                        line.finish(output, self.spacing, true);
                        if segment.blank {
                            continue;
                        }
                    }
                    line.push(segment, self.spacing);
                }
            }
        }
        line.finish(output, self.spacing, false);
    }
}

fn ordered(index: usize, length: usize, reverse: bool) -> usize {
    if reverse {
        length - index - 1
    } else {
        index
    }
}

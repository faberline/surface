//! Pure, platform-free scrollbar geometry and paint specifications.
use std::collections::BTreeMap;

use crate::{scroll_extent, ComputedDom, MicroDom, NodeId, Rect};

/// Sizing and paging constants for painted scrollbars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarMetrics {
    pub thickness: f32,
    pub min_thumb: f32,
    pub page_fraction: f32,
}

impl Default for ScrollbarMetrics {
    fn default() -> Self {
        Self {
            thickness: 10.0,
            min_thumb: 24.0,
            page_fraction: 0.9,
        }
    }
}

/// Geometry and scroll range for one scrollbar axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub track: Rect,
    pub thumb: Rect,
    pub max_offset: f32,
    pub offset: f32,
    /// Viewport length along this axis in logical pixels.
    pub viewport: f32,
}

/// Computed vertical and horizontal bars for an overflowing scroll container.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarLayout {
    pub vertical: Option<Bar>,
    pub horizontal: Option<Bar>,
}

/// Visual interaction state of a scrollbar thumb.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollbarThumbState {
    #[default]
    Idle,
    Hover,
    Drag,
}

/// Per-scroller paint parameters supplied to [`crate::DisplayList::compile_with_scrollbars`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollbarPaintEntry {
    pub alpha: u8,
    pub thumb_state: ScrollbarThumbState,
}

/// Scrollbar paint instructions for a single compiled frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollbarPaint {
    pub metrics: ScrollbarMetrics,
    pub bars: BTreeMap<NodeId, ScrollbarPaintEntry>,
}

/// Threshold in pixels above which an axis counts as overflowing.
const OVERFLOW_EPSILON: f32 = 0.5;

/// Compute vertical and horizontal scrollbar geometry for `id`, or `None` when
/// the node does not clip or its content fits on both axes.
pub fn scrollbar_layout(
    dom: &MicroDom,
    computed: &ComputedDom,
    id: NodeId,
    metrics: ScrollbarMetrics,
) -> Option<ScrollbarLayout> {
    if !metrics.thickness.is_finite()
        || metrics.thickness <= 0.
        || !metrics.min_thumb.is_finite()
        || metrics.min_thumb < 0.
    {
        return None;
    }
    let node = dom.get(id).ok()?;
    let style = node.style();
    if !style.clip {
        return None;
    }
    let own = computed.nodes.get(id.index())?.bounds;
    let viewport = own.inset(style.border_width.max(0.));
    if viewport.width <= 0. || viewport.height <= 0. {
        return None;
    }
    let (extent_w, extent_h) = scroll_extent(dom, computed, id)?;
    let max_x = (extent_w - own.width).max(0.);
    let max_y = (extent_h - own.height).max(0.);
    let has_v = max_y > OVERFLOW_EPSILON;
    let has_h = max_x > OVERFLOW_EPSILON;
    if !has_v && !has_h {
        return None;
    }

    let vertical = if has_v {
        let thickness = metrics.thickness.min(viewport.width);
        let track_len = if has_h {
            (viewport.height - metrics.thickness).max(0.)
        } else {
            viewport.height
        };
        if thickness > 0. && track_len > 0. {
            let min_thumb = metrics.min_thumb.min(track_len);
            let thumb_len = (track_len * own.height / extent_h).clamp(min_thumb, track_len);
            let offset = style.scroll_y.clamp(0., max_y);
            let thumb_pos = if max_y > 0. && track_len > thumb_len {
                (offset / max_y) * (track_len - thumb_len)
            } else {
                0.
            };
            let x = viewport.x + viewport.width - thickness;
            let y = viewport.y;
            Some(Bar {
                track: Rect::new(x, y, thickness, track_len),
                thumb: Rect::new(x, y + thumb_pos, thickness, thumb_len),
                max_offset: max_y,
                offset,
                viewport: own.height,
            })
        } else {
            None
        }
    } else {
        None
    };

    let horizontal = if has_h {
        let thickness = metrics.thickness.min(viewport.height);
        let track_len = if has_v {
            (viewport.width - metrics.thickness).max(0.)
        } else {
            viewport.width
        };
        if thickness > 0. && track_len > 0. {
            let min_thumb = metrics.min_thumb.min(track_len);
            let thumb_len = (track_len * own.width / extent_w).clamp(min_thumb, track_len);
            let offset = style.scroll_x.clamp(0., max_x);
            let thumb_pos = if max_x > 0. && track_len > thumb_len {
                (offset / max_x) * (track_len - thumb_len)
            } else {
                0.
            };
            let x = viewport.x;
            let y = viewport.y + viewport.height - thickness;
            Some(Bar {
                track: Rect::new(x, y, track_len, thickness),
                thumb: Rect::new(x + thumb_pos, y, thumb_len, thickness),
                max_offset: max_x,
                offset,
                viewport: own.width,
            })
        } else {
            None
        }
    } else {
        None
    };

    if vertical.is_none() && horizontal.is_none() {
        None
    } else {
        Some(ScrollbarLayout {
            vertical,
            horizontal,
        })
    }
}

/// Target scroll offset after clicking the track above/left (`toward_end == false`)
/// or below/right (`toward_end == true`) of the thumb.
pub fn page_offset(bar: Bar, toward_end: bool, metrics: ScrollbarMetrics) -> f32 {
    let max_offset = bar.max_offset.max(0.);
    if !bar.offset.is_finite() || !bar.viewport.is_finite() || !metrics.page_fraction.is_finite() {
        return bar.offset.clamp(0., max_offset);
    }
    let step = (bar.viewport.max(0.) * metrics.page_fraction.clamp(0., 1.)).max(0.);
    let next = if toward_end {
        bar.offset + step
    } else {
        bar.offset - step
    };
    next.clamp(0., max_offset)
}

/// Target scroll offset during a thumb drag from `start_pointer` to `pointer`.
/// Returns `start_offset` (clamped) when `track_len <= thumb_len`.
pub fn drag_offset(
    start_offset: f32,
    start_pointer: f32,
    pointer: f32,
    track_len: f32,
    thumb_len: f32,
    max_offset: f32,
) -> f32 {
    let max_offset = max_offset.max(0.);
    let travel = track_len - thumb_len;
    if !travel.is_finite()
        || travel <= 0.
        || !start_offset.is_finite()
        || !start_pointer.is_finite()
        || !pointer.is_finite()
        || !max_offset.is_finite()
    {
        return start_offset.clamp(0., max_offset);
    }
    (start_offset + (pointer - start_pointer) * max_offset / travel).clamp(0., max_offset)
}

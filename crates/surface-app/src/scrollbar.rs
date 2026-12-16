//! Runtime scrollbar visibility, pointer routing, thumb drag, track paging, and timed fade.
use std::collections::BTreeMap;

use surface::{
    drag_offset, page_offset, scrollbar_layout, Bar, ComputedDom, MicroDom, NodeId, Position,
    ScrollbarMetrics, ScrollbarPaint, ScrollbarPaintEntry, ScrollbarThumbState,
};

use crate::{AppError, Application, Runtime};

const HOLD_MS: f64 = 1000.0;
const FADE_MS: f64 = 200.0;

/// Global scrollbar visibility mode on [`Runtime`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollbarVisibility {
    /// Hidden until activity (wheel, track click, drag, or track hover), then fades out.
    #[default]
    Auto,
    /// Always paint every overflowing scroll container's scrollbar at full alpha.
    Always,
    /// Paint no scrollbars and ignore scrollbar pointer input.
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HoveredBar {
    id: String,
    axis: Axis,
    on_thumb: bool,
}

#[derive(Clone, Debug)]
struct Drag {
    id: String,
    axis: Axis,
    start_pointer: f32,
    start_offset: f32,
    track_len: f32,
    thumb_len: f32,
    max_offset: f32,
}

#[derive(Clone, Copy, Debug)]
struct TrackActivity {
    last_activity_ms: Option<f64>,
}

struct ScrollbarHit {
    id: NodeId,
    stable_id: String,
    axis: Axis,
    bar: Bar,
    on_thumb: bool,
}

#[derive(Default)]
pub(crate) struct State {
    visibility: ScrollbarVisibility,
    metrics: ScrollbarMetrics,
    activity: BTreeMap<String, TrackActivity>,
    hovered: Option<HoveredBar>,
    drag: Option<Drag>,
    animating: bool,
}

impl State {
    pub(crate) fn needs_frame(&self) -> bool {
        self.visibility == ScrollbarVisibility::Auto && self.animating
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }
}

impl<A: Application> Runtime<A> {
    /// Configure whether scrollbars auto-hide, always show, or never show.
    pub fn set_scrollbar_visibility(&mut self, visibility: ScrollbarVisibility) {
        self.scrollbars.visibility = visibility;
        if visibility == ScrollbarVisibility::Never {
            self.scrollbars.drag = None;
            self.scrollbars.hovered = None;
            self.scrollbars.animating = false;
        } else if visibility == ScrollbarVisibility::Always {
            self.scrollbars.animating = false;
        }
    }

    /// Current global scrollbar visibility policy.
    pub fn scrollbar_visibility(&self) -> ScrollbarVisibility {
        self.scrollbars.visibility
    }

    pub(crate) fn note_scrollbar_activity_node(&mut self, id: NodeId) {
        if let Some(key) = self.stable(id) {
            self.note_scrollbar_activity(&key);
        }
    }

    pub(crate) fn note_scrollbar_activity(&mut self, stable_id: &str) {
        if self.scrollbars.visibility == ScrollbarVisibility::Never {
            return;
        }
        let now = self.input_time_ms();
        if let Some(entry) = self.scrollbars.activity.get_mut(stable_id) {
            entry.last_activity_ms = now;
        } else {
            self.scrollbars.activity.insert(
                stable_id.to_owned(),
                TrackActivity {
                    last_activity_ms: now,
                },
            );
        }
        if self.scrollbars.visibility == ScrollbarVisibility::Auto && now.is_some() {
            self.scrollbars.animating = true;
        }
    }

    pub(crate) fn reconcile_scrollbars(&mut self) {
        if let Some(drag) = &self.scrollbars.drag {
            if self.dom.by_id(&drag.id).is_none() {
                self.scrollbars.drag = None;
            }
        }
        if let Some(hovered) = &self.scrollbars.hovered {
            if self.dom.by_id(&hovered.id).is_none() {
                self.scrollbars.hovered = None;
            }
        }
    }

    /// Hit-test a scrollbar track at `(x, y)` respecting paint order, fixed layers, and modal scope.
    fn scrollbar_hit(&self, x: f32, y: f32) -> Option<ScrollbarHit> {
        if self.scrollbars.visibility == ScrollbarVisibility::Never
            || !x.is_finite()
            || !y.is_finite()
        {
            return None;
        }
        let computed = self.computed.as_ref()?;
        // Find the topmost painted node at `(x, y)` (excluding non-interactive visual overlays).
        let top = computed.paint_order.iter().rev().copied().find(|&id| {
            if self
                .bindings
                .get(&id)
                .is_some_and(|binding| binding.visual_overlay)
            {
                return false;
            }
            let g = &computed.nodes[id.index()];
            g.bounds.intersect(g.clip).contains(x, y)
        })?;
        // Walk from `top` up to the root, stopping after crossing a `Position::Fixed` layer so a
        // fixed dialog painted above a scroller blocks that scroller even if it is a DOM descendant.
        let mut current = Some(top);
        while let Some(id) = current {
            let Ok(node) = self.dom.get(id) else {
                break;
            };
            if self.in_scope(id) && node.style().clip {
                if let Some(stable_id) = node.stable_id() {
                    if let Some(layout) =
                        scrollbar_layout(&self.dom, computed, id, self.scrollbars.metrics)
                    {
                        if let Some(bar) = layout.vertical.filter(|b| b.track.contains(x, y)) {
                            return Some(ScrollbarHit {
                                id,
                                stable_id: stable_id.to_owned(),
                                axis: Axis::Vertical,
                                bar,
                                on_thumb: bar.thumb.contains(x, y),
                            });
                        }
                        if let Some(bar) = layout.horizontal.filter(|b| b.track.contains(x, y)) {
                            return Some(ScrollbarHit {
                                id,
                                stable_id: stable_id.to_owned(),
                                axis: Axis::Horizontal,
                                bar,
                                on_thumb: bar.thumb.contains(x, y),
                            });
                        }
                    }
                }
            }
            if node.style().position == Position::Fixed {
                break;
            }
            current = node.parent();
        }
        None
    }

    pub(crate) fn scrollbar_pointer_down(&mut self, x: f32, y: f32) -> Result<bool, AppError> {
        let Some(hit) = self.scrollbar_hit(x, y) else {
            return Ok(false);
        };
        if hit.on_thumb {
            let (start_pointer, track_len, thumb_len) = match hit.axis {
                Axis::Vertical => (y, hit.bar.track.height, hit.bar.thumb.height),
                Axis::Horizontal => (x, hit.bar.track.width, hit.bar.thumb.width),
            };
            self.note_scrollbar_activity(&hit.stable_id);
            self.scrollbars.hovered = Some(HoveredBar {
                id: hit.stable_id.clone(),
                axis: hit.axis,
                on_thumb: true,
            });
            self.scrollbars.drag = Some(Drag {
                id: hit.stable_id,
                axis: hit.axis,
                start_pointer,
                start_offset: hit.bar.offset,
                track_len,
                thumb_len,
                max_offset: hit.bar.max_offset,
            });
            return Ok(true);
        }

        // Track click outside thumb: page one viewport fraction toward the pointer.
        let toward_end = match hit.axis {
            Axis::Vertical => y > hit.bar.thumb.y,
            Axis::Horizontal => x > hit.bar.thumb.x,
        };
        let next = page_offset(hit.bar, toward_end, self.scrollbars.metrics);
        let style = self.dom.get(hit.id)?.style();
        let next_pair = match hit.axis {
            Axis::Vertical => (style.scroll_x, next),
            Axis::Horizontal => (next, style.scroll_y),
        };
        self.save_scroll_offsets(hit.id, next_pair)?;
        self.note_scrollbar_activity(&hit.stable_id);
        self.computed = None;
        self.ime_area = None;
        Ok(true)
    }

    pub(crate) fn update_scrollbar_hover(&mut self, x: f32, y: f32) -> bool {
        let next_hover = self.scrollbar_hit(x, y).map(|hit| HoveredBar {
            id: hit.stable_id,
            axis: hit.axis,
            on_thumb: hit.on_thumb,
        });
        if next_hover != self.scrollbars.hovered {
            let old = std::mem::replace(&mut self.scrollbars.hovered, next_hover);
            if let Some(old) = old {
                if self.scrollbars.hovered.as_ref().map(|h| h.id.as_str()) != Some(old.id.as_str())
                {
                    self.note_scrollbar_activity(&old.id);
                }
            }
            if let Some(new_id) = self.scrollbars.hovered.as_ref().map(|h| h.id.clone()) {
                self.note_scrollbar_activity(&new_id);
            }
            true
        } else {
            false
        }
    }

    pub(crate) fn scrollbar_drag_move(&mut self, x: f32, y: f32) -> Result<Option<bool>, AppError> {
        let Some(drag) = self.scrollbars.drag.clone() else {
            return Ok(None);
        };
        let Some(id) = self.dom.by_id(&drag.id) else {
            self.scrollbars.drag = None;
            return Ok(Some(false));
        };
        let pointer = match drag.axis {
            Axis::Vertical => y,
            Axis::Horizontal => x,
        };
        let next = drag_offset(
            drag.start_offset,
            drag.start_pointer,
            pointer,
            drag.track_len,
            drag.thumb_len,
            drag.max_offset,
        );
        let current = self.scroll.get(&drag.id).copied().unwrap_or_else(|| {
            let s = self.dom.get(id).expect("valid drag scroller").style();
            (s.scroll_x, s.scroll_y)
        });
        let next_pair = match drag.axis {
            Axis::Vertical => (current.0, next),
            Axis::Horizontal => (next, current.1),
        };
        self.save_scroll_offsets(id, next_pair)?;
        self.note_scrollbar_activity(&drag.id);
        self.computed = None;
        self.ime_area = None;
        Ok(Some(true))
    }

    pub(crate) fn end_scrollbar_drag(&mut self) -> bool {
        let Some(drag) = self.scrollbars.drag.take() else {
            return false;
        };
        self.note_scrollbar_activity(&drag.id);
        true
    }

    pub(crate) fn scrollbar_pointer_leave(&mut self) -> bool {
        // PointerLeave does NOT end an active drag.
        let Some(old) = self.scrollbars.hovered.take() else {
            return false;
        };
        self.note_scrollbar_activity(&old.id);
        true
    }

    pub(crate) fn scrollbar_paint(
        &mut self,
        dom: &MicroDom,
        computed: &ComputedDom,
    ) -> ScrollbarPaint {
        let mut paint = ScrollbarPaint {
            metrics: self.scrollbars.metrics,
            bars: BTreeMap::new(),
        };
        match self.scrollbars.visibility {
            ScrollbarVisibility::Never => {
                self.scrollbars.animating = false;
                paint
            }
            ScrollbarVisibility::Always => {
                self.scrollbars.animating = false;
                for (id, node) in dom.iter() {
                    if !node.style().clip {
                        continue;
                    }
                    let Some(key) = node.stable_id() else {
                        continue;
                    };
                    let thumb_state = self.thumb_state_for(key);
                    paint.bars.insert(
                        id,
                        ScrollbarPaintEntry {
                            alpha: 255,
                            thumb_state,
                        },
                    );
                }
                paint
            }
            ScrollbarVisibility::Auto => {
                if self.scrollbars.activity.is_empty()
                    && self.scrollbars.hovered.is_none()
                    && self.scrollbars.drag.is_none()
                {
                    self.scrollbars.animating = false;
                    return paint;
                }
                let now = self.input_time_ms();
                let reduced = self.reduced_motion();
                let metrics = self.scrollbars.metrics;
                let mut animating = false;
                let mut expired = Vec::new();

                for (key, track) in &self.scrollbars.activity {
                    let Some(id) = dom.by_id(key) else {
                        expired.push(key.clone());
                        continue;
                    };
                    if scrollbar_layout(dom, computed, id, metrics).is_none() {
                        continue;
                    }
                    let dragged = self
                        .scrollbars
                        .drag
                        .as_ref()
                        .is_some_and(|drag| drag.id == *key);
                    let hovered = self
                        .scrollbars
                        .hovered
                        .as_ref()
                        .is_some_and(|hover| hover.id == *key);
                    let thumb_state = self.thumb_state_for(key);

                    if dragged || hovered {
                        paint.bars.insert(
                            id,
                            ScrollbarPaintEntry {
                                alpha: 255,
                                thumb_state,
                            },
                        );
                        continue;
                    }

                    let (alpha, needs_more) = match (track.last_activity_ms, now) {
                        (None, _) | (_, None) => (255, false),
                        (Some(start), Some(now)) => {
                            let elapsed = (now - start).max(0.0);
                            if reduced {
                                if elapsed < HOLD_MS {
                                    (255, true)
                                } else {
                                    (0, false)
                                }
                            } else if elapsed < HOLD_MS {
                                (255, true)
                            } else if elapsed < HOLD_MS + FADE_MS {
                                let frac: f64 = 1.0 - (elapsed - HOLD_MS) / FADE_MS;
                                ((frac * 255.0).round().clamp(0.0, 255.0) as u8, true)
                            } else {
                                (0, false)
                            }
                        }
                    };
                    if alpha > 0 {
                        paint
                            .bars
                            .insert(id, ScrollbarPaintEntry { alpha, thumb_state });
                        animating |= needs_more;
                    } else {
                        expired.push(key.clone());
                    }
                }

                // Ensure a currently hovered or dragged scroller always paints even if not in `activity`.
                for key in [
                    self.scrollbars.hovered.as_ref().map(|h| h.id.as_str()),
                    self.scrollbars.drag.as_ref().map(|d| d.id.as_str()),
                ]
                .into_iter()
                .flatten()
                {
                    if let Some(id) = dom.by_id(key) {
                        paint.bars.entry(id).or_insert(ScrollbarPaintEntry {
                            alpha: 255,
                            thumb_state: self.thumb_state_for(key),
                        });
                    }
                }

                for key in expired {
                    self.scrollbars.activity.remove(&key);
                }
                self.scrollbars.animating = animating;
                paint
            }
        }
    }

    fn thumb_state_for(&self, key: &str) -> ScrollbarThumbState {
        if self
            .scrollbars
            .drag
            .as_ref()
            .is_some_and(|drag| drag.id == key)
        {
            ScrollbarThumbState::Drag
        } else if self
            .scrollbars
            .hovered
            .as_ref()
            .is_some_and(|hover| hover.id == key && hover.on_thumb)
        {
            ScrollbarThumbState::Hover
        } else {
            ScrollbarThumbState::Idle
        }
    }
}

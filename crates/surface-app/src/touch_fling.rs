//! Momentum after a touch pan and the overscroll stretch at each end.
//! See `docs/scrolling.md`.

use crate::{
    captured_drag::Axis,
    frame_paint,
    touch_scroll::{Owner, Phase, Target, TouchScroll},
    AppError, Application, Runtime,
};
use std::ops::Range;
use surface::{ComputedDom, PaintGroupEffect, PaintTransform};

const MIN_START: f32 = 50.;
const MAX_SPEED: f32 = 8_000.;
const STOP_SPEED: f32 = 20.;
/// Time constant of the velocity decay, in seconds.
const TAU: f32 = 0.35;
const MAX_STRETCH: f32 = 0.15;
const PULL_GAIN: f32 = 0.5;
const IMPACT_GAIN: f32 = 0.00004;
const SETTLE_MS: f64 = 300.;

enum Kind {
    Scroll {
        target: Target,
        axis: Axis,
    },
    Multiline {
        key: String,
        presented: (f32, bool),
        parent: Option<Target>,
    },
}

/// A running fling. `velocity` is in offset px/s.
pub(crate) struct Fling {
    kind: Kind,
    velocity: f32,
    last_ms: f64,
}

enum Phase2 {
    Held(f32),
    Settling { from: f32, since: f64 },
}

/// The stretch of one scroll region.
pub(crate) struct Overscroll {
    key: String,
    axis: Axis,
    at_end: bool,
    state: Phase2,
}

impl Overscroll {
    fn strength(&self, now: Option<f64>) -> f32 {
        match self.state {
            Phase2::Held(amount) => amount,
            Phase2::Settling { from, since } => {
                let progress = now.map_or(1., |now| (now - since) / SETTLE_MS);
                if progress >= 1. {
                    0.
                } else {
                    let left = (1. - progress.max(0.)) as f32;
                    from * left * left
                }
            }
        }
    }
}

impl<A: Application> Runtime<A> {
    pub(crate) fn touch_motion_needs_frame(&self) -> bool {
        self.touch_fling.is_some()
            || (!self.reduced_motion()
                && self
                    .overscroll
                    .as_ref()
                    .is_some_and(|o| matches!(o.state, Phase2::Settling { .. })))
    }

    pub(crate) fn stop_touch_motion(&mut self) {
        self.touch_fling = None;
        self.overscroll = None;
    }

    /// The finger went `excess` px past an end (positive: past the far end).
    pub(crate) fn overscroll_pull(&mut self, key: &str, axis: Axis, excess: f32) {
        if self.reduced_motion() || excess == 0. || !excess.is_finite() {
            self.overscroll = None;
            return;
        }
        let Some(metrics) = self.scroll_metrics(key) else {
            return;
        };
        let viewport = axis.value(metrics.viewport).max(1.);
        let amount = (PULL_GAIN * excess.abs() / viewport).min(MAX_STRETCH);
        self.overscroll = Some(Overscroll {
            key: key.to_owned(),
            axis,
            at_end: excess > 0.,
            state: Phase2::Held(amount),
        });
    }

    fn overscroll_impact(&mut self, key: &str, axis: Axis, at_end: bool, speed: f32) {
        let Some(now) = self.input_time_ms() else {
            return;
        };
        if self.reduced_motion() {
            return;
        }
        let peak = (speed.abs() * IMPACT_GAIN).min(MAX_STRETCH);
        if peak > 0. {
            self.overscroll = Some(Overscroll {
                key: key.to_owned(),
                axis,
                at_end,
                state: Phase2::Settling {
                    from: peak,
                    since: now,
                },
            });
        }
    }

    /// Start the fling or the settle after the finger lifts.
    pub(crate) fn release_touch_scroll(&mut self, scroll: &mut TouchScroll) {
        let now = self.input_time_ms();
        if let Some(over) = &mut self.overscroll {
            if let Phase2::Held(amount) = over.state {
                match now {
                    Some(since) => {
                        over.state = Phase2::Settling {
                            from: amount,
                            since,
                        }
                    }
                    None => self.overscroll = None,
                }
            }
        }
        let Phase::Panning(axis) = scroll.phase else {
            return;
        };
        let Some(now) = now else {
            return;
        };
        let velocity = (-scroll.speed).clamp(-MAX_SPEED, MAX_SPEED);
        if !velocity.is_finite() || velocity.abs() < MIN_START {
            return;
        }
        if let Owner::Multiline(editor) = &scroll.owner {
            let (key, presented) = (editor.key.clone(), editor.presented);
            let parent = scroll
                .vertical
                .clone()
                .filter(|_| self.valid_vertical_touch_owner(scroll));
            self.touch_fling = Some(Fling {
                kind: Kind::Multiline {
                    key,
                    presented,
                    parent,
                },
                velocity,
                last_ms: now,
            });
            return;
        }
        let Some(target) = scroll.target(axis).cloned() else {
            return;
        };
        let at_start = target.presented <= 0. && velocity < 0.;
        let at_end = target.presented >= target.limit && velocity > 0.;
        if at_start || at_end {
            self.overscroll_impact(&target.key, axis, at_end, velocity);
            return;
        }
        self.touch_fling = Some(Fling {
            kind: Kind::Scroll { target, axis },
            velocity,
            last_ms: now,
        });
    }

    /// Move the fling to the clock of the last `set_time`. Run before layout.
    pub(crate) fn advance_touch_motion(&mut self) -> Result<(), AppError> {
        let now = self.input_time_ms();
        if let (Some(over), Some(now)) = (&self.overscroll, now) {
            if matches!(over.state, Phase2::Settling { .. }) && over.strength(Some(now)) <= 0. {
                self.overscroll = None;
            }
        }
        let (Some(now), Some(mut fling)) = (now, self.touch_fling.take()) else {
            return Ok(());
        };
        let dt = ((now - fling.last_ms) / 1_000.) as f32;
        if dt <= 0. {
            self.touch_fling = Some(fling);
            return Ok(());
        }
        let decay = (-dt / TAU).exp();
        let distance = fling.velocity * TAU * (1. - decay);
        fling.velocity *= decay;
        fling.last_ms = now;
        let keep = match &mut fling.kind {
            Kind::Scroll { target, axis } => {
                let axis = *axis;
                self.step_scroll(target, axis, distance, fling.velocity)?
            }
            Kind::Multiline {
                key,
                presented,
                parent,
            } => self.step_multiline(key, presented, parent, distance, fling.velocity)?,
        };
        if keep && fling.velocity.abs() >= STOP_SPEED {
            self.touch_fling = Some(fling);
        }
        Ok(())
    }

    fn step_scroll(
        &mut self,
        target: &mut Target,
        axis: Axis,
        distance: f32,
        velocity: f32,
    ) -> Result<bool, AppError> {
        let Some(id) = self.current_touch_scroll_owner(target) else {
            return Ok(false);
        };
        let style = self.dom.get(id)?.style();
        // Another writer owns the offset now. Its value wins.
        if axis.value((style.scroll_x, style.scroll_y)) != target.presented {
            return Ok(false);
        }
        let raw = target.presented + distance;
        let goal = raw.clamp(0., target.limit);
        self.set_touch_scroll_offset(target, axis, goal)?;
        if raw != goal {
            let key = target.key.clone();
            self.overscroll_impact(&key, axis, raw > goal, velocity);
            return Ok(false);
        }
        Ok(true)
    }

    fn step_multiline(
        &mut self,
        key: &str,
        presented: &mut (f32, bool),
        parent: &mut Option<Target>,
        distance: f32,
        velocity: f32,
    ) -> Result<bool, AppError> {
        let Some(id) = self.dom.by_id(key) else {
            return Ok(false);
        };
        if self.multiline_scroll_position(id) != Some(*presented) {
            return Ok(false);
        }
        let residual = self.scroll_multiline(id, distance);
        if let Some(position) = self.multiline_scroll_position(id) {
            if position != *presented {
                *presented = position;
                self.computed = None;
                self.ime_area = None;
            }
        }
        if residual == 0. {
            return Ok(true);
        }
        let Some(parent) = parent.as_mut() else {
            return Ok(false);
        };
        let Some(id) = self.current_touch_scroll_owner(parent) else {
            return Ok(false);
        };
        let style = self.dom.get(id)?.style();
        if style.scroll_y != parent.presented {
            return Ok(false);
        }
        let raw = parent.presented + residual;
        let goal = raw.clamp(0., parent.limit);
        self.set_touch_scroll_offset(parent, Axis::Vertical, goal)?;
        if raw != goal {
            let parent_key = parent.key.clone();
            self.overscroll_impact(&parent_key, Axis::Vertical, raw > goal, velocity);
            return Ok(false);
        }
        Ok(true)
    }

    pub(crate) fn extend_overscroll_group(
        &self,
        computed: &ComputedDom,
        groups: &mut Vec<(Range<usize>, PaintGroupEffect)>,
    ) {
        let Some(over) = self.overscroll.as_ref().filter(|_| !self.reduced_motion()) else {
            return;
        };
        let fraction = over.strength(self.input_time_ms());
        let Some(id) = self.dom.by_id(&over.key) else {
            return;
        };
        if fraction <= 0. || !fraction.is_finite() {
            return;
        }
        let Some(bounds) = computed.nodes.get(id.index()).map(|node| node.bounds) else {
            return;
        };
        let mut destination = bounds;
        match over.axis {
            Axis::Vertical => {
                let extra = bounds.height * fraction;
                destination.height += extra;
                if !over.at_end {
                    destination.y -= extra;
                }
            }
            Axis::Horizontal => {
                let extra = bounds.width * fraction;
                destination.width += extra;
                if !over.at_end {
                    destination.x -= extra;
                }
            }
        }
        let transform = PaintTransform {
            source: bounds,
            destination,
            clip: bounds,
            radius: 0.,
            opacity: 1.,
        };
        let Some(effect) = frame_paint::group_effect(computed.viewport, None, Some(transform))
        else {
            return;
        };
        let Some(range) = frame_paint::subtree_range(&self.dom, computed, id) else {
            return;
        };
        if groups
            .iter()
            .any(|(other, _)| range.start < other.end && other.start < range.end)
        {
            return;
        }
        groups.push((range, effect));
        groups.sort_unstable_by_key(|(range, _)| range.start);
    }
}

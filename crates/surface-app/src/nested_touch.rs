//! Per-contact arithmetic for an opt-in nested vertical touch route.
//!
//! This helper does not bind a view or change input routing. A route owner must
//! keep it for one contact and apply its returned offsets to both participants.

use crate::drag_motion::SLOP;

/// How reverse movement is shared between a sheet and its content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NestedTouchOrder {
    /// Expand the sheet before content on upward movement. On reversal,
    /// return content to its start before moving the sheet.
    #[default]
    ContentFirstOnReveal,
    /// Move the sheet first in either direction, then pass residual movement
    /// to content. Each update starts at the last presented positions.
    SheetFirst,
}

/// The starting positions and bounds for one contact, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NestedTouchBounds {
    pub scroll: f32,
    pub scroll_max: f32,
    pub sheet: f32,
    pub sheet_min: f32,
    pub sheet_max: f32,
}

/// A preview or final position. Positive velocity points down in pixels per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NestedTouchPosition {
    pub scroll: f32,
    pub sheet: f32,
    pub velocity_y: f32,
}

/// One contact's result. `Pending` keeps the original child tap eligible.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum NestedTouchResult {
    Pending,
    Preview(NestedTouchPosition),
    End(NestedTouchPosition),
    /// Roll back both previews to the initial positions.
    Cancel(NestedTouchPosition),
    /// Another axis won or this contact has already ended.
    Retired,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Pending,
    Vertical,
    Retired,
}

/// A single contact's nested movement and weighted release velocity.
///
/// Supply displacement from the original touch point, not incremental deltas.
/// Keep one value for the contact, including across view rebuilds. The caller
/// must validate its stable binding and scope before applying an output.
pub struct NestedTouchMotion {
    bounds: NestedTouchBounds,
    scroll_max: f32,
    phase: Phase,
    last_y: f32,
    last_ms: Option<f64>,
    velocity: f32,
    order: NestedTouchOrder,
    scroll: f32,
    sheet: f32,
}

impl NestedTouchMotion {
    /// Reject invalid geometry. A sheet at either end and a non-scrolling
    /// content region are valid.
    pub fn new(bounds: NestedTouchBounds, now_ms: Option<f64>) -> Option<Self> {
        Self::new_with_order(bounds, now_ms, NestedTouchOrder::default())
    }

    /// Create a contact using the requested movement order.
    pub fn new_with_order(
        bounds: NestedTouchBounds,
        now_ms: Option<f64>,
        order: NestedTouchOrder,
    ) -> Option<Self> {
        let values = [
            bounds.scroll,
            bounds.scroll_max,
            bounds.sheet,
            bounds.sheet_min,
            bounds.sheet_max,
        ];
        if values.iter().any(|v| !v.is_finite())
            || bounds.scroll_max < 0.
            || bounds.scroll < 0.
            || bounds.scroll > bounds.scroll_max
            || bounds.sheet_min > bounds.sheet_max
            || bounds.sheet < bounds.sheet_min
            || bounds.sheet > bounds.sheet_max
        {
            return None;
        }
        Some(Self {
            bounds,
            scroll_max: bounds.scroll_max,
            phase: Phase::Pending,
            last_y: 0.,
            last_ms: now_ms.filter(|v| v.is_finite()),
            velocity: 0.,
            order,
            scroll: bounds.scroll,
            sheet: bounds.sheet,
        })
    }

    // The viewport can change while the same contact expands a sheet.
    pub(crate) fn set_scroll_max(&mut self, max: f32) {
        if max.is_finite() && max >= 0. {
            self.scroll_max = max;
            self.scroll = self.scroll.min(max);
        }
    }

    pub(crate) fn scroll_max(&self) -> f32 {
        self.scroll_max
    }

    /// Update a contact. The release may be the first movement over the slop.
    pub fn update(
        &mut self,
        dx: f32,
        dy: f32,
        now_ms: Option<f64>,
        release: bool,
    ) -> NestedTouchResult {
        if self.phase == Phase::Retired {
            return NestedTouchResult::Retired;
        }
        if !dx.is_finite() || !dy.is_finite() {
            return self.cancel();
        }
        if self.phase == Phase::Pending {
            if dx.abs().max(dy.abs()) < SLOP {
                if release {
                    self.phase = Phase::Retired;
                }
                return NestedTouchResult::Pending;
            }
            if dx.abs() >= dy.abs() {
                self.phase = Phase::Retired;
                return NestedTouchResult::Retired;
            }
            self.phase = Phase::Vertical;
        }
        let step = dy - self.last_y;
        let now = now_ms.filter(|v| v.is_finite());
        if let Some(elapsed) = now.zip(self.last_ms).map(|(n, last)| n - last) {
            if elapsed > 100. {
                self.velocity = 0.;
            }
            if dy != self.last_y && (1. ..=100.).contains(&elapsed) {
                let v = ((f64::from(dy) - f64::from(self.last_y)) * 1000. / elapsed) as f32;
                if v.is_finite() {
                    self.velocity = 0.5 * self.velocity + 0.5 * v;
                }
            }
        }
        if dy != self.last_y {
            self.last_y = dy;
            self.last_ms = now;
        }
        let position = if self.order == NestedTouchOrder::SheetFirst {
            let sheet = (self.sheet - step).clamp(self.bounds.sheet_min, self.bounds.sheet_max);
            let consumed = sheet - self.sheet;
            self.scroll = (self.scroll - step - consumed).clamp(0., self.scroll_max);
            self.sheet = sheet;
            NestedTouchPosition {
                scroll: self.scroll,
                sheet,
                velocity_y: self.velocity,
            }
        } else {
            self.position(dy)
        };
        if release {
            self.phase = Phase::Retired;
            NestedTouchResult::End(position)
        } else {
            NestedTouchResult::Preview(position)
        }
    }

    /// Retire the owner and return its initial positions if it claimed a pan.
    pub fn cancel(&mut self) -> NestedTouchResult {
        let claimed = self.phase == Phase::Vertical;
        self.phase = Phase::Retired;
        if claimed {
            self.velocity = 0.;
            NestedTouchResult::Cancel(NestedTouchPosition {
                scroll: self.bounds.scroll,
                sheet: self.bounds.sheet,
                velocity_y: 0.,
            })
        } else {
            NestedTouchResult::Retired
        }
    }

    fn position(&self, dy: f32) -> NestedTouchPosition {
        let b = self.bounds;
        let scroll_start = b.scroll.min(self.scroll_max);
        let (scroll, sheet) = if dy >= 0. {
            let scroll = (scroll_start - dy).clamp(0., self.scroll_max);
            let remaining = (dy - scroll_start).max(0.);
            (scroll, (b.sheet - remaining).max(b.sheet_min))
        } else {
            let expansion = (-dy).min(b.sheet_max - b.sheet);
            let remaining = (-dy - expansion).max(0.);
            (
                (scroll_start + remaining).clamp(0., self.scroll_max),
                b.sheet + expansion,
            )
        };
        NestedTouchPosition {
            scroll,
            sheet,
            velocity_y: self.velocity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheet_first_reverses_immediately_and_discards_clamped_overtravel() {
        let bounds = NestedTouchBounds {
            scroll: 40.,
            scroll_max: 100.,
            sheet: 50.,
            sheet_min: 0.,
            sheet_max: 100.,
        };
        let mut motion =
            NestedTouchMotion::new_with_order(bounds, Some(0.), NestedTouchOrder::SheetFirst)
                .unwrap();
        let NestedTouchResult::Preview(forward) = motion.update(0., -80., Some(20.), false) else {
            panic!("forward");
        };
        assert_eq!((forward.sheet, forward.scroll), (100., 70.));
        let NestedTouchResult::Preview(reverse) = motion.update(0., -70., Some(40.), false) else {
            panic!("reverse");
        };
        assert_eq!((reverse.sheet, reverse.scroll), (90., 70.));
        assert!(reverse.velocity_y > forward.velocity_y);
        let NestedTouchResult::Preview(at_end) = motion.update(0., -270., Some(60.), false) else {
            panic!("end");
        };
        assert_eq!((at_end.sheet, at_end.scroll), (100., 100.));
        let NestedTouchResult::Preview(back) = motion.update(0., -260., Some(80.), false) else {
            panic!("back");
        };
        assert_eq!((back.sheet, back.scroll), (90., 100.));
        motion.set_scroll_max(60.);
        let NestedTouchResult::Preview(clamped) = motion.update(0., -250., Some(100.), false)
        else {
            panic!("clamp");
        };
        assert_eq!((clamped.sheet, clamped.scroll), (80., 60.));
        let NestedTouchResult::Cancel(cancel) = motion.cancel() else {
            panic!("cancel");
        };
        assert_eq!((cancel.sheet, cancel.scroll), (50., 40.));
    }
    fn owner() -> NestedTouchMotion {
        NestedTouchMotion::new(
            NestedTouchBounds {
                scroll: 40.,
                scroll_max: 200.,
                sheet: 300.,
                sheet_min: 100.,
                sheet_max: 500.,
            },
            Some(0.),
        )
        .unwrap()
    }
    fn position(result: NestedTouchResult) -> NestedTouchPosition {
        match result {
            NestedTouchResult::Preview(p)
            | NestedTouchResult::End(p)
            | NestedTouchResult::Cancel(p) => p,
            _ => panic!("expected position"),
        }
    }
    #[test]
    fn residual_transfers_in_both_directions_and_reverses_without_jump() {
        let mut m = owner();
        let down = position(m.update(0., 75., Some(20.), false));
        assert_eq!((down.scroll, down.sheet), (0., 265.));
        let up = position(m.update(0., -250., Some(40.), false));
        assert_eq!((up.scroll, up.sheet), (90., 500.));
        let back = position(m.update(0., 0., Some(60.), false));
        assert_eq!((back.scroll, back.sheet), (40., 300.));
    }

    #[test]
    fn changing_scroll_limit_clips_both_directions_and_retains_cancel_origin() {
        let mut m = owner();
        m.update(0., -250., Some(20.), false);
        m.set_scroll_max(0.);
        let up = position(m.update(0., -240., Some(40.), false));
        assert_eq!(up.scroll, 0.);
        let down = position(m.update(0., 10., Some(60.), false));
        assert_eq!((down.scroll, down.sheet), (0., 290.));
        let cancelled = position(m.cancel());
        assert_eq!((cancelled.scroll, cancelled.sheet), (40., 300.));
    }
    #[test]
    fn tap_axis_release_cancel_and_finite_velocity() {
        let mut tap = owner();
        assert_eq!(
            tap.update(1., 2., Some(10.), true),
            NestedTouchResult::Pending
        );
        assert_eq!(
            tap.update(0., 50., Some(20.), false),
            NestedTouchResult::Retired
        );
        let mut horizontal = owner();
        assert_eq!(
            horizontal.update(10., 5., Some(10.), false),
            NestedTouchResult::Retired
        );
        let mut m = owner();
        let p = position(m.update(0., 20., Some(20.), false));
        assert_eq!(p.velocity_y, 500.);
        let p = position(m.update(0., 40., Some(40.), true));
        assert_eq!(p.velocity_y, 750.);
        assert_eq!(m.cancel(), NestedTouchResult::Retired);
        let mut m = owner();
        m.update(0., 80., Some(20.), false);
        let p = position(m.cancel());
        assert_eq!((p.scroll, p.sheet), (40., 300.));
        assert!(NestedTouchMotion::new(
            NestedTouchBounds {
                scroll: f32::NAN,
                scroll_max: 1.,
                sheet: 1.,
                sheet_min: 0.,
                sheet_max: 2.
            },
            None
        )
        .is_none());
    }
}

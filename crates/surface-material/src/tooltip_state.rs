const HOVER_DELAY_MS: f64 = 500.;
const LONG_PRESS_MS: f64 = 500.;
const DISMISS_DELAY_MS: f64 = 1500.;

/// The current tooltip owners and activity for one application frame.
///
/// Supply only enabled anchors in the active scope. A held touch is an
/// eligible anchor while it stays within the caller's movement tolerance.
/// `popup_active` covers pointer or focus in the visible popup. Callers can
/// include the gap between its bounds and the owner in the pointer region.
#[derive(Clone, Copy, Debug, Default)]
pub struct TooltipInput<'a> {
    pub now_ms: Option<f64>,
    pub hovered_anchor: Option<&'a str>,
    pub focused_anchor: Option<&'a str>,
    pub popup_active: bool,
    pub touching: bool,
    pub touch_anchor: Option<&'a str>,
    pub touch_started_ms: Option<f64>,
    pub touch_cancelled: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TooltipUpdate {
    pub changed: bool,
    pub request_next: bool,
    pub suppress_touch_activation: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Trigger {
    Owner,
    Hover { expires_ms: Option<f64> },
    Persistent,
    Touch { expires_ms: Option<f64> },
}

struct Visible {
    anchor: String,
    trigger: Trigger,
}

/// Controls one visible tooltip among the application's stable anchor IDs.
///
/// Focus and deliberate activation open immediately. Mouse hover waits
/// 500 ms to open. Leaving the anchor and popup starts a 1500 ms delay.
/// Returning to either cancels the delay. A new tooltip replaces the old
/// one as soon as it opens. A touch long press uses 500 ms, consumes the
/// corresponding release, and stays visible for 1500 ms after release.
#[derive(Default)]
pub struct TooltipState {
    visible: Option<Visible>,
    pending_hover: Option<(String, f64)>,
    dismissed_anchor: Option<String>,
    touch_focus: Option<String>,
    held_anchor: Option<String>,
    was_touching: bool,
    opened_during_touch: bool,
}

impl TooltipState {
    pub fn active(&self) -> Option<&str> {
        self.visible.as_ref().map(|visible| visible.anchor.as_str())
    }

    /// Open an interactive tooltip after the user activates its anchor.
    pub fn activate(&mut self, anchor: &str) {
        self.dismissed_anchor = None;
        self.show(anchor, Trigger::Owner);
    }

    /// Open a tooltip that stays visible until explicitly dismissed or replaced.
    ///
    /// The caller owns outside-input, Escape, and action dismissal. The popup
    /// retains its own focus and pointer policy.
    /// Calling `activate` or `activate_persistent` for another anchor replaces
    /// the current tooltip. A deliberate long press on another anchor also
    /// replaces it; hover and focus alone do not.
    pub fn activate_persistent(&mut self, anchor: &str) {
        self.dismissed_anchor = None;
        self.show(anchor, Trigger::Persistent);
    }

    /// Whether the active tooltip has opted into persistent visibility.
    pub fn is_persistent(&self) -> bool {
        self.visible
            .as_ref()
            .is_some_and(|visible| visible.trigger == Trigger::Persistent)
    }

    /// Dismiss the popup and wait for that anchor to be left before
    /// allowing automatic opening again.
    pub fn dismiss(&mut self) -> bool {
        let visible = self.visible.take().map(|visible| visible.anchor);
        let hovered = self.pending_hover.take().map(|(anchor, _)| anchor);
        if let Some(anchor) = hovered.or(visible) {
            self.dismissed_anchor = Some(anchor);
            true
        } else {
            false
        }
    }

    /// Advance hover, focus and touch. Propagate `suppress_touch_activation`
    /// to the runtime for the contact that opened a tooltip.
    pub fn update(&mut self, input: TooltipInput<'_>) -> TooltipUpdate {
        let before = self.active().map(str::to_owned);
        let now = input.now_ms.filter(|now| now.is_finite());
        if self.dismissed_anchor.as_deref().is_some_and(|dismissed| {
            [
                input.hovered_anchor,
                input.focused_anchor,
                input.touch_anchor,
            ]
            .into_iter()
            .all(|anchor| anchor != Some(dismissed))
        }) {
            self.dismissed_anchor = None;
        }
        let (request_next, suppress_touch_activation) = if input.touch_cancelled {
            self.held_anchor = None;
            self.was_touching = false;
            if self.is_touch_popup() {
                self.dismiss();
            }
            (false, false)
        } else if input.touching {
            self.advance_touch(input, now)
        } else {
            self.held_anchor = None;
            self.was_touching = false;
            (self.advance_idle(input, now), false)
        };
        TooltipUpdate {
            changed: before.as_deref() != self.active(),
            request_next,
            suppress_touch_activation,
        }
    }

    fn advance_touch(&mut self, input: TooltipInput<'_>, now: Option<f64>) -> (bool, bool) {
        if !self.was_touching {
            self.was_touching = true;
            self.opened_during_touch = false;
            self.pending_hover = None;
            self.held_anchor = input
                .touch_anchor
                .filter(|anchor| Some(*anchor) != self.dismissed_anchor.as_deref())
                .map(str::to_owned);
            self.touch_focus = input.touch_anchor.map(str::to_owned);
            if !input.popup_active && !self.is_persistent() {
                self.visible = None;
            }
        }
        let opened_touch = self.opened_during_touch;
        if input.touch_anchor != self.held_anchor.as_deref() {
            self.held_anchor = None;
        }
        let Some(anchor) = input.touch_anchor.filter(|_| self.held_anchor.is_some()) else {
            return (false, opened_touch);
        };
        if opened_touch {
            return (false, true);
        }
        let Some((now, start)) = now
            .zip(input.touch_started_ms)
            .filter(|(_, start)| start.is_finite())
        else {
            return (false, false);
        };
        if now - start < LONG_PRESS_MS {
            return (true, false);
        }
        if !(self.is_persistent() && self.active() == Some(anchor)) {
            self.show(anchor, Trigger::Touch { expires_ms: None });
        }
        self.opened_during_touch = true;
        (false, true)
    }

    fn advance_idle(&mut self, input: TooltipInput<'_>, now: Option<f64>) -> bool {
        if self.touch_focus.as_deref() != input.focused_anchor {
            self.touch_focus = None;
        }
        if self.is_persistent() {
            return false;
        }
        if let Some(Visible {
            trigger: Trigger::Touch { expires_ms },
            ..
        }) = &mut self.visible
        {
            if let Some(now) = now {
                let expires = *expires_ms.get_or_insert(now + DISMISS_DELAY_MS);
                if now < expires || input.popup_active {
                    return now < expires;
                }
            }
            self.dismiss();
            return false;
        }
        let focus = input
            .focused_anchor
            .filter(|anchor| Some(*anchor) != self.touch_focus.as_deref());
        let candidate = focus.or(input.hovered_anchor);
        let mut lingering = false;
        if let Some(visible) = &mut self.visible {
            let owner = Some(visible.anchor.as_str());
            if candidate == owner || (input.popup_active && focus.is_none()) {
                if focus == owner {
                    visible.trigger = Trigger::Owner;
                } else if input.hovered_anchor == owner
                    || matches!(visible.trigger, Trigger::Hover { .. })
                {
                    visible.trigger = Trigger::Hover { expires_ms: None };
                }
                self.pending_hover = None;
                return false;
            }
            if let (Trigger::Hover { expires_ms }, Some(now)) = (&mut visible.trigger, now) {
                lingering = now < *expires_ms.get_or_insert(now + DISMISS_DELAY_MS);
            }
        }
        if !lingering {
            self.visible = None;
        }
        let Some(anchor) =
            candidate.filter(|anchor| Some(*anchor) != self.dismissed_anchor.as_deref())
        else {
            self.pending_hover = None;
            return lingering;
        };
        if let Some(now) = now.filter(|_| focus.is_none()) {
            let deadline = match &mut self.pending_hover {
                Some((pending, deadline)) if pending == anchor => *deadline,
                pending => {
                    let deadline = now + HOVER_DELAY_MS;
                    *pending = Some((anchor.to_owned(), deadline));
                    deadline
                }
            };
            if now < deadline {
                return true;
            }
        }
        let trigger = if focus.is_some() {
            Trigger::Owner
        } else {
            Trigger::Hover { expires_ms: None }
        };
        self.show(anchor, trigger);
        false
    }

    fn is_touch_popup(&self) -> bool {
        self.visible
            .as_ref()
            .is_some_and(|visible| matches!(visible.trigger, Trigger::Touch { .. }))
    }

    fn show(&mut self, anchor: &str, trigger: Trigger) {
        self.visible = Some(Visible {
            anchor: anchor.to_owned(),
            trigger,
        });
        self.pending_hover = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hover(anchor: &str, ms: f64) -> TooltipInput<'_> {
        TooltipInput {
            hovered_anchor: Some(anchor),
            now_ms: Some(ms),
            ..Default::default()
        }
    }

    fn touch(ms: f64, anchor: Option<&str>) -> TooltipInput<'_> {
        TooltipInput {
            touching: true,
            touch_anchor: anchor,
            touch_started_ms: Some(0.),
            now_ms: Some(ms),
            focused_anchor: Some("first"),
            ..Default::default()
        }
    }

    #[test]
    fn hover_waits_stays_while_popup_is_active_and_rearms_after_dismissal() {
        let mut state = TooltipState::default();
        assert!(state.update(hover("first", 0.)).request_next);
        assert!(state.update(hover("first", 499.)).request_next);
        assert!(state.update(hover("first", 500.)).changed);
        assert!(
            !state
                .update(TooltipInput {
                    now_ms: Some(5000.),
                    popup_active: true,
                    ..Default::default()
                })
                .changed
        );
        assert!(state.dismiss());
        assert!(!state.update(hover("first", 6000.)).request_next);
        state.update(TooltipInput::default());
        assert!(state.update(hover("first", 7000.)).request_next);
    }

    fn idle(ms: f64) -> TooltipInput<'static> {
        TooltipInput {
            now_ms: Some(ms),
            ..Default::default()
        }
    }

    #[test]
    fn pointer_leave_starts_a_full_delay_after_the_last_owner_or_popup_visit() {
        let mut state = TooltipState::default();
        state.update(hover("first", 0.));
        state.update(hover("first", 500.));
        let leave = state.update(idle(600.));
        assert!(!leave.changed && leave.request_next);
        assert!(!state.update(hover("first", 1400.)).request_next);
        assert!(state.update(idle(1500.)).request_next);
        assert!(
            !state
                .update(TooltipInput {
                    popup_active: true,
                    ..idle(2900.)
                })
                .request_next
        );
        assert!(state.update(idle(4000.)).request_next);
        assert!(state.update(idle(5499.)).request_next);
        assert_eq!(state.active(), Some("first"));
        let expire = state.update(idle(5500.));
        assert!(expire.changed && !expire.request_next);
        assert_eq!(state.active(), None);
    }

    #[test]
    fn new_hover_replaces_the_lingering_owner_only_after_its_own_delay() {
        let mut state = TooltipState::default();
        state.update(hover("first", 0.));
        state.update(hover("first", 500.));
        assert!(state.update(hover("second", 600.)).request_next);
        assert!(state.update(hover("second", 1099.)).request_next);
        assert_eq!(state.active(), Some("first"));
        assert!(state.update(hover("second", 1100.)).changed);
        assert_eq!(state.active(), Some("second"));
        state.update(idle(1200.));
        let focus = state.update(TooltipInput {
            focused_anchor: Some("third"),
            ..idle(1300.)
        });
        assert!(focus.changed && !focus.request_next);
        assert_eq!(state.active(), Some("third"));
        assert!(
            !state
                .update(TooltipInput {
                    popup_active: true,
                    ..idle(1310.)
                })
                .changed
        );
        assert!(state.update(idle(1320.)).changed);
        assert_eq!(state.active(), None);
    }

    #[test]
    fn escape_cancels_pending_hover_and_the_current_leave_delay() {
        let mut state = TooltipState::default();
        state.update(hover("first", 0.));
        state.update(hover("first", 500.));
        state.update(hover("second", 600.));
        assert!(state.dismiss());
        assert_eq!(state.active(), None);
        assert!(!state.update(hover("second", 4000.)).request_next);
        state.update(idle(4100.));
        assert!(state.update(hover("second", 4200.)).request_next);
        assert!(state.update(hover("second", 4700.)).changed);
    }

    #[test]
    fn focus_and_explicit_activation_open_without_a_clock() {
        let mut state = TooltipState::default();
        state.update(TooltipInput {
            focused_anchor: Some("first"),
            ..Default::default()
        });
        assert_eq!(state.active(), Some("first"));
        state.activate("second");
        state.update(TooltipInput {
            focused_anchor: Some("second"),
            ..Default::default()
        });
        assert_eq!(state.active(), Some("second"));
        assert!(state.update(TooltipInput::default()).changed);
    }

    #[test]
    fn a_short_tap_and_a_moved_touch_stay_closed() {
        let mut state = TooltipState::default();
        assert!(
            !state
                .update(touch(0., Some("first")))
                .suppress_touch_activation
        );
        assert!(!state.update(touch(350., None)).suppress_touch_activation);
        assert!(
            !state
                .update(touch(800., Some("first")))
                .suppress_touch_activation
        );
        state.update(TooltipInput {
            focused_anchor: Some("first"),
            ..Default::default()
        });
        assert_eq!(state.active(), None);
    }

    #[test]
    fn long_press_consumes_release_and_lingers_until_touch_timeout() {
        let mut state = TooltipState::default();
        assert!(state.update(touch(0., Some("first"))).request_next);
        assert!(
            state
                .update(touch(500., Some("first")))
                .suppress_touch_activation
        );
        assert!(
            state
                .update(TooltipInput {
                    now_ms: Some(600.),
                    ..Default::default()
                })
                .request_next
        );
        assert_eq!(state.active(), Some("first"));
        state.update(TooltipInput {
            now_ms: Some(2100.),
            ..Default::default()
        });
        assert_eq!(state.active(), None);
    }

    #[test]
    fn cancelled_contact_dismisses_an_already_shown_tooltip() {
        let mut state = TooltipState::default();
        state.update(touch(0., Some("first")));
        state.update(touch(500., Some("first")));
        assert!(
            state
                .update(TooltipInput {
                    touch_cancelled: true,
                    ..Default::default()
                })
                .changed
        );
        assert_eq!(state.active(), None);
    }
    #[test]
    fn persistent_activation_survives_idle_focus_and_hover_until_dismissed() {
        let mut state = TooltipState::default();
        state.activate_persistent("first");
        for input in [
            TooltipInput::default(),
            TooltipInput {
                now_ms: Some(50_000.),
                hovered_anchor: Some("other"),
                ..Default::default()
            },
            TooltipInput {
                focused_anchor: Some("other"),
                ..Default::default()
            },
        ] {
            assert!(!state.update(input).changed);
            assert_eq!(state.active(), Some("first"));
        }
        assert!(state.dismiss());
        assert!(!state.dismiss());
        assert!(!state.update(hover("first", 51_000.)).request_next);
        state.update(TooltipInput::default());
        assert!(state.update(hover("first", 52_000.)).request_next);
        assert!(state.update(hover("first", 52_500.)).changed);
        assert_eq!(state.active(), Some("first"));
    }

    #[test]
    fn explicit_activation_replaces_persistent_and_restores_legacy_behavior() {
        let mut state = TooltipState::default();
        state.activate_persistent("first");
        state.activate_persistent("second");
        assert_eq!(state.active(), Some("second"));
        state.activate("third");
        assert_eq!(state.active(), Some("third"));
        assert!(state.update(TooltipInput::default()).changed);
        assert_eq!(state.active(), None);
        state.activate_persistent("third");
        state.activate("third");
        assert!(state.update(TooltipInput::default()).changed);
    }

    #[test]
    fn persistent_touch_retains_owner_and_preserves_long_press_suppression() {
        let mut state = TooltipState::default();
        state.activate_persistent("first");
        assert!(state.update(touch(0., Some("first"))).request_next);
        assert!(
            state
                .update(touch(500., Some("first")))
                .suppress_touch_activation
        );
        assert!(
            !state
                .update(TooltipInput {
                    now_ms: Some(5_000.),
                    ..Default::default()
                })
                .changed
        );
        assert_eq!(state.active(), Some("first"));
        assert!(
            !state
                .update(TooltipInput {
                    touch_cancelled: true,
                    ..Default::default()
                })
                .changed
        );
        assert_eq!(state.active(), Some("first"));
        assert!(state.dismiss());
    }

    #[test]
    fn outside_touch_and_cancel_do_not_dismiss_persistent_or_suppress_tap() {
        let mut state = TooltipState::default();
        state.activate_persistent("first");
        assert!(!state.update(touch(0., None)).suppress_touch_activation);
        assert!(
            !state
                .update(TooltipInput {
                    touch_cancelled: true,
                    ..Default::default()
                })
                .changed
        );
        assert_eq!(state.active(), Some("first"));
    }

    #[test]
    fn deliberate_long_press_on_another_anchor_replaces_persistent() {
        let mut state = TooltipState::default();
        state.activate_persistent("first");
        assert!(state.update(touch(0., Some("second"))).request_next);
        let result = state.update(touch(500., Some("second")));
        assert!(result.changed && result.suppress_touch_activation);
        assert_eq!(state.active(), Some("second"));
        state.update(TooltipInput {
            now_ms: Some(600.),
            ..Default::default()
        });
        state.update(TooltipInput {
            now_ms: Some(2_100.),
            ..Default::default()
        });
        assert_eq!(state.active(), None);
    }
}

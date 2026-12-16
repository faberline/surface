//! Host decisions for mouse buttons (issue #120) and raw pointer routing.
//! Pure, so they run without a window, like `key_route`.
use surface::Rect;
use surface_app::{Event, Modifiers, PointerButton, PointerInput, PointerPhase};
use winit::event::MouseButton;

/// Maximum time between consecutive presses to count as a multi-click (ms).
pub(crate) const DOUBLE_CLICK_INTERVAL_MS: f64 = 500.;
/// Maximum pointer movement between consecutive presses for a multi-click (logical px).
pub(crate) const DOUBLE_CLICK_RADIUS_PX: f32 = 5.;

/// What the host does with a legacy mouse button event when no raw
/// `on_pointer_input` handler consumed it.
#[derive(Debug)]
pub(crate) enum PointerStep {
    /// A left-button press or release: send the pointer event.
    Primary(Event),
    /// A secondary press: send `Event::SecondaryDown`.
    Secondary(Event),
    /// Send nothing.
    Ignore,
}

/// Map a winit button. This and the host are the only places that name winit.
pub(crate) fn from_winit_button(button: MouseButton) -> PointerButton {
    match button {
        MouseButton::Left => PointerButton::Primary,
        MouseButton::Right => PointerButton::Secondary,
        MouseButton::Middle => PointerButton::Middle,
        MouseButton::Back => PointerButton::Other(3),
        MouseButton::Forward => PointerButton::Other(4),
        MouseButton::Other(n) => PointerButton::Other(n),
    }
}

#[derive(Clone, Copy, Debug)]
struct LastClick {
    button: PointerButton,
    position: (f32, f32),
    time_ms: f64,
    count: u8,
}

#[derive(Default)]
pub(crate) struct PointerRoute {
    /// A left press was turned into a secondary press (Control+click on
    /// macOS). Its release must not reach the runtime as `PointerUp`.
    /// A right release is always dropped by legacy routing, so it needs no state.
    left_held: bool,
    /// A primary press was consumed by a raw `on_pointer_input` handler.
    /// Its matching release must not fall through to legacy `PointerUp` even
    /// if the raw capture was cancelled before release.
    raw_primary_held: bool,
    /// Currently pressed mouse buttons, in press order.
    pressed_buttons: Vec<PointerButton>,
    /// Most recent press for multi-click counting.
    last_click: Option<LastClick>,
}

impl PointerRoute {
    /// Build a raw [`PointerInput`] for a mouse button press or release,
    /// preserving all buttons, current modifiers, and multi-click count.
    pub(crate) fn raw_mouse(
        &mut self,
        button: PointerButton,
        pressed: bool,
        modifiers: Modifiers,
        position: (f32, f32),
        now_ms: Option<f64>,
    ) -> PointerInput {
        let click_count = if pressed {
            if !self.pressed_buttons.contains(&button) {
                self.pressed_buttons.push(button);
            }
            let count = match (self.last_click, now_ms) {
                (Some(last), Some(now))
                    if last.button == button
                        && now >= last.time_ms
                        && (now - last.time_ms) <= DOUBLE_CLICK_INTERVAL_MS
                        && (position.0 - last.position.0).hypot(position.1 - last.position.1)
                            <= DOUBLE_CLICK_RADIUS_PX =>
                {
                    last.count.saturating_add(1)
                }
                _ => 1,
            };
            self.last_click = now_ms.map(|time_ms| LastClick {
                button,
                position,
                time_ms,
                count,
            });
            count
        } else {
            self.pressed_buttons.retain(|held| *held != button);
            0
        };
        PointerInput {
            phase: if pressed {
                PointerPhase::Down
            } else {
                PointerPhase::Up
            },
            button: Some(button),
            position,
            bounds: Rect::default(),
            modifiers,
            click_count,
        }
    }

    /// Record that a raw `on_pointer_input` handler consumed this mouse button event.
    pub(crate) fn note_raw_handled(&mut self, button: PointerButton, pressed: bool) {
        if button == PointerButton::Primary {
            self.raw_primary_held = pressed;
            if pressed {
                self.left_held = false;
            }
        }
    }

    /// The most recently pressed mouse button still held, if any.
    pub(crate) fn held_button(&self) -> Option<PointerButton> {
        self.pressed_buttons.last().copied()
    }

    /// Legacy fallback routing when no `on_pointer_input` handler consumed the event.
    pub(crate) fn route_mouse(
        &mut self,
        button: PointerButton,
        pressed: bool,
        mods: Modifiers,
        (x, y): (f32, f32),
        macos: bool,
    ) -> PointerStep {
        if pressed {
            let control_click = button == PointerButton::Primary && macos && mods.control;
            if button == PointerButton::Secondary || control_click {
                self.left_held = control_click || self.left_held;
                return PointerStep::Secondary(Event::SecondaryDown { x, y });
            }
            return match button {
                PointerButton::Primary => {
                    self.left_held = false;
                    PointerStep::Primary(Event::PointerDown { x, y })
                }
                _ => PointerStep::Ignore,
            };
        }
        match button {
            PointerButton::Primary if std::mem::take(&mut self.raw_primary_held) => {
                PointerStep::Ignore
            }
            PointerButton::Primary if std::mem::take(&mut self.left_held) => PointerStep::Ignore,
            PointerButton::Primary => PointerStep::Primary(Event::PointerUp { x, y }),
            PointerButton::Secondary | PointerButton::Middle | PointerButton::Other(_) => {
                PointerStep::Ignore
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: (f32, f32) = (3., 4.);
    fn none() -> Modifiers {
        Modifiers::default()
    }
    fn ctrl() -> Modifiers {
        Modifiers {
            control: true,
            ..Modifiers::default()
        }
    }
    fn secondary() -> PointerStep {
        PointerStep::Secondary(Event::SecondaryDown { x: 3., y: 4. })
    }
    /// `Event` has no `PartialEq`; steps compare by their `Debug` text.
    fn same(a: PointerStep, b: PointerStep) {
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
    }

    #[test]
    fn right_press_is_secondary_and_the_release_is_ignored() {
        let mut r = PointerRoute::default();
        same(
            r.route_mouse(PointerButton::Secondary, true, none(), AT, true),
            secondary(),
        );
        same(
            r.route_mouse(PointerButton::Secondary, false, none(), AT, true),
            PointerStep::Ignore,
        );
    }

    #[test]
    fn control_left_on_macos_is_secondary_even_if_control_is_released_first() {
        let mut r = PointerRoute::default();
        same(
            r.route_mouse(PointerButton::Primary, true, ctrl(), AT, true),
            secondary(),
        );
        // Control is up when the button is released: still no PointerUp.
        same(
            r.route_mouse(PointerButton::Primary, false, none(), AT, true),
            PointerStep::Ignore,
        );
        // The state is clear: the next plain click is primary again.
        same(
            r.route_mouse(PointerButton::Primary, true, none(), AT, true),
            PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
        );
    }

    #[test]
    fn control_left_off_macos_is_a_plain_primary_press() {
        let mut r = PointerRoute::default();
        same(
            r.route_mouse(PointerButton::Primary, true, ctrl(), AT, false),
            PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
        );
        same(
            r.route_mouse(PointerButton::Primary, false, ctrl(), AT, false),
            PointerStep::Primary(Event::PointerUp { x: 3., y: 4. }),
        );
    }

    #[test]
    fn plain_left_is_primary_down_and_up() {
        let mut r = PointerRoute::default();
        same(
            r.route_mouse(PointerButton::Primary, true, none(), AT, true),
            PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
        );
        same(
            r.route_mouse(PointerButton::Primary, false, none(), AT, true),
            PointerStep::Primary(Event::PointerUp { x: 3., y: 4. }),
        );
    }

    #[test]
    fn other_buttons_are_ignored_in_legacy_route() {
        let mut r = PointerRoute::default();
        for button in [PointerButton::Middle, PointerButton::Other(5)] {
            for pressed in [true, false] {
                same(
                    r.route_mouse(button, pressed, none(), AT, true),
                    PointerStep::Ignore,
                );
            }
        }
    }

    #[test]
    fn a_second_right_press_while_one_is_held_keeps_the_state_sound() {
        let mut r = PointerRoute::default();
        same(
            r.route_mouse(PointerButton::Secondary, true, none(), AT, true),
            secondary(),
        );
        same(
            r.route_mouse(PointerButton::Secondary, true, none(), AT, true),
            secondary(),
        );
        same(
            r.route_mouse(PointerButton::Secondary, false, none(), AT, true),
            PointerStep::Ignore,
        );
        same(
            r.route_mouse(PointerButton::Primary, true, none(), AT, true),
            PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
        );
    }

    fn up_down(
        r: &mut PointerRoute,
        button: PointerButton,
        mods: Modifiers,
        pressed: bool,
    ) -> PointerStep {
        r.route_mouse(button, pressed, mods, AT, true)
    }

    #[test]
    fn right_click_then_control_left_click_swallows_the_left_release() {
        let mut r = PointerRoute::default();
        same(
            up_down(&mut r, PointerButton::Secondary, none(), true),
            secondary(),
        );
        same(
            up_down(&mut r, PointerButton::Secondary, none(), false),
            PointerStep::Ignore,
        );
        same(
            up_down(&mut r, PointerButton::Primary, ctrl(), true),
            secondary(),
        );
        same(
            up_down(&mut r, PointerButton::Primary, ctrl(), false),
            PointerStep::Ignore,
        );
    }

    #[test]
    fn control_left_then_right_with_either_release_order_sends_no_pointer_up() {
        for left_first in [true, false] {
            let mut r = PointerRoute::default();
            same(
                up_down(&mut r, PointerButton::Primary, ctrl(), true),
                secondary(),
            );
            same(
                up_down(&mut r, PointerButton::Secondary, none(), true),
                secondary(),
            );
            let order = if left_first {
                [PointerButton::Primary, PointerButton::Secondary]
            } else {
                [PointerButton::Secondary, PointerButton::Primary]
            };
            for button in order {
                same(up_down(&mut r, button, none(), false), PointerStep::Ignore);
            }
        }
    }

    #[test]
    fn right_then_control_left_with_either_release_order_sends_no_pointer_up() {
        for left_first in [true, false] {
            let mut r = PointerRoute::default();
            same(
                up_down(&mut r, PointerButton::Secondary, none(), true),
                secondary(),
            );
            same(
                up_down(&mut r, PointerButton::Primary, ctrl(), true),
                secondary(),
            );
            let order = if left_first {
                [PointerButton::Primary, PointerButton::Secondary]
            } else {
                [PointerButton::Secondary, PointerButton::Primary]
            };
            for button in order {
                same(up_down(&mut r, button, none(), false), PointerStep::Ignore);
            }
            // The next plain click is primary again.
            same(
                up_down(&mut r, PointerButton::Primary, none(), true),
                PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
            );
        }
    }

    #[test]
    fn winit_buttons_map_to_surface_buttons() {
        assert_eq!(from_winit_button(MouseButton::Left), PointerButton::Primary);
        assert_eq!(
            from_winit_button(MouseButton::Right),
            PointerButton::Secondary
        );
        assert_eq!(
            from_winit_button(MouseButton::Middle),
            PointerButton::Middle
        );
        assert_eq!(
            from_winit_button(MouseButton::Other(7)),
            PointerButton::Other(7)
        );
    }

    #[test]
    fn raw_mouse_preserves_all_buttons_modifiers_and_press_release() {
        let mut r = PointerRoute::default();
        let mods = Modifiers {
            meta: true,
            shift: true,
            ..Modifiers::default()
        };
        for button in [
            PointerButton::Primary,
            PointerButton::Secondary,
            PointerButton::Middle,
            PointerButton::Other(9),
        ] {
            let down = r.raw_mouse(button, true, mods, (10., 20.), Some(100.));
            assert_eq!(down.phase, PointerPhase::Down);
            assert_eq!(down.button, Some(button));
            assert_eq!(down.position, (10., 20.));
            assert_eq!(down.modifiers, mods);
            assert_eq!(down.click_count, 1);
            assert_eq!(r.held_button(), Some(button));

            let up = r.raw_mouse(button, false, mods, (12., 22.), Some(120.));
            assert_eq!(up.phase, PointerPhase::Up);
            assert_eq!(up.button, Some(button));
            assert_eq!(up.position, (12., 22.));
            assert_eq!(up.modifiers, mods);
            assert_eq!(up.click_count, 0);
            assert_eq!(r.held_button(), None);
        }
    }

    #[test]
    fn raw_mouse_tracks_multi_click_count_within_interval_and_radius() {
        let mut r = PointerRoute::default();
        let c1 = r.raw_mouse(
            PointerButton::Primary,
            true,
            none(),
            (50., 50.),
            Some(1000.),
        );
        assert_eq!(c1.click_count, 1);
        r.raw_mouse(
            PointerButton::Primary,
            false,
            none(),
            (50., 50.),
            Some(1050.),
        );

        // Second click within 500ms and 5px -> double click.
        let c2 = r.raw_mouse(
            PointerButton::Primary,
            true,
            none(),
            (53., 52.),
            Some(1200.),
        );
        assert_eq!(c2.click_count, 2);
        r.raw_mouse(
            PointerButton::Primary,
            false,
            none(),
            (53., 52.),
            Some(1250.),
        );

        // Third click within 500ms and 5px -> triple click.
        let c3 = r.raw_mouse(
            PointerButton::Primary,
            true,
            none(),
            (52., 51.),
            Some(1450.),
        );
        assert_eq!(c3.click_count, 3);

        // Click outside interval (> 500ms) resets to 1.
        let c4 = r.raw_mouse(
            PointerButton::Primary,
            true,
            none(),
            (52., 51.),
            Some(2000.),
        );
        assert_eq!(c4.click_count, 1);

        // Click outside radius (> 5px) resets to 1.
        let c5 = r.raw_mouse(
            PointerButton::Primary,
            true,
            none(),
            (60., 51.),
            Some(2100.),
        );
        assert_eq!(c5.click_count, 1);

        // Different button resets to 1.
        let c6 = r.raw_mouse(
            PointerButton::Secondary,
            true,
            none(),
            (60., 51.),
            Some(2200.),
        );
        assert_eq!(c6.click_count, 1);
    }

    #[test]
    fn raw_handled_primary_press_swallows_stray_legacy_release() {
        let mut r = PointerRoute::default();
        r.note_raw_handled(PointerButton::Primary, true);
        same(
            r.route_mouse(PointerButton::Primary, false, none(), AT, true),
            PointerStep::Ignore,
        );
        // Subsequent plain primary press/release works normally again.
        same(
            r.route_mouse(PointerButton::Primary, true, none(), AT, true),
            PointerStep::Primary(Event::PointerDown { x: 3., y: 4. }),
        );
        same(
            r.route_mouse(PointerButton::Primary, false, none(), AT, true),
            PointerStep::Primary(Event::PointerUp { x: 3., y: 4. }),
        );
    }
}

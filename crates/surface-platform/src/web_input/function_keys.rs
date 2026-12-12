//! F1 to F12 on the web.
//!
//! The browser's own action for a function key, such as reload on F5, can
//! only be cancelled during the DOM keydown. So the app's handler runs here
//! and not from winit's later event. The text area has its own listener,
//! which already cancels only what the handler takes.
use super::WebInput;
use crate::{
    key_route::web_function_key, motion::Clock, web_accessibility::Action, HostProxy, UserEvent,
};
use surface_app::{Application, Modifiers};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, EventTarget, KeyboardEvent};
use winit::platform::web::WindowExtWebSys;

impl<A: Application> WebInput<A> {
    /// `accessibility` is the root of the app's accessibility elements.
    pub(crate) fn function_keys(
        &mut self,
        accessibility: &Element,
        proxy: HostProxy,
        embedded: bool,
    ) -> Result<(), JsValue> {
        let Some(canvas) = self.window.canvas() else {
            return Ok(());
        };
        let targets: [EventTarget; 2] = [
            canvas.unchecked_into(),
            accessibility.clone().unchecked_into(),
        ];
        for target in targets {
            let (runtime, window) = (self.runtime.clone(), self.window.clone());
            let composing = self.composing.clone();
            let proxy = proxy.clone();
            let clock = Clock::new();
            // Capture runs before winit's listener and the accessibility one.
            self.listen_with_capture(target, "keydown", true, move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return;
                };
                let mods = Modifiers {
                    shift: key.shift_key(),
                    control: key.ctrl_key(),
                    alt: key.alt_key(),
                    meta: key.meta_key(),
                };
                let (step, moved) = {
                    let mut runtime = runtime.borrow_mut();
                    if let Some(now) = clock.now_ms() {
                        runtime.set_time(now);
                    }
                    let before = runtime.focused().map(str::to_owned);
                    let step = web_function_key(
                        &mut runtime,
                        &key.key(),
                        key.is_composing() || composing.get(),
                        mods,
                        key.repeat(),
                        embedded,
                    );
                    let moved = runtime
                        .focused()
                        .is_some_and(|f| Some(f) != before.as_deref());
                    (step, moved)
                };
                let Some(step) = step else {
                    return;
                };
                if let Some(error) = step.error {
                    web_sys::console::error_1(&error.into());
                }
                if step.stop {
                    event.stop_immediate_propagation();
                }
                if step.prevent_default {
                    event.prevent_default();
                }
                if step.consumed {
                    window.request_redraw();
                    if moved {
                        let _ = proxy.send_event(UserEvent::WebAccessibility(Action::FollowFocus));
                    }
                }
            })?;
        }
        Ok(())
    }
}

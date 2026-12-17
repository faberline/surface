//! Input rules for a canvas in a page that other code owns.
//!
//! winit can only block all browser defaults of its canvas or none. An
//! embedded canvas turns that off and blocks a default here, during the DOM
//! event, when Surface uses the input. The page keeps the rest.
use super::{dispatch, scroll_input, WebInput};
use crate::{
    key_route::{embedded_tab, TabStep},
    motion::Clock,
    web_dom,
};
use std::{cell::Cell, rc::Rc};
use surface_app::{Application, Event};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, EventTarget, KeyboardEvent, WheelEvent};
use winit::platform::web::WindowExtWebSys;

impl<A: Application> WebInput<A> {
    /// `accessibility` is the root of the app's accessibility elements.
    pub(crate) fn embed(&mut self, accessibility: &Element) -> Result<(), JsValue> {
        let Some(canvas) = self.window.canvas() else {
            return Ok(());
        };
        // The direction of a Tab press whose focus move the browser still has
        // to make. It tells a Tab into the canvas from any other focus.
        let entering = Rc::new(Cell::new(None::<bool>));
        let browser: EventTarget = web_sys::window().unwrap().unchecked_into();
        {
            let entering = entering.clone();
            self.listen_with_capture(browser.clone(), "keydown", true, move |event| {
                entering.set(
                    event
                        .dyn_ref::<KeyboardEvent>()
                        .and_then(plain_tab)
                        .filter(|_| !event.default_prevented()),
                );
            })?;
        }
        for name in ["keyup", "pointerdown"] {
            let entering = entering.clone();
            self.listen_with_capture(browser.clone(), name, true, move |_| entering.set(None))?;
        }
        {
            let (runtime, window) = (self.runtime.clone(), self.window.clone());
            let entering = entering.clone();
            self.listen(canvas.clone().unchecked_into(), "focus", move |_| {
                let Some(reverse) = entering.take() else {
                    return;
                };
                if runtime.borrow().focused().is_none() {
                    dispatch(&runtime, &window, Event::FocusNext { reverse });
                }
            })?;
        }
        // The browser focus of an app is on one of these.
        let [area, input] = self.textarea.elements();
        let targets: [EventTarget; 4] = [
            canvas.clone().unchecked_into(),
            area.unchecked_into(),
            input.unchecked_into(),
            accessibility.clone().unchecked_into(),
        ];
        for target in targets {
            let (runtime, window) = (self.runtime.clone(), self.window.clone());
            let composing = self.composing.clone();
            let entering = entering.clone();
            let canvas = canvas.clone();
            self.listen_with_capture(target, "keydown", true, move |event| {
                let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
                    return;
                };
                let Some(reverse) = plain_tab(key).filter(|_| !composing.get()) else {
                    return;
                };
                event.stop_immediate_propagation();
                let step = embedded_tab(&mut runtime.borrow_mut(), reverse, key.repeat());
                entering.set(None);
                match step {
                    TabStep::Leave => {
                        dispatch(&runtime, &window, Event::Blur);
                        // The text input and the accessibility elements are at
                        // the end of the page. The browser continues from the
                        // element that has the focus now.
                        let _ = web_dom::focus(&canvas);
                        return;
                    }
                    TabStep::Move => {
                        dispatch(&runtime, &window, Event::FocusNext { reverse });
                    }
                    TabStep::Consumed => window.request_redraw(),
                    TabStep::Fail(error) => web_sys::console::error_1(&error.into()),
                }
                event.prevent_default();
            })?;
        }
        for name in ["keydown", "keyup"] {
            self.listen(canvas.clone().unchecked_into(), name, |event| {
                // Keep browser shortcuts. Other keys belong to the app, so
                // Space and the arrows do not scroll the page.
                if event
                    .dyn_ref::<KeyboardEvent>()
                    .is_some_and(|key| !browser_key(key))
                {
                    event.prevent_default();
                }
            })?;
        }
        // A press handles its focus and selection itself. The secondary
        // button belongs to the app.
        for name in ["pointerdown", "contextmenu"] {
            self.listen(canvas.clone().unchecked_into(), name, |event| {
                event.prevent_default();
            })?;
        }
        {
            let runtime = self.runtime.clone();
            self.listen(
                canvas.clone().unchecked_into(),
                "touchstart",
                move |event| {
                    // The pointerdown of this touch already reached the runtime.
                    if runtime.borrow().owns_touch() {
                        event.prevent_default();
                    }
                },
            )?;
        }
        let (runtime, window) = (self.runtime.clone(), self.window.clone());
        let clock = Clock::new();
        self.listen(canvas.unchecked_into(), "wheel", move |event| {
            let Some(input) = event.dyn_ref::<WheelEvent>().and_then(scroll_input) else {
                return;
            };
            let mut runtime = runtime.borrow_mut();
            if let Some(now) = clock.now_ms() {
                runtime.set_time(now);
            }
            match runtime.dispatch_scroll_input(input) {
                Ok(true) => window.request_redraw(),
                Ok(false) => {}
                Err(error) => web_sys::console::error_1(&error.to_string().into()),
            }
            if runtime.scroll_input_used() {
                event.prevent_default();
            }
        })
    }
}

/// `Some(reverse)` for Tab and Shift+Tab.
fn plain_tab(key: &KeyboardEvent) -> Option<bool> {
    (key.key() == "Tab"
        && !key.ctrl_key()
        && !key.alt_key()
        && !key.meta_key()
        && !key.is_composing())
    .then(|| key.shift_key())
}

fn browser_key(key: &KeyboardEvent) -> bool {
    let name = key.key();
    let function = name
        .strip_prefix('F')
        .is_some_and(|number| number.parse::<u8>().is_ok());
    name == "Tab" || function || key.ctrl_key() || key.alt_key() || key.meta_key()
}

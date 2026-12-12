use crate::{
    key_route::{self, FieldAction, NativeStep},
    Host,
};
use surface_app::Application;
use winit::{event::KeyEvent, event_loop::ActiveEventLoop};
impl<A: Application> Host<A> {
    pub(super) fn key_input(&mut self, event_loop: &ActiveEventLoop, event: KeyEvent) {
        #[cfg(target_arch = "wasm32")]
        if self.web_input.as_ref().is_some_and(|input| input.focused()) {
            return;
        }
        // The DOM keydown listener already gave these to the app (`web_input`).
        #[cfg(target_arch = "wasm32")]
        if key_route::from_winit(&event.logical_key).is_some_and(|k| key_route::is_function_key(&k))
        {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        let focus_before = self.runtime.borrow().focused().map(str::to_owned);
        #[cfg(target_os = "macos")]
        let option_meta = self.config.option_as_meta;
        #[cfg(not(target_os = "macos"))]
        let option_meta = false;
        // The app's key handler runs before the field (#103).
        let step = key_route::native_key(
            &mut self.runtime.borrow_mut(),
            &event.logical_key,
            event.text.as_deref(),
            self.mods,
            event.repeat,
            option_meta,
            || {
                #[cfg(target_os = "macos")]
                {
                    crate::macos_key_layout::shortcut_character(event.physical_key, self.mods)
                }
                #[cfg(not(target_os = "macos"))]
                None
            },
        );
        match step {
            NativeStep::Ignore | NativeStep::Field(FieldAction::Nothing) => {}
            NativeStep::Consumed => {
                #[cfg(target_arch = "wasm32")]
                if let Some(tree) = &mut self.web_accessibility {
                    // A handled canvas shortcut can move focus into the Web tree.
                    if self
                        .runtime
                        .borrow()
                        .focused()
                        .is_some_and(|focus| Some(focus) != focus_before.as_deref())
                    {
                        tree.follow_focus(true);
                    }
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                self.sync_text_input();
            }
            NativeStep::Fail(error) => self.fail(event_loop, error),
            NativeStep::Field(FieldAction::Dispatch(event)) => self.input(event_loop, event),
            #[cfg(not(target_arch = "wasm32"))]
            NativeStep::Field(FieldAction::Clipboard(command)) => {
                self.clipboard_command(event_loop, &command)
            }
            #[cfg(target_arch = "wasm32")]
            NativeStep::Field(FieldAction::Clipboard(_)) => {}
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    fn clipboard_command(&mut self, event_loop: &ActiveEventLoop, command: &str) {
        let selected = self
            .runtime
            .borrow()
            .selected_text()
            .filter(|text| !text.is_empty());
        if self.clipboard.is_none() {
            self.clipboard = arboard::Clipboard::new().ok();
        }
        let Some(clipboard) = &mut self.clipboard else {
            return;
        };
        if command == "v" {
            if let Ok(text) = clipboard.get_text() {
                self.input(event_loop, surface_app::Event::Text(text));
            }
        } else if let Some(text) = selected {
            if clipboard.set_text(text).is_ok() && command == "x" {
                let result = self.runtime.borrow_mut().cut_selection();
                if let Err(error) = result {
                    self.fail(event_loop, error);
                } else {
                    self.sync_text_input();
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
        }
    }
}

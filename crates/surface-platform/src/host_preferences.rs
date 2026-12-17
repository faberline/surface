//! Read the user's text size, pointer kind and locale direction.

use surface_app::{Application, Runtime};
#[cfg(any(target_os = "macos", target_arch = "wasm32", test))]
use surface_app::{HostPreferences, TextDirection};

/// Tell the app what the platform reports now. Return whether a redraw is
/// needed. Other native targets report nothing yet.
pub(crate) fn refresh<A: Application>(runtime: &mut Runtime<A>) -> bool {
    #[cfg(target_os = "macos")]
    let preferences = read_macos();
    #[cfg(target_arch = "wasm32")]
    let preferences = web::read();
    #[cfg(any(target_os = "macos", target_arch = "wasm32"))]
    match runtime.host_preferences_changed(preferences) {
        Ok(changed) => return changed,
        Err(error) => eprintln!("Surface host preferences: {error}"),
    }
    let _ = runtime;
    false
}

/// `medium` is 16 CSS pixels until the user changes the browser's text size.
/// The page's `dir` wins over the browser's language.
#[cfg(any(target_arch = "wasm32", test))]
fn from_web(
    medium_font_px: Option<f32>,
    coarse: Option<bool>,
    page_dir: &str,
    language: &str,
) -> HostPreferences {
    let mut preferences = HostPreferences::default();
    if let Some(px) = medium_font_px {
        preferences = preferences.with_text_scale(px / 16.);
    }
    if let Some(coarse) = coarse {
        preferences = preferences.with_coarse_pointer(coarse);
    }
    let direction = match page_dir {
        "rtl" => Some(TextDirection::RightToLeft),
        "ltr" => Some(TextDirection::LeftToRight),
        _ => TextDirection::from_locale(language),
    };
    match direction {
        Some(direction) => preferences.with_direction(direction),
        None => preferences,
    }
}

#[cfg(target_os = "macos")]
fn read_macos() -> HostPreferences {
    use objc2_app_kit::{NSFont, NSFontTextStyleBody};
    use objc2_foundation::{NSDictionary, NSLocale};

    // The body style is 13 points at the default text size. A Mac has no
    // touch screen.
    // SAFETY: the style name is AppKit's constant and the options are empty.
    let body = unsafe {
        NSFont::preferredFontForTextStyle_options(NSFontTextStyleBody, &NSDictionary::new())
    };
    let preferences = HostPreferences::default()
        .with_text_scale(body.pointSize() as f32 / 13.)
        .with_coarse_pointer(false);
    let language = NSLocale::preferredLanguages().firstObject();
    match language.and_then(|tag| TextDirection::from_locale(&tag.to_string())) {
        Some(direction) => preferences.with_direction(direction),
        None => preferences,
    }
}

#[cfg(target_arch = "wasm32")]
pub(crate) use web::PointerWatch;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{from_web, refresh};
    use std::{cell::RefCell, rc::Rc, sync::Arc};
    use surface_app::{Application, HostPreferences, Runtime};
    use wasm_bindgen::{closure::Closure, JsCast};
    use winit::window::Window;

    const COARSE: &str = "(pointer: coarse)";

    /// The computed size of a `font-size: medium` probe.
    fn medium_font_px(window: &web_sys::Window) -> Option<f32> {
        let document = window.document()?;
        let body = document.body()?;
        let probe = document.create_element("div").ok()?;
        probe
            .set_attribute(
                "style",
                "font-size:medium;position:absolute;visibility:hidden",
            )
            .ok()?;
        body.append_child(&probe).ok()?;
        let size = window.get_computed_style(&probe).ok().flatten();
        let size = size.and_then(|style| style.get_property_value("font-size").ok());
        probe.remove();
        size?.strip_suffix("px")?.parse().ok()
    }

    pub(super) fn read() -> HostPreferences {
        let Some(window) = web_sys::window() else {
            return HostPreferences::default();
        };
        let coarse = window.match_media(COARSE).ok().flatten();
        let page_dir = window
            .document()
            .and_then(|document| document.document_element())
            .and_then(|root| root.get_attribute("dir"))
            .unwrap_or_default();
        from_web(
            medium_font_px(&window),
            coarse.map(|query| query.matches()),
            &page_dir,
            &window.navigator().language().unwrap_or_default(),
        )
    }

    /// Follows `(pointer: coarse)` for the lifetime of the host.
    pub(crate) struct PointerWatch {
        query: web_sys::MediaQueryList,
        callback: Closure<dyn FnMut()>,
    }

    impl PointerWatch {
        pub(crate) fn new<A: Application>(
            runtime: Rc<RefCell<Runtime<A>>>,
            window: Arc<Window>,
        ) -> Option<Self> {
            let query = web_sys::window()?.match_media(COARSE).ok()??;
            let callback = Closure::wrap(Box::new(move || {
                if refresh(&mut runtime.borrow_mut()) {
                    window.request_redraw();
                }
            }) as Box<dyn FnMut()>);
            query
                .add_event_listener_with_callback("change", callback.as_ref().unchecked_ref())
                .ok()?;
            Some(Self { query, callback })
        }
    }

    impl Drop for PointerWatch {
        fn drop(&mut self) {
            let _ = self.query.remove_event_listener_with_callback(
                "change",
                self.callback.as_ref().unchecked_ref(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use surface_app::TextDirection;

    #[test]
    fn web_readings_become_preferences() {
        let large = from_web(Some(24.), Some(true), "", "ar-EG");
        assert_eq!(large.text_scale, Some(1.5));
        assert_eq!(large.coarse_pointer, Some(true));
        assert_eq!(large.direction, Some(TextDirection::RightToLeft));
        // The page's own `dir` wins over the browser language.
        let authored = from_web(None, None, "ltr", "ar-EG");
        assert_eq!(authored.text_scale, None);
        assert_eq!(authored.coarse_pointer, None);
        assert_eq!(authored.direction, Some(TextDirection::LeftToRight));
        assert_eq!(
            from_web(Some(16.), Some(false), "rtl", "en").direction,
            Some(TextDirection::RightToLeft)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_reports_a_text_scale_and_a_fine_pointer() {
        let preferences = read_macos();
        assert!(preferences.text_scale.is_some_and(|scale| scale > 0.));
        assert_eq!(preferences.coarse_pointer, Some(false));
    }
}

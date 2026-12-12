//! The page elements of one web app.
use std::borrow::Cow;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, FocusOptions, HtmlCanvasElement, HtmlElement};

fn document() -> Option<Document> {
    web_sys::window()?.document()
}

pub(crate) fn element_by_id(id: &str) -> Option<Element> {
    document()?.get_element_by_id(id)
}

/// Focus without moving the page to the element.
pub(crate) fn focus(element: &HtmlElement) -> Result<(), wasm_bindgen::JsValue> {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    element.focus_with_options(&options)
}

pub(crate) enum CanvasSource {
    Id(String),
    Element(HtmlCanvasElement),
}

impl CanvasSource {
    pub(crate) fn find(&self) -> Option<HtmlCanvasElement> {
        match self {
            Self::Id(id) => element_by_id(id)?.dyn_into().ok(),
            Self::Element(canvas) => Some(canvas.clone()),
        }
    }

    pub(crate) fn missing(&self) -> String {
        match self {
            Self::Id(id) => format!("missing canvas#{id}"),
            Self::Element(_) => "missing canvas".to_owned(),
        }
    }
}

/// False when the drawing buffer sets the size of the canvas box. The host
/// sizes the buffer from the box, so such a canvas would grow on each frame.
pub(crate) fn has_css_size(canvas: &HtmlCanvasElement) -> bool {
    let buffer = (canvas.width(), canvas.height());
    let attributes = ["width", "height"].map(|name| (name, canvas.get_attribute(name)));
    let size = || (canvas.client_width(), canvas.client_height());
    let before = size();
    canvas.set_width(buffer.0.max(1) * 2);
    canvas.set_height(buffer.1.max(1) * 2);
    let sized = size() == before;
    for (name, value) in attributes {
        let _ = match value {
            Some(value) => canvas.set_attribute(name, &value),
            None => canvas.remove_attribute(name),
        };
    }
    sized
}

/// Canvas attributes and inline styles that the host and winit change.
/// Dropping this restores them.
pub(crate) struct CanvasAttributes {
    canvas: HtmlCanvasElement,
    attributes: Vec<(&'static str, Option<String>)>,
    styles: Vec<(&'static str, String)>,
}

impl CanvasAttributes {
    /// `sized` is true when the host sets the inline size.
    pub(crate) fn save(canvas: &HtmlCanvasElement, sized: bool) -> Self {
        let attributes = ["tabindex", "alt", "data-raw-handle", "width", "height"];
        let styles: &[&'static str] = if sized {
            &["cursor", "width", "height"]
        } else {
            &["cursor"]
        };
        let style = canvas.style();
        Self {
            canvas: canvas.clone(),
            attributes: attributes
                .map(|name| (name, canvas.get_attribute(name)))
                .into(),
            styles: styles
                .iter()
                .map(|name| (*name, style.get_property_value(name).unwrap_or_default()))
                .collect(),
        }
    }
}

impl Drop for CanvasAttributes {
    fn drop(&mut self) {
        for (name, value) in &self.attributes {
            let _ = match value {
                Some(value) => self.canvas.set_attribute(name, value),
                None => self.canvas.remove_attribute(name),
            };
        }
        for (name, value) in &self.styles {
            // An empty value removes the property.
            let _ = self.canvas.style().set_property(name, value);
        }
    }
}

const ROOT: &str = "surface-accessibility";
const TEXT_INPUT: &str = "surface-text-input";

/// Element ids of one app. The first app on a page uses the plain ids.
/// Later ones, also from another wasm module, add a number.
pub(crate) struct Ids {
    suffix: String,
}

impl Ids {
    /// Ids that no element has now. Add the elements before other code runs.
    pub(crate) fn unused() -> Self {
        let mut ids = Self {
            suffix: String::new(),
        };
        let mut number = 1;
        while element_by_id(&ids.root()).is_some() || element_by_id(&ids.text_input()).is_some() {
            number += 1;
            ids.suffix = format!("-{number}");
        }
        ids
    }

    pub(crate) fn root(&self) -> String {
        format!("{ROOT}{}", self.suffix)
    }

    pub(crate) fn text_input(&self) -> String {
        format!("{TEXT_INPUT}{}", self.suffix)
    }

    /// Move plain ids inside the accessibility tree to this app. `ids` is one
    /// id or a space-separated list.
    pub(crate) fn in_tree<'a>(&self, ids: &'a str) -> Cow<'a, str> {
        if self.suffix.is_empty() {
            return Cow::Borrowed(ids);
        }
        let scoped: Vec<_> = ids
            .split(' ')
            .map(|id| match id.strip_prefix(ROOT) {
                Some(rest) => format!("{ROOT}{}{rest}", self.suffix),
                None => id.to_owned(),
            })
            .collect();
        Cow::Owned(scoped.join(" "))
    }
}

//! The DOM element that takes text input: a textarea, or an input for a
//! password field. Both live in the page; one is active and has the ID.
use crate::host_style::field_attributes;
use std::{cell::Cell, rc::Rc};
use surface::TextInputHints;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, HtmlElement, HtmlInputElement, HtmlTextAreaElement};

#[derive(Clone)]
pub(super) struct HostField {
    area: HtmlTextAreaElement,
    input: HtmlInputElement,
    secret: Rc<Cell<bool>>,
}

macro_rules! delegate {
    ($field:ident, $element:ident => $call:expr) => {
        if $field.secret.get() {
            let $element = &$field.input;
            $call
        } else {
            let $element = &$field.area;
            $call
        }
    };
}

impl HostField {
    pub(super) fn new(document: &Document, id: &str, css: &str) -> Result<Self, JsValue> {
        let area: HtmlTextAreaElement = document.create_element("textarea")?.dyn_into()?;
        let input: HtmlInputElement = document.create_element("input")?.dyn_into()?;
        area.set_id(id);
        input.set_type("password");
        let body = document.body().unwrap();
        for element in [area.unchecked_ref::<HtmlElement>(), input.unchecked_ref()] {
            element.set_tab_index(-1);
            element.set_hidden(true);
            element.set_spellcheck(false);
            element.set_attribute("autocomplete", "off")?;
            element.set_attribute("autocapitalize", "off")?;
            element.style().set_css_text(css);
            body.append_child(element)?;
        }
        Ok(Self {
            area,
            input,
            secret: Rc::default(),
        })
    }

    pub(super) fn elements(&self) -> [HtmlElement; 2] {
        [
            self.area.clone().unchecked_into(),
            self.input.clone().unchecked_into(),
        ]
    }

    pub(super) fn element(&self) -> HtmlElement {
        delegate!(self, element => element.clone().unchecked_into())
    }

    pub(super) fn is_password(&self) -> bool {
        self.secret.get()
    }

    /// Make the other element active. The caller blurs the old one first.
    pub(super) fn set_password(&self, password: bool) {
        if self.secret.get() == password {
            return;
        }
        let old = self.element();
        self.secret.set(password);
        let new = self.element();
        new.set_id(&old.id());
        old.set_id("");
        old.set_hidden(true);
        // The value of the retired element must not stay in the page.
        self.area.set_value("");
        self.input.set_value("");
        for name in ["aria-describedby", "aria-invalid"] {
            if let Some(value) = old.get_attribute(name) {
                let _ = new.set_attribute(name, &value);
                let _ = old.remove_attribute(name);
            }
        }
    }

    pub(super) fn set_hints(&self, hints: Option<&TextInputHints>) {
        let element = self.element();
        let attributes = field_attributes(hints);
        let _ = element.set_attribute("inputmode", attributes.input_mode);
        match attributes.enter_key_hint {
            Some(hint) => {
                let _ = element.set_attribute("enterkeyhint", hint);
            }
            None => {
                let _ = element.remove_attribute("enterkeyhint");
            }
        }
        let _ = element.set_attribute("autocomplete", &attributes.autocomplete);
        element.set_spellcheck(attributes.spellcheck);
        if let (true, Some(input_type)) = (self.secret.get(), attributes.input_type) {
            self.input.set_type(input_type);
        }
    }

    pub(super) fn value(&self) -> String {
        delegate!(self, element => element.value())
    }
    pub(super) fn set_value(&self, value: &str) {
        delegate!(self, element => element.set_value(value))
    }
    pub(super) fn selection_start(&self) -> Result<Option<u32>, JsValue> {
        delegate!(self, element => element.selection_start())
    }
    pub(super) fn selection_end(&self) -> Result<Option<u32>, JsValue> {
        delegate!(self, element => element.selection_end())
    }
    pub(super) fn selection_direction(&self) -> Result<Option<String>, JsValue> {
        delegate!(self, element => element.selection_direction())
    }
    pub(super) fn set_selection_range_with_direction(
        &self,
        start: u32,
        end: u32,
        direction: &str,
    ) -> Result<(), JsValue> {
        delegate!(self, element => element.set_selection_range_with_direction(start, end, direction))
    }
    pub(super) fn set_read_only(&self, read_only: bool) {
        delegate!(self, element => element.set_read_only(read_only))
    }
    pub(super) fn set_attribute(&self, name: &str, value: &str) -> Result<(), JsValue> {
        self.element().set_attribute(name, value)
    }
    pub(super) fn style(&self) -> web_sys::CssStyleDeclaration {
        self.element().style()
    }
    pub(super) fn hidden(&self) -> bool {
        self.element().hidden()
    }
    pub(super) fn set_hidden(&self, hidden: bool) {
        self.element().set_hidden(hidden)
    }
    pub(super) fn blur(&self) -> Result<(), JsValue> {
        self.element().blur()
    }
    pub(super) fn remove(&self) {
        self.area.remove();
        self.input.remove();
    }
}

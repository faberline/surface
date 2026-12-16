//! Material 3 HTML checkbox component (`<surface-checkbox>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Selection state of a Material 3 checkbox.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckboxState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}

/// Options for a Material 3 HTML checkbox.
#[non_exhaustive]
pub struct CheckboxOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub value: &'a str,
    pub state: CheckboxState,
    pub disabled: bool,
    pub required: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> CheckboxOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            value: "on",
            state: CheckboxState::Unchecked,
            disabled: false,
            required: false,
            supporting_text: None,
            error: None,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    pub fn state(mut self, state: CheckboxState) -> Self {
        self.state = state;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.state = if checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        if indeterminate {
            self.state = CheckboxState::Indeterminate;
        } else if self.state == CheckboxState::Indeterminate {
            self.state = CheckboxState::Unchecked;
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn error(mut self, error: &'a str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn on_change(mut self, handler: H::Handler) -> Self {
        self.on_change = Some(handler);
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    pub fn data(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.data_attrs.push((name.into(), value.into()));
        self
    }
}

/// Build a Material 3 HTML checkbox wrapped in `<surface-checkbox class="sm-checkbox-host">`.
///
/// Returns `None` for a blank or whitespace-containing `id`, a blank `name` or
/// `label`, or invalid `data-*` attributes.
pub fn checkbox<H: Host>(options: CheckboxOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }

    let is_checked = options.state == CheckboxState::Checked;
    let is_indeterminate = options.state == CheckboxState::Indeterminate;

    // Disabled checkboxes suppress error styling and aria-invalid.
    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let has_error = active_error.is_some();
    let support_id = support_text.map(|_| format!("{}-support", options.id));

    let mut root_classes = vec!["sm-checkbox"];
    if is_indeterminate {
        root_classes.push("sm-checkbox--indeterminate");
    }
    if has_error {
        root_classes.push("sm-checkbox--error");
    }
    if options.disabled {
        root_classes.push("sm-checkbox--disabled");
    }

    let mut input = Element::new("input");
    input.push_attr("id", options.id.to_owned());
    input.push_attr("class", "sm-checkbox__input");
    input.push_attr("type", "checkbox");
    input.push_attr("name", options.name.to_owned());
    input.push_attr("value", options.value.to_owned());

    if is_checked {
        input.push_flag("checked", true);
    }
    if is_indeterminate {
        input.push_attr("aria-checked", "mixed");
        input.push_flag("data-sm-indeterminate", true);
    }
    if options.required {
        input.push_flag("required", true);
    }
    if options.disabled {
        input.push_flag("disabled", true);
    }
    if has_error {
        input.push_flag("aria-invalid", true);
    }
    if let Some(ref id) = support_id {
        input.push_attr("aria-describedby", id.clone());
    }
    if let Some(handler) = options.on_change {
        input.push_event(Event::Change, handler);
    }

    let box_el = Element::new("span")
        .attr("class", "sm-checkbox__box")
        .flag("aria-hidden", true)
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::Check),
            Some("sm-checkbox__icon sm-checkbox__icon--check"),
        ))
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::Remove),
            Some("sm-checkbox__icon sm-checkbox__icon--indeterminate"),
        ));

    let control = Element::new("span")
        .attr("class", "sm-checkbox__control")
        .child(input.into_node())
        .child(box_el.into_node());

    let label = Element::new("label")
        .attr("class", "sm-checkbox__label")
        .attr("for", options.id.to_owned())
        .text(options.label.to_owned());

    let row = Element::new("div")
        .attr("class", "sm-checkbox__row")
        .child(control.into_node())
        .child(label.into_node());

    let mut root = Element::new("div").attr("class", root_classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(row.into_node());

    if let (Some(text), Some(id)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", id)
                .attr("class", "sm-checkbox__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-checkbox")
            .attr("class", "sm-checkbox-host")
            .child(root.into_node())
            .into_node(),
    )
}

//! Material 3 HTML selection components: switch, radio / radio group, and select.

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

// ---------------------------------------------------------------------------
// Switch (<surface-switch>)
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML switch (`<input type="checkbox" role="switch">`).
#[non_exhaustive]
pub struct SwitchOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub value: &'a str,
    pub checked: bool,
    pub disabled: bool,
    pub required: bool,
    pub checked_icon: Option<IconSource>,
    pub unchecked_icon: Option<IconSource>,
    pub supporting_text: Option<&'a str>,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SwitchOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            value: "on",
            checked: false,
            disabled: false,
            required: false,
            checked_icon: None,
            unchecked_icon: None,
            supporting_text: None,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    /// Enable default Material 3 check / close icons on the switch thumb.
    pub fn icons(mut self, enabled: bool) -> Self {
        if enabled {
            self.checked_icon = Some(IconSource::Symbol(MaterialSymbol::Check));
            self.unchecked_icon = Some(IconSource::Symbol(MaterialSymbol::Close));
        } else {
            self.checked_icon = None;
            self.unchecked_icon = None;
        }
        self
    }

    pub fn checked_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.checked_icon = Some(icon.into());
        self
    }

    pub fn unchecked_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.unchecked_icon = Some(icon.into());
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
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

/// Build a Material 3 HTML switch wrapped in `<surface-switch class="sm-switch-host">`.
///
/// Returns `None` for a blank or whitespace-containing `id`, a blank `name` or
/// `label`, or invalid `data-*` attributes.
pub fn switch<H: Host>(options: SwitchOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }

    let support_text = options.supporting_text.filter(|s| !s.is_empty());
    let support_id = support_text.map(|_| format!("{}-support", options.id));
    let has_icons = options.checked_icon.is_some() || options.unchecked_icon.is_some();

    let mut root_classes = vec!["sm-switch"];
    if options.disabled {
        root_classes.push("sm-switch--disabled");
    }
    if has_icons {
        root_classes.push("sm-switch--with-icons");
    }

    let mut input = Element::new("input");
    input.push_attr("id", options.id.to_owned());
    input.push_attr("class", "sm-switch__input");
    input.push_attr("type", "checkbox");
    input.push_attr("role", "switch");
    input.push_attr("name", options.name.to_owned());
    input.push_attr("value", options.value.to_owned());

    if options.checked {
        input.push_flag("checked", true);
    }
    if options.required {
        input.push_flag("required", true);
    }
    if options.disabled {
        input.push_flag("disabled", true);
    }
    if let Some(ref id) = support_id {
        input.push_attr("aria-describedby", id.clone());
    }
    if let Some(handler) = options.on_change {
        input.push_event(Event::Change, handler);
    }

    let mut thumb = Element::new("span").attr("class", "sm-switch__thumb");
    if let Some(ref icon) = options.checked_icon {
        thumb.push_child(icon_node(icon, Some("sm-switch__icon sm-switch__icon--on")));
    }
    if let Some(ref icon) = options.unchecked_icon {
        thumb.push_child(icon_node(
            icon,
            Some("sm-switch__icon sm-switch__icon--off"),
        ));
    }

    let track = Element::new("span")
        .attr("class", "sm-switch__track")
        .flag("aria-hidden", true)
        .child(thumb.into_node());

    let control = Element::new("span")
        .attr("class", "sm-switch__control")
        .child(input.into_node())
        .child(track.into_node());

    let label = Element::new("label")
        .attr("class", "sm-switch__label")
        .attr("for", options.id.to_owned())
        .text(options.label.to_owned());

    let row = Element::new("div")
        .attr("class", "sm-switch__row")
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
                .attr("class", "sm-switch__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-switch")
            .attr("class", "sm-switch-host")
            .child(root.into_node())
            .into_node(),
    )
}

// ---------------------------------------------------------------------------
// Radio & Radio Group (<surface-radio>)
// ---------------------------------------------------------------------------

/// Layout orientation of a [`radio_group`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// A single option entry inside a [`radio_group`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RadioOption<'a> {
    pub id: &'a str,
    pub value: &'a str,
    pub label: &'a str,
    pub disabled: bool,
    pub supporting_text: Option<&'a str>,
}

impl<'a> RadioOption<'a> {
    pub fn new(id: &'a str, value: &'a str, label: &'a str) -> Self {
        Self {
            id,
            value,
            label,
            disabled: false,
            supporting_text: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }
}

/// Options for a standalone Material 3 HTML radio button (`<surface-radio>`).
#[non_exhaustive]
pub struct RadioOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub value: &'a str,
    pub label: &'a str,
    pub checked: bool,
    pub disabled: bool,
    pub required: bool,
    pub supporting_text: Option<&'a str>,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> RadioOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, value: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            value,
            label,
            checked: false,
            disabled: false,
            required: false,
            supporting_text: None,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

/// Build a single Material 3 HTML radio button wrapped in `<surface-radio class="sm-radio-host">`.
///
/// Returns `None` for an invalid `id`, blank `name`, `value`, or `label`, or
/// invalid `data-*` attributes.
pub fn radio<H: Host>(options: RadioOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.name.trim().is_empty()
        || options.value.is_empty()
        || options.label.trim().is_empty()
    {
        return None;
    }

    build_radio_node(
        options.id,
        options.name,
        options.value,
        options.label,
        options.checked,
        options.disabled,
        options.required,
        options.supporting_text,
        options.on_change,
        options.density,
        options.data_attrs,
    )
}

/// Options for a Material 3 HTML radio group (`<fieldset>` + `<legend>`).
#[non_exhaustive]
pub struct RadioGroupOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub legend: &'a str,
    pub options: Vec<RadioOption<'a>>,
    pub selected_value: Option<&'a str>,
    pub orientation: RadioOrientation,
    pub disabled: bool,
    pub required: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> RadioGroupOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, legend: &'a str) -> Self {
        Self {
            id,
            name,
            legend,
            options: Vec::new(),
            selected_value: None,
            orientation: RadioOrientation::Vertical,
            disabled: false,
            required: false,
            supporting_text: None,
            error: None,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn option(mut self, option: RadioOption<'a>) -> Self {
        self.options.push(option);
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = RadioOption<'a>>) -> Self {
        self.options.extend(options);
        self
    }

    pub fn selected_value(mut self, value: &'a str) -> Self {
        self.selected_value = Some(value);
        self
    }

    pub fn orientation(mut self, orientation: RadioOrientation) -> Self {
        self.orientation = orientation;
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

/// Build a semantic `<fieldset class="sm-radio-group">` containing Material 3
/// `<surface-radio>` items.
///
/// Returns `None` for an invalid `id`, blank `name` or `legend`, empty
/// `options`, any invalid child option, or invalid `data-*` attributes.
pub fn radio_group<H: Host>(options: RadioGroupOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.name.trim().is_empty()
        || options.legend.trim().is_empty()
        || options.options.is_empty()
    {
        return None;
    }

    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let has_error = active_error.is_some();
    let support_id = support_text.map(|_| format!("{}-support", options.id));

    let mut classes = vec!["sm-radio-group"];
    if options.orientation == RadioOrientation::Horizontal {
        classes.push("sm-radio-group--horizontal");
    }
    if has_error {
        classes.push("sm-radio-group--error");
    }
    if options.disabled {
        classes.push("sm-radio-group--disabled");
    }

    let mut fieldset = Element::new("fieldset");
    fieldset.push_attr("id", options.id.to_owned());
    fieldset.push_attr("class", classes.join(" "));
    if options.disabled {
        fieldset.push_flag("disabled", true);
    }
    if has_error {
        fieldset.push_flag("aria-invalid", true);
    }
    if let Some(ref id) = support_id {
        fieldset.push_attr("aria-describedby", id.clone());
    }
    if let Some(handler) = options.on_change {
        fieldset.push_event(Event::Change, handler);
    }
    fieldset.push_density(options.density);
    fieldset.push_data_attrs(options.data_attrs)?;

    fieldset.push_child(
        Element::new("legend")
            .attr("class", "sm-radio-group__legend")
            .text(options.legend.to_owned())
            .into_node(),
    );

    let mut items = Element::new("div").attr("class", "sm-radio-group__items");
    for (idx, opt) in options.options.into_iter().enumerate() {
        if !is_valid_id(opt.id) || opt.value.is_empty() || opt.label.trim().is_empty() {
            return None;
        }
        let checked = options.selected_value == Some(opt.value);
        let item_disabled = options.disabled || opt.disabled;
        let item_required = options.required && idx == 0;
        let node = build_radio_node(
            opt.id,
            options.name,
            opt.value,
            opt.label,
            checked,
            item_disabled,
            item_required,
            opt.supporting_text,
            None,
            None,
            Vec::new(),
        )?;
        items.push_child(node);
    }
    fieldset.push_child(items.into_node());

    if let (Some(text), Some(id)) = (support_text, support_id) {
        fieldset.push_child(
            Element::new("p")
                .attr("id", id)
                .attr("class", "sm-radio-group__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(fieldset.into_node())
}

#[allow(clippy::too_many_arguments)]
fn build_radio_node<H: Host>(
    id: &str,
    name: &str,
    value: &str,
    label: &str,
    checked: bool,
    disabled: bool,
    required: bool,
    supporting_text: Option<&str>,
    on_change: Option<H::Handler>,
    density: Option<Density>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Node<H>> {
    let support_text = supporting_text.filter(|s| !s.is_empty());
    let support_id = support_text.map(|_| format!("{id}-support"));

    let mut root_classes = vec!["sm-radio"];
    if disabled {
        root_classes.push("sm-radio--disabled");
    }

    let mut input = Element::new("input");
    input.push_attr("id", id.to_owned());
    input.push_attr("class", "sm-radio__input");
    input.push_attr("type", "radio");
    input.push_attr("name", name.to_owned());
    input.push_attr("value", value.to_owned());

    if checked {
        input.push_flag("checked", true);
    }
    if required {
        input.push_flag("required", true);
    }
    if disabled {
        input.push_flag("disabled", true);
    }
    if let Some(ref sid) = support_id {
        input.push_attr("aria-describedby", sid.clone());
    }
    if let Some(handler) = on_change {
        input.push_event(Event::Change, handler);
    }

    let circle = Element::new("span")
        .attr("class", "sm-radio__circle")
        .flag("aria-hidden", true)
        .child(
            Element::new("span")
                .attr("class", "sm-radio__dot")
                .into_node(),
        );

    let control = Element::new("span")
        .attr("class", "sm-radio__control")
        .child(input.into_node())
        .child(circle.into_node());

    let label_el = Element::new("label")
        .attr("class", "sm-radio__label")
        .attr("for", id.to_owned())
        .text(label.to_owned());

    let row = Element::new("div")
        .attr("class", "sm-radio__row")
        .child(control.into_node())
        .child(label_el.into_node());

    let mut root = Element::new("div").attr("class", root_classes.join(" "));
    root.push_density(density);
    root.push_data_attrs(data_attrs)?;
    root.push_child(row.into_node());

    if let (Some(text), Some(sid)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-radio__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-radio")
            .attr("class", "sm-radio-host")
            .child(root.into_node())
            .into_node(),
    )
}

// ---------------------------------------------------------------------------
// Select (<surface-select>)
// ---------------------------------------------------------------------------

/// Visual container style of a Material 3 select field.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectAppearance {
    #[default]
    Outlined,
    Filled,
}

impl SelectAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Outlined => "sm-select--outlined",
            Self::Filled => "sm-select--filled",
        }
    }
}

/// A native `<option>` entry inside a [`select`] component.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectOption<'a> {
    pub value: &'a str,
    pub label: &'a str,
    pub disabled: bool,
}

impl<'a> SelectOption<'a> {
    pub fn new(value: &'a str, label: &'a str) -> Self {
        Self {
            value,
            label,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Either a standalone `<option>` or an `<optgroup>` inside a [`select`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectItem<'a> {
    Option(SelectOption<'a>),
    Group {
        label: &'a str,
        disabled: bool,
        options: Vec<SelectOption<'a>>,
    },
}

/// Options for a Material 3 HTML select field (`<surface-select>`).
#[non_exhaustive]
pub struct SelectOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub appearance: SelectAppearance,
    pub items: Vec<SelectItem<'a>>,
    pub selected_value: Option<&'a str>,
    pub placeholder: Option<&'a str>,
    pub required: bool,
    pub disabled: bool,
    pub leading_icon: Option<IconSource>,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SelectOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            appearance: SelectAppearance::Outlined,
            items: Vec::new(),
            selected_value: None,
            placeholder: None,
            required: false,
            disabled: false,
            leading_icon: None,
            supporting_text: None,
            error: None,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn appearance(mut self, appearance: SelectAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn option(mut self, value: &'a str, label: &'a str) -> Self {
        self.items
            .push(SelectItem::Option(SelectOption::new(value, label)));
        self
    }

    pub fn select_option(mut self, option: SelectOption<'a>) -> Self {
        self.items.push(SelectItem::Option(option));
        self
    }

    pub fn group(
        mut self,
        label: &'a str,
        options: impl IntoIterator<Item = SelectOption<'a>>,
    ) -> Self {
        self.items.push(SelectItem::Group {
            label,
            disabled: false,
            options: options.into_iter().collect(),
        });
        self
    }

    pub fn item(mut self, item: SelectItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SelectItem<'a>>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selected_value(mut self, value: &'a str) -> Self {
        self.selected_value = Some(value);
        self
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = Some(icon.into());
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

/// Build a Material 3 HTML select wrapped in `<surface-select class="sm-select-host">`.
///
/// Returns `None` for an invalid `id`, blank `name` or `label`, an empty
/// `<optgroup>` label, any option with a blank label, or invalid `data-*`
/// attributes.
pub fn select<H: Host>(options: SelectOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }

    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let has_error = active_error.is_some();
    let support_id = support_text.map(|_| format!("{}-support", options.id));

    let mut root_classes = vec!["sm-select", options.appearance.class_name()];
    if has_error {
        root_classes.push("sm-select--error");
    }
    if options.disabled {
        root_classes.push("sm-select--disabled");
    }

    let mut select_el = Element::new("select");
    select_el.push_attr("id", options.id.to_owned());
    select_el.push_attr("class", "sm-select__control");
    select_el.push_attr("name", options.name.to_owned());
    if options.required {
        select_el.push_flag("required", true);
    }
    if options.disabled {
        select_el.push_flag("disabled", true);
    }
    if has_error {
        select_el.push_flag("aria-invalid", true);
    }
    if let Some(ref id) = support_id {
        select_el.push_attr("aria-describedby", id.clone());
    }
    if let Some(handler) = options.on_change {
        select_el.push_event(Event::Change, handler);
    }

    if let Some(placeholder) = options.placeholder.filter(|p| !p.is_empty()) {
        let mut ph = Element::new("option")
            .attr("value", "")
            .flag("disabled", true);
        if options.selected_value.is_none() {
            ph.push_flag("selected", true);
        }
        ph.push_child(Node::Text(Cow::Owned(placeholder.to_owned())));
        select_el.push_child(ph.into_node());
    }

    for item in options.items {
        match item {
            SelectItem::Option(opt) => {
                select_el.push_child(build_select_option(opt, options.selected_value)?);
            }
            SelectItem::Group {
                label,
                disabled,
                options: group_opts,
            } => {
                if label.trim().is_empty() {
                    return None;
                }
                let mut group_el = Element::new("optgroup").attr("label", label.to_owned());
                if disabled {
                    group_el.push_flag("disabled", true);
                }
                for opt in group_opts {
                    group_el.push_child(build_select_option(opt, options.selected_value)?);
                }
                select_el.push_child(group_el.into_node());
            }
        }
    }

    let mut face = Element::new("div").attr("class", "sm-select__face");
    if let Some(icon) = options.leading_icon {
        face.push_child(
            Element::new("span")
                .attr("class", "sm-select__icon")
                .child(icon_node(&icon, None))
                .into_node(),
        );
    }
    face.push_child(select_el.into_node());
    face.push_child(
        Element::new("label")
            .attr("class", "sm-select__label")
            .attr("for", options.id.to_owned())
            .text(options.label.to_owned())
            .into_node(),
    );
    face.push_child(
        Element::new("span")
            .attr("class", "sm-select__arrow")
            .flag("aria-hidden", true)
            .child(icon_node(
                &IconSource::Symbol(MaterialSymbol::ArrowDropDown),
                None,
            ))
            .into_node(),
    );
    if options.appearance == SelectAppearance::Outlined {
        face.push_child(
            Element::new("span")
                .attr("class", "sm-select__outline")
                .flag("aria-hidden", true)
                .child(
                    Element::new("span")
                        .attr("class", "sm-select__notch")
                        .text(options.label.to_owned())
                        .into_node(),
                )
                .into_node(),
        );
    }

    let mut root = Element::new("div").attr("class", root_classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(face.into_node());

    if let (Some(text), Some(id)) = (support_text, support_id) {
        root.push_child(
            Element::new("div")
                .attr("class", "sm-select__below")
                .child(
                    Element::new("p")
                        .attr("id", id)
                        .attr("class", "sm-select__support")
                        .text(text.to_owned())
                        .into_node(),
                )
                .into_node(),
        );
    }

    Some(
        Element::new("surface-select")
            .attr("class", "sm-select-host")
            .child(root.into_node())
            .into_node(),
    )
}

fn build_select_option<H: Host>(
    opt: SelectOption<'_>,
    selected_value: Option<&str>,
) -> Option<Node<H>> {
    if opt.label.trim().is_empty() {
        return None;
    }
    let mut el = Element::new("option").attr("value", opt.value.to_owned());
    if selected_value == Some(opt.value) {
        el.push_flag("selected", true);
    }
    if opt.disabled {
        el.push_flag("disabled", true);
    }
    el.push_child(Node::Text(Cow::Owned(opt.label.to_owned())));
    Some(el.into_node())
}

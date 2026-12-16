//! Material 3 Expressive and Baseline HTML button components.

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Visual container style of a Material 3 button.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonAppearance {
    Elevated,
    #[default]
    Filled,
    Tonal,
    Outlined,
    Text,
}

impl ButtonAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Elevated => "sm-button--elevated",
            Self::Filled => "sm-button--filled",
            Self::Tonal => "sm-button--tonal",
            Self::Outlined => "sm-button--outlined",
            Self::Text => "sm-button--text",
        }
    }
}

/// Expressive button size preset (`XS` through `XL`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl ButtonSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::ExtraSmall => "sm-button--extra-small",
            Self::Small => "sm-button--small",
            Self::Medium => "sm-button--medium",
            Self::Large => "sm-button--large",
            Self::ExtraLarge => "sm-button--extra-large",
        }
    }
}

/// Resting corner shape of an Expressive button (swaps when toggled on).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonShape {
    #[default]
    Round,
    Square,
}

impl ButtonShape {
    fn class_name(self) -> &'static str {
        match self {
            Self::Round => "sm-button--round",
            Self::Square => "sm-button--square",
        }
    }
}

/// Decorative icon placed before or after the button label.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ButtonIcon {
    Leading(IconSource),
    Trailing(IconSource),
}

/// Form submission parameters for [`ButtonAction::Submit`].
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SubmitAction {
    pub name: Option<Cow<'static, str>>,
    pub value: Option<Cow<'static, str>>,
    pub form: Option<Cow<'static, str>>,
}

impl SubmitAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn name(mut self, name: impl Into<Cow<'static, str>>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn value(mut self, value: impl Into<Cow<'static, str>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn form(mut self, form: impl Into<Cow<'static, str>>) -> Self {
        self.form = Some(form.into());
        self
    }
}

/// The single action performed by a Material button.
#[non_exhaustive]
pub enum ButtonAction<H: Host> {
    /// Native `<button type="submit">` that works without JavaScript.
    Submit(SubmitAction),
    /// Native `<a href="...">` link that works without JavaScript.
    Link(Href),
    /// Native `<button type="button">` bound to a host click handler.
    Command(H::Handler),
}

/// Options for an Expressive Material 3 button.
#[non_exhaustive]
pub struct ButtonOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub appearance: ButtonAppearance,
    pub size: ButtonSize,
    pub shape: ButtonShape,
    pub disabled: bool,
    /// Toggle state (`aria-pressed`). Invalid on Text buttons and Links.
    pub checked: Option<bool>,
    pub icon: Option<ButtonIcon>,
    pub action: ButtonAction<H>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ButtonOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: ButtonAction<H>) -> Self {
        Self {
            id,
            label,
            accessible_name: None,
            appearance: ButtonAppearance::Filled,
            size: ButtonSize::Small,
            shape: ButtonShape::Round,
            disabled: false,
            checked: None,
            icon: None,
            action,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    pub fn appearance(mut self, appearance: ButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Alias for [`Self::checked`] for toggle buttons.
    pub fn selected(self, selected: bool) -> Self {
        self.checked(selected)
    }

    pub fn icon(mut self, icon: ButtonIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(ButtonIcon::Leading(icon.into()));
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(ButtonIcon::Trailing(icon.into()));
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

/// Options for a Baseline Material 3 button.
#[non_exhaustive]
pub struct BaselineButtonOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub appearance: ButtonAppearance,
    pub disabled: bool,
    pub icon: Option<ButtonIcon>,
    pub action: ButtonAction<H>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> BaselineButtonOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: ButtonAction<H>) -> Self {
        Self {
            id,
            label,
            accessible_name: None,
            appearance: ButtonAppearance::Filled,
            disabled: false,
            icon: None,
            action,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    pub fn appearance(mut self, appearance: ButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, icon: ButtonIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(ButtonIcon::Leading(icon.into()));
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(ButtonIcon::Trailing(icon.into()));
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

/// Build an Expressive Material 3 button wrapped in `<surface-button class="sm-button-host">`.
///
/// Returns `None` for a blank or whitespace-containing `id`, a blank `label`,
/// a `Text` button with `checked`, a `Link` with `checked`, or invalid `form`/`data-*` attributes.
pub fn button<H: Host>(options: ButtonOptions<'_, H>) -> Option<Node<H>> {
    if options.checked.is_some()
        && (options.appearance == ButtonAppearance::Text
            || matches!(options.action, ButtonAction::Link(_)))
    {
        return None;
    }

    let class = format!(
        "sm-button {} {} {}",
        options.appearance.class_name(),
        options.size.class_name(),
        options.shape.class_name(),
    );

    build_button(
        options.id,
        options.label,
        options.accessible_name,
        class,
        options.disabled,
        options.checked,
        options.icon,
        options.action,
        options.density,
        options.data_attrs,
    )
}

/// Build a Baseline Material 3 button wrapped in `<surface-button class="sm-button-host">`.
///
/// Returns `None` for a blank or whitespace-containing `id`, a blank `label`,
/// or invalid `form`/`data-*` attributes.
pub fn baseline_button<H: Host>(options: BaselineButtonOptions<'_, H>) -> Option<Node<H>> {
    let class = format!(
        "sm-button {} sm-button--baseline",
        options.appearance.class_name(),
    );

    build_button(
        options.id,
        options.label,
        options.accessible_name,
        class,
        options.disabled,
        None,
        options.icon,
        options.action,
        options.density,
        options.data_attrs,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_button<H: Host>(
    id: &str,
    label: &str,
    accessible_name: Option<&str>,
    class: String,
    disabled: bool,
    checked: Option<bool>,
    icon: Option<ButtonIcon>,
    action: ButtonAction<H>,
    density: Option<Density>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Node<H>> {
    if !is_valid_id(id) || label.trim().is_empty() {
        return None;
    }

    let is_link = matches!(action, ButtonAction::Link(_));
    let mut el = Element::new(if is_link { "a" } else { "button" });

    // Strict attribute order per docs/material-web/button.md:
    // id, type, href, name, value, form, class, ARIA, disabled, data-*
    el.push_attr("id", id.to_owned());

    match action {
        ButtonAction::Submit(submit) => {
            el.push_attr("type", "submit");
            if let Some(name) = submit.name {
                if !name.is_empty() {
                    el.push_attr("name", name);
                }
            }
            if let Some(value) = submit.value {
                el.push_attr("value", value);
            }
            if let Some(form) = submit.form {
                if !is_valid_id(&form) {
                    return None;
                }
                el.push_attr("form", form);
            }
        }
        ButtonAction::Link(href) => {
            if !disabled {
                el.push_attr("href", href.into_string());
            }
        }
        ButtonAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    el.push_attr("class", class);

    if is_link && disabled {
        el.push_attr("role", "link");
    }

    if let Some(name) = accessible_name {
        if !name.trim().is_empty() {
            el.push_attr("aria-label", name.to_owned());
        }
    }

    if let Some(pressed) = checked {
        el.push_flag("aria-pressed", pressed);
    }

    if is_link && disabled {
        el.push_flag("aria-disabled", true);
    }

    if !is_link && disabled {
        el.push_flag("disabled", true);
    }

    el.push_density(density);
    el.push_data_attrs(data_attrs)?;

    let label_node = Element::new("span")
        .attr("class", "sm-button__label")
        .text(label.to_owned())
        .into_node();

    match icon {
        Some(ButtonIcon::Leading(src)) => {
            el.push_child(icon_node(&src, Some("sm-button__icon")));
            el.push_child(label_node);
        }
        Some(ButtonIcon::Trailing(src)) => {
            el.push_child(label_node);
            el.push_child(icon_node(&src, Some("sm-button__icon")));
        }
        None => {
            el.push_child(label_node);
        }
    }

    Some(
        Element::new("surface-button")
            .attr("class", "sm-button-host")
            .child(el.into_node())
            .into_node(),
    )
}

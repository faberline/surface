//! Material 3 Expressive HTML button group component (`<surface-button-group>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::Density;

use crate::button::{ButtonAction, ButtonSize};
use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Visual layout variant of a Material 3 Expressive button group.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonGroupKind {
    #[default]
    Standard,
    Connected,
}

impl ButtonGroupKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Standard => "sm-button-group--standard",
            Self::Connected => "sm-button-group--connected",
        }
    }
}

/// Selection management mode for a [`button_group`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonGroupSelection {
    #[default]
    None,
    Single,
    Multiple,
}

impl ButtonGroupSelection {
    fn data_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

/// A single button entry inside a [`button_group`].
#[non_exhaustive]
pub struct ButtonGroupItem<'a, H: Host> {
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub icon: Option<IconSource>,
    pub selected: bool,
    pub disabled: bool,
    pub action: ButtonAction<H>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ButtonGroupItem<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: ButtonAction<H>) -> Self {
        Self {
            id,
            label: Some(label),
            accessible_name: None,
            icon: None,
            selected: false,
            disabled: false,
            action,
            data_attrs: Vec::new(),
        }
    }

    pub fn icon_only(
        id: &'a str,
        accessible_name: &'a str,
        icon: impl Into<IconSource>,
        action: ButtonAction<H>,
    ) -> Self {
        Self {
            id,
            label: None,
            accessible_name: Some(accessible_name),
            icon: Some(icon.into()),
            selected: false,
            disabled: false,
            action,
            data_attrs: Vec::new(),
        }
    }

    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

/// Options for a Material 3 Expressive HTML button group (`<surface-button-group>`).
#[non_exhaustive]
pub struct ButtonGroupOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: ButtonGroupKind,
    pub size: ButtonSize,
    pub selection: ButtonGroupSelection,
    pub items: Vec<ButtonGroupItem<'a, H>>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ButtonGroupOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: ButtonGroupKind::Standard,
            size: ButtonSize::Small,
            selection: ButtonGroupSelection::None,
            items: Vec::new(),
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: ButtonGroupKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn selection(mut self, selection: ButtonGroupSelection) -> Self {
        self.selection = selection;
        self
    }

    pub fn item(mut self, item: ButtonGroupItem<'a, H>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ButtonGroupItem<'a, H>>) -> Self {
        self.items.extend(items);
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

fn size_class(size: ButtonSize) -> &'static str {
    match size {
        ButtonSize::ExtraSmall => "sm-button-group--extra-small",
        ButtonSize::Small => "sm-button-group--small",
        ButtonSize::Medium => "sm-button-group--medium",
        ButtonSize::Large => "sm-button-group--large",
        ButtonSize::ExtraLarge => "sm-button-group--extra-large",
    }
}

/// Build a Material 3 Expressive button group wrapped in `<surface-button-group class="sm-button-group-host">`.
///
/// Returns `None` for an invalid `id`, blank `label`, fewer than 2 items,
/// duplicate or invalid item IDs, unnamed items, or invalid `form` / `data-*`
/// attributes.
pub fn button_group<H: Host>(options: ButtonGroupOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() || options.items.len() < 2 {
        return None;
    }

    let mut seen_ids = HashSet::with_capacity(options.items.len());
    for item in &options.items {
        if !is_valid_id(item.id) || !seen_ids.insert(item.id) {
            return None;
        }
        let has_label = item.label.is_some_and(|l| !l.trim().is_empty());
        let has_a11y_icon = item.icon.is_some()
            && item
                .accessible_name
                .is_some_and(|n| !n.trim().is_empty());
        if !has_label && !has_a11y_icon {
            return None;
        }
    }

    let roving_index = options
        .items
        .iter()
        .position(|i| i.selected && !i.disabled)
        .or_else(|| options.items.iter().position(|i| !i.disabled));

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!(
                "sm-button-group {} {}",
                options.kind.class_name(),
                size_class(options.size),
            ),
        )
        .attr("role", "group")
        .attr("aria-label", options.label.to_owned());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    for (idx, item) in options.items.into_iter().enumerate() {
        let is_link = matches!(item.action, ButtonAction::Link(_));
        let mut classes = vec!["sm-button-group__item"];
        if item.selected {
            classes.push("sm-button-group__item--selected");
        }
        let label_text = item.label.filter(|l| !l.trim().is_empty());
        if label_text.is_none() {
            classes.push("sm-button-group__item--icon-only");
        }

        let mut el = Element::new(if is_link { "a" } else { "button" })
            .attr("id", item.id.to_owned());
        match item.action {
            ButtonAction::Submit(submit) => {
                el.push_attr("type", "submit");
                apply_submit_attrs(&mut el, submit)?;
            }
            ButtonAction::Link(href) => {
                if !item.disabled {
                    el.push_attr("href", href.into_string());
                }
            }
            ButtonAction::Command(handler) => {
                el.push_attr("type", "button");
                el.push_event(Event::Click, handler);
            }
        }

        el.push_attr("class", classes.join(" "));
        if is_link && item.disabled {
            el.push_attr("role", "link");
            el.push_flag("aria-disabled", true);
        }
        if let Some(a11y) = item.accessible_name.filter(|s| !s.trim().is_empty()) {
            el.push_attr("aria-label", a11y.to_owned());
        }
        if !is_link && options.selection != ButtonGroupSelection::None {
            el.push_flag("aria-pressed", item.selected);
        }
        if !is_link && item.disabled {
            el.push_flag("disabled", true);
        }
        el.push_attr(
            "tabindex",
            if roving_index == Some(idx) { "0" } else { "-1" },
        );
        el.push_data_attrs(item.data_attrs)?;

        if let Some(icon) = item.icon {
            el.push_child(icon_node(&icon, Some("sm-button-group__icon")));
        }
        if let Some(label) = label_text {
            el.push_child(
                Element::new("span")
                    .attr("class", "sm-button-group__label")
                    .text(label.to_owned())
                    .into_node(),
            );
        }

        root.push_child(el.into_node());
    }

    Some(
        Element::new("surface-button-group")
            .attr("class", "sm-button-group-host")
            .attr("data-sm-selection", options.selection.data_value())
            .child(root.into_node())
            .into_node(),
    )
}

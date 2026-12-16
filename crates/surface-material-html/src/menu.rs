//! Material 3 HTML menu component (`<surface-menu>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::button::SubmitAction;
use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Placement of the menu popup relative to its trigger.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuPlacement {
    #[default]
    BottomStart,
    BottomEnd,
    TopStart,
    TopEnd,
}

impl MenuPlacement {
    pub(crate) fn class_name(self) -> &'static str {
        match self {
            Self::BottomStart => "sm-menu--bottom-start",
            Self::BottomEnd => "sm-menu--bottom-end",
            Self::TopStart => "sm-menu--top-start",
            Self::TopEnd => "sm-menu--top-end",
        }
    }

    pub(crate) fn data_value(self) -> &'static str {
        match self {
            Self::BottomStart => "bottom-start",
            Self::BottomEnd => "bottom-end",
            Self::TopStart => "top-start",
            Self::TopEnd => "top-end",
        }
    }
}

/// Action performed by a menu item.
#[non_exhaustive]
pub enum MenuItemAction<H: Host> {
    /// Navigation link (`<a role="menuitem">`).
    Link(Href),
    /// Form submit button (`<button type="submit" role="menuitem">`).
    Submit(SubmitAction),
    /// Command button (`<button type="button" role="menuitem">`) with a click handler.
    Command(H::Handler),
}

/// A single actionable item in a Material 3 menu.
#[non_exhaustive]
pub struct MenuItem<'a, H: Host> {
    pub label: &'a str,
    pub action: MenuItemAction<H>,
    pub leading_icon: Option<IconSource>,
    pub trailing_icon: Option<IconSource>,
    pub trailing_text: Option<&'a str>,
    pub disabled: bool,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> MenuItem<'a, H> {
    pub fn new(label: &'a str, action: MenuItemAction<H>) -> Self {
        Self {
            label,
            action,
            leading_icon: None,
            trailing_icon: None,
            trailing_text: None,
            disabled: false,
            data_attrs: Vec::new(),
        }
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    pub fn trailing_text(mut self, text: &'a str) -> Self {
        self.trailing_text = Some(text);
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

/// An entry in a Material 3 menu: either an item or a horizontal divider.
#[non_exhaustive]
pub enum MenuEntry<'a, H: Host> {
    Item(MenuItem<'a, H>),
    Divider,
}

/// Options for a Material 3 HTML menu (`<surface-menu>`).
#[non_exhaustive]
pub struct MenuOptions<'a, H: Host> {
    pub id: &'a str,
    pub trigger: H::Slot,
    pub label: Option<&'a str>,
    pub entries: Vec<MenuEntry<'a, H>>,
    pub open: bool,
    pub placement: MenuPlacement,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> MenuOptions<'a, H> {
    pub fn new(id: &'a str, trigger: H::Slot) -> Self {
        Self {
            id,
            trigger,
            label: None,
            entries: Vec::new(),
            open: false,
            placement: MenuPlacement::BottomStart,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn item(mut self, item: MenuItem<'a, H>) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    pub fn divider(mut self) -> Self {
        self.entries.push(MenuEntry::Divider);
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = MenuEntry<'a, H>>) -> Self {
        self.entries.extend(entries);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placement(mut self, placement: MenuPlacement) -> Self {
        self.placement = placement;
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

/// Build a Material 3 HTML menu wrapped in `<surface-menu class="sm-menu-host">`.
///
/// Returns `None` for an invalid `id`, an empty `entries` list (or no items),
/// any item with a blank label, or invalid `form` / `data-*` attributes.
pub fn menu<H: Host>(options: MenuOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) {
        return None;
    }
    let has_item = options
        .entries
        .iter()
        .any(|entry| matches!(entry, MenuEntry::Item(_)));
    if !has_item {
        return None;
    }

    let list_id = format!("{}-list", options.id);
    let menu_label = options
        .label
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Menu");

    let mut root_classes = vec!["sm-menu", options.placement.class_name()];
    if options.open {
        root_classes.push("sm-menu--open");
    }

    let mut list = Element::new("div")
        .attr("id", list_id)
        .attr("class", "sm-menu__list")
        .attr("role", "menu")
        .attr("aria-label", menu_label.to_owned());
    if !options.open {
        list.push_flag("hidden", true);
    }

    for entry in options.entries {
        match entry {
            MenuEntry::Divider => {
                list.push_child(
                    Element::new("hr")
                        .attr("class", "sm-menu__divider")
                        .attr("role", "separator")
                        .into_node(),
                );
            }
            MenuEntry::Item(item) => {
                list.push_child(build_menu_item(item)?);
            }
        }
    }

    let trigger = Element::new("div")
        .attr("class", "sm-menu__trigger")
        .flag("data-sm-menu-trigger", true)
        .child(Node::Slot(options.trigger));

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", root_classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(trigger.into_node());
    root.push_child(list.into_node());

    Some(
        Element::new("surface-menu")
            .attr("class", "sm-menu-host")
            .child(root.into_node())
            .into_node(),
    )
}

pub(crate) fn build_menu_item<H: Host>(item: MenuItem<'_, H>) -> Option<Node<H>> {
    if item.label.trim().is_empty() {
        return None;
    }

    let is_link = matches!(item.action, MenuItemAction::Link(_));
    let mut el = Element::new(if is_link { "a" } else { "button" });
    el.push_attr("class", "sm-menu__item");
    el.push_attr("role", "menuitem");
    el.push_attr("tabindex", "-1");

    match item.action {
        MenuItemAction::Link(href) => {
            if !item.disabled {
                el.push_attr("href", href.into_string());
            }
        }
        MenuItemAction::Submit(submit) => {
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
        MenuItemAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    if item.disabled {
        if is_link {
            el.push_flag("aria-disabled", true);
        } else {
            el.push_flag("disabled", true);
        }
    }

    el.push_data_attrs(item.data_attrs)?;

    if let Some(icon) = item.leading_icon {
        el.push_child(icon_node(
            &icon,
            Some("sm-menu__item-icon sm-menu__item-icon--leading"),
        ));
    }

    el.push_child(
        Element::new("span")
            .attr("class", "sm-menu__item-label")
            .text(item.label.to_owned())
            .into_node(),
    );

    if let Some(trailing) = item.trailing_text.filter(|s| !s.is_empty()) {
        el.push_child(
            Element::new("span")
                .attr("class", "sm-menu__item-trailing-text")
                .text(trailing.to_owned())
                .into_node(),
        );
    }

    if let Some(icon) = item.trailing_icon {
        el.push_child(icon_node(
            &icon,
            Some("sm-menu__item-icon sm-menu__item-icon--trailing"),
        ));
    }

    Some(el.into_node())
}

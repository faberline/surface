//! Material 3 Expressive HTML split button component (`<surface-split-button>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::{ButtonAction, ButtonSize};
use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::menu::{build_menu_item, MenuEntry, MenuItem, MenuPlacement};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Visual container style of a Material 3 split button.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitButtonAppearance {
    Elevated,
    #[default]
    Filled,
    Tonal,
    Outlined,
}

impl SplitButtonAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Elevated => "sm-split-button--elevated",
            Self::Filled => "sm-split-button--filled",
            Self::Tonal => "sm-split-button--tonal",
            Self::Outlined => "sm-split-button--outlined",
        }
    }
}

/// Options for a Material 3 HTML split button (`<surface-split-button>`).
#[non_exhaustive]
pub struct SplitButtonOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub action: ButtonAction<H>,
    pub menu_label: &'a str,
    pub entries: Vec<MenuEntry<'a, H>>,
    pub appearance: SplitButtonAppearance,
    pub size: ButtonSize,
    pub icon: Option<IconSource>,
    pub open: bool,
    pub disabled: bool,
    pub placement: MenuPlacement,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SplitButtonOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: ButtonAction<H>) -> Self {
        Self {
            id,
            label,
            action,
            menu_label: "More options",
            entries: Vec::new(),
            appearance: SplitButtonAppearance::Filled,
            size: ButtonSize::Small,
            icon: None,
            open: false,
            disabled: false,
            placement: MenuPlacement::BottomEnd,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn menu_label(mut self, label: &'a str) -> Self {
        self.menu_label = label;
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

    pub fn appearance(mut self, appearance: SplitButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

fn size_class(size: ButtonSize) -> &'static str {
    match size {
        ButtonSize::ExtraSmall => "sm-split-button--extra-small",
        ButtonSize::Small => "sm-split-button--small",
        ButtonSize::Medium => "sm-split-button--medium",
        ButtonSize::Large => "sm-split-button--large",
        ButtonSize::ExtraLarge => "sm-split-button--extra-large",
    }
}

/// Build a Material 3 Expressive split button wrapped in `<surface-split-button class="sm-split-button-host">`.
///
/// Combines a primary leading action button, a trailing menu disclosure trigger,
/// and an anchored `[role="menu"]` popup.
///
/// Returns `None` for an invalid `id`, blank `label` or `menu_label`, no menu
/// items, any invalid menu item, or invalid `form` / `data-*` attributes.
pub fn split_button<H: Host>(options: SplitButtonOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || options.menu_label.trim().is_empty()
    {
        return None;
    }
    let has_item = options
        .entries
        .iter()
        .any(|entry| matches!(entry, MenuEntry::Item(_)));
    if !has_item {
        return None;
    }

    let menu_id = format!("{}-menu", options.id);
    let is_link = matches!(options.action, ButtonAction::Link(_));

    let mut leading = Element::new(if is_link { "a" } else { "button" })
        .attr("id", format!("{}-leading", options.id));
    match options.action {
        ButtonAction::Submit(submit) => {
            leading.push_attr("type", "submit");
            apply_submit_attrs(&mut leading, submit)?;
        }
        ButtonAction::Link(href) => {
            if !options.disabled {
                leading.push_attr("href", href.into_string());
            }
        }
        ButtonAction::Command(handler) => {
            leading.push_attr("type", "button");
            leading.push_event(Event::Click, handler);
        }
    }
    leading.push_attr("class", "sm-split-button__leading");
    if is_link && options.disabled {
        leading.push_attr("role", "link");
        leading.push_flag("aria-disabled", true);
    } else if !is_link && options.disabled {
        leading.push_flag("disabled", true);
    }
    if let Some(icon) = options.icon {
        leading.push_child(icon_node(&icon, Some("sm-split-button__icon")));
    }
    leading.push_child(
        Element::new("span")
            .attr("class", "sm-split-button__label")
            .text(options.label.to_owned())
            .into_node(),
    );

    let mut trailing = Element::new("button")
        .attr("id", format!("{}-trailing", options.id))
        .attr("type", "button")
        .attr("class", "sm-split-button__trailing")
        .attr("aria-label", options.menu_label.to_owned())
        .attr("aria-haspopup", "menu")
        .flag("aria-expanded", options.open)
        .attr("aria-controls", menu_id.clone())
        .flag("data-sm-split-trigger", true);
    if options.disabled {
        trailing.push_flag("disabled", true);
    }
    trailing.push_child(icon_node(
        &IconSource::Symbol(MaterialSymbol::KeyboardArrowDown),
        Some("sm-split-button__chevron"),
    ));

    let mut list = Element::new("div")
        .attr("id", menu_id)
        .attr("class", "sm-menu__list sm-split-button__menu")
        .attr("role", "menu")
        .attr("aria-label", options.menu_label.to_owned());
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

    let mut root_classes = vec![
        "sm-split-button",
        options.appearance.class_name(),
        size_class(options.size),
        options.placement.class_name(),
    ];
    if options.open {
        root_classes.push("sm-split-button--open");
    }
    if options.disabled {
        root_classes.push("sm-split-button--disabled");
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", root_classes.join(" "))
        .attr("data-sm-placement", options.placement.data_value());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    let segments = Element::new("div")
        .attr("class", "sm-split-button__segments")
        .child(leading.into_node())
        .child(trailing.into_node());
    root.push_child(segments.into_node());
    root.push_child(list.into_node());

    Some(
        Element::new("surface-split-button")
            .attr("class", "sm-split-button-host")
            .child(root.into_node())
            .into_node(),
    )
}

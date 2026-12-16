//! Material 3 HTML Floating Action Button (FAB), Extended FAB, and FAB Menu
//! (`<surface-fab-menu>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::ButtonAction;
use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Color palette role for Material 3 FABs, Extended FABs, and FAB Menus.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FabPalette {
    #[default]
    PrimaryContainer,
    Primary,
    SecondaryContainer,
    Secondary,
    TertiaryContainer,
    Tertiary,
    Surface,
}

impl FabPalette {
    fn class_name(self) -> &'static str {
        match self {
            Self::PrimaryContainer => "sm-fab--primary-container",
            Self::Primary => "sm-fab--primary",
            Self::SecondaryContainer => "sm-fab--secondary-container",
            Self::Secondary => "sm-fab--secondary",
            Self::TertiaryContainer => "sm-fab--tertiary-container",
            Self::Tertiary => "sm-fab--tertiary",
            Self::Surface => "sm-fab--surface",
        }
    }
}

/// Size preset for a Material 3 FAB or Extended FAB.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FabSize {
    Small,
    #[default]
    Standard,
    Medium,
    Large,
}

impl FabSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::Small => "sm-fab--small",
            Self::Standard => "sm-fab--standard",
            Self::Medium => "sm-fab--medium",
            Self::Large => "sm-fab--large",
        }
    }
}

// ---------------------------------------------------------------------------
// FAB
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML Floating Action Button.
#[non_exhaustive]
pub struct FabOptions<'a, H: Host> {
    pub id: &'a str,
    pub accessible_name: &'a str,
    pub icon: IconSource,
    pub action: ButtonAction<H>,
    pub size: FabSize,
    pub palette: FabPalette,
    pub lowered: bool,
    pub disabled: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> FabOptions<'a, H> {
    pub fn new(
        id: &'a str,
        accessible_name: &'a str,
        icon: impl Into<IconSource>,
        action: ButtonAction<H>,
    ) -> Self {
        Self {
            id,
            accessible_name,
            icon: icon.into(),
            action,
            size: FabSize::Standard,
            palette: FabPalette::PrimaryContainer,
            lowered: false,
            disabled: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }

    pub fn palette(mut self, palette: FabPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn lowered(mut self, lowered: bool) -> Self {
        self.lowered = lowered;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

/// Build a Material 3 Floating Action Button (`<button>` or `<a>`).
///
/// Returns `None` for an invalid `id`, blank `accessible_name`, or invalid
/// `form` / `data-*` attributes.
pub fn fab<H: Host>(options: FabOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.accessible_name.trim().is_empty() {
        return None;
    }

    let is_link = matches!(options.action, ButtonAction::Link(_));
    let mut classes = vec![
        "sm-fab",
        options.size.class_name(),
        options.palette.class_name(),
    ];
    if options.lowered {
        classes.push("sm-fab--lowered");
    }

    let mut el = Element::new(if is_link { "a" } else { "button" })
        .attr("id", options.id.to_owned());
    match options.action {
        ButtonAction::Submit(submit) => {
            el.push_attr("type", "submit");
            apply_submit_attrs(&mut el, submit)?;
        }
        ButtonAction::Link(href) => {
            if !options.disabled {
                el.push_attr("href", href.into_string());
            }
        }
        ButtonAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    el.push_attr("class", classes.join(" "));
    if is_link && options.disabled {
        el.push_attr("role", "link");
        el.push_flag("aria-disabled", true);
    } else if !is_link && options.disabled {
        el.push_flag("disabled", true);
    }
    el.push_attr("aria-label", options.accessible_name.to_owned());
    el.push_density(options.density);
    el.push_data_attrs(options.data_attrs)?;
    el.push_child(icon_node(&options.icon, Some("sm-fab__icon")));
    Some(el.into_node())
}

// ---------------------------------------------------------------------------
// Extended FAB
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML Extended FAB.
#[non_exhaustive]
pub struct ExtendedFabOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub action: ButtonAction<H>,
    pub icon: Option<IconSource>,
    pub size: FabSize,
    pub palette: FabPalette,
    pub expanded: bool,
    pub lowered: bool,
    pub disabled: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ExtendedFabOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: ButtonAction<H>) -> Self {
        Self {
            id,
            label,
            action,
            icon: None,
            size: FabSize::Standard,
            palette: FabPalette::PrimaryContainer,
            expanded: true,
            lowered: false,
            disabled: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn size(mut self, size: FabSize) -> Self {
        self.size = size;
        self
    }

    pub fn palette(mut self, palette: FabPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn lowered(mut self, lowered: bool) -> Self {
        self.lowered = lowered;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

/// Build a Material 3 Extended FAB (`<button>` or `<a>`).
///
/// Returns `None` for an invalid `id`, blank `label`, collapsed state without
/// an `icon`, or invalid `form` / `data-*` attributes.
pub fn extended_fab<H: Host>(options: ExtendedFabOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() {
        return None;
    }
    if !options.expanded && options.icon.is_none() {
        return None;
    }

    let is_link = matches!(options.action, ButtonAction::Link(_));
    let mut classes = vec![
        "sm-fab",
        "sm-fab--extended",
        options.size.class_name(),
        options.palette.class_name(),
    ];
    if !options.expanded {
        classes.push("sm-fab--collapsed");
    }
    if options.lowered {
        classes.push("sm-fab--lowered");
    }

    let mut el = Element::new(if is_link { "a" } else { "button" })
        .attr("id", options.id.to_owned());
    match options.action {
        ButtonAction::Submit(submit) => {
            el.push_attr("type", "submit");
            apply_submit_attrs(&mut el, submit)?;
        }
        ButtonAction::Link(href) => {
            if !options.disabled {
                el.push_attr("href", href.into_string());
            }
        }
        ButtonAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    el.push_attr("class", classes.join(" "));
    if is_link && options.disabled {
        el.push_attr("role", "link");
        el.push_flag("aria-disabled", true);
    } else if !is_link && options.disabled {
        el.push_flag("disabled", true);
    }
    if !options.expanded {
        el.push_attr("aria-label", options.label.to_owned());
    }
    el.push_density(options.density);
    el.push_data_attrs(options.data_attrs)?;

    if let Some(icon) = options.icon {
        el.push_child(icon_node(&icon, Some("sm-fab__icon")));
    }
    let mut label_el = Element::new("span")
        .attr("class", "sm-fab__label")
        .text(options.label.to_owned());
    if !options.expanded {
        label_el.push_flag("hidden", true);
    }
    el.push_child(label_el.into_node());
    Some(el.into_node())
}

// ---------------------------------------------------------------------------
// FAB Menu (<surface-fab-menu>)
// ---------------------------------------------------------------------------

/// A single action item inside a Material 3 [`fab_menu`].
#[non_exhaustive]
pub struct FabMenuItem<'a, H: Host> {
    pub label: &'a str,
    pub icon: IconSource,
    pub action: ButtonAction<H>,
    pub disabled: bool,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> FabMenuItem<'a, H> {
    pub fn new(label: &'a str, icon: impl Into<IconSource>, action: ButtonAction<H>) -> Self {
        Self {
            label,
            icon: icon.into(),
            action,
            disabled: false,
            data_attrs: Vec::new(),
        }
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

/// Options for a Material 3 HTML expandable FAB Menu (`<surface-fab-menu>`).
#[non_exhaustive]
pub struct FabMenuOptions<'a, H: Host> {
    pub id: &'a str,
    pub accessible_name: &'a str,
    pub icon: IconSource,
    pub close_icon: IconSource,
    pub close_label: &'a str,
    pub palette: FabPalette,
    pub entries: Vec<FabMenuItem<'a, H>>,
    pub open: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> FabMenuOptions<'a, H> {
    pub fn new(
        id: &'a str,
        accessible_name: &'a str,
        icon: impl Into<IconSource>,
    ) -> Self {
        Self {
            id,
            accessible_name,
            icon: icon.into(),
            close_icon: IconSource::Symbol(MaterialSymbol::Close),
            close_label: "Close menu",
            palette: FabPalette::PrimaryContainer,
            entries: Vec::new(),
            open: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = icon.into();
        self
    }

    pub fn close_label(mut self, label: &'a str) -> Self {
        self.close_label = label;
        self
    }

    pub fn palette(mut self, palette: FabPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn entry(mut self, entry: FabMenuItem<'a, H>) -> Self {
        self.entries.push(entry);
        self
    }

    pub fn entries(mut self, entries: impl IntoIterator<Item = FabMenuItem<'a, H>>) -> Self {
        self.entries.extend(entries);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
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

/// Build a Material 3 expandable FAB menu wrapped in `<surface-fab-menu class="sm-fab-menu-host">`.
///
/// Returns `None` for an invalid `id`, blank `accessible_name` or `close_label`,
/// empty or >6 `entries`, any entry with a blank label, or invalid `form` /
/// `data-*` attributes.
pub fn fab_menu<H: Host>(options: FabMenuOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.accessible_name.trim().is_empty()
        || options.close_label.trim().is_empty()
        || !(1..=6).contains(&options.entries.len())
    {
        return None;
    }

    let list_id = format!("{}-list", options.id);
    let mut list = Element::new("ul")
        .attr("id", list_id.clone())
        .attr("class", "sm-fab-menu__list")
        .attr("role", "menu")
        .attr("aria-label", options.accessible_name.to_owned());
    if !options.open {
        list.push_flag("hidden", true);
    }

    for entry in options.entries {
        if entry.label.trim().is_empty() {
            return None;
        }
        let is_link = matches!(entry.action, ButtonAction::Link(_));
        let mut action_el = Element::new(if is_link { "a" } else { "button" })
            .attr("class", "sm-fab-menu__action")
            .attr("role", "menuitem")
            .attr("tabindex", "-1");

        match entry.action {
            ButtonAction::Submit(submit) => {
                action_el.push_attr("type", "submit");
                apply_submit_attrs(&mut action_el, submit)?;
            }
            ButtonAction::Link(href) => {
                if !entry.disabled {
                    action_el.push_attr("href", href.into_string());
                }
            }
            ButtonAction::Command(handler) => {
                action_el.push_attr("type", "button");
                action_el.push_event(Event::Click, handler);
            }
        }
        if entry.disabled {
            if is_link {
                action_el.push_flag("aria-disabled", true);
            } else {
                action_el.push_flag("disabled", true);
            }
        }
        action_el.push_data_attrs(entry.data_attrs)?;
        action_el.push_child(icon_node(&entry.icon, Some("sm-fab-menu__action-icon")));
        action_el.push_child(
            Element::new("span")
                .attr("class", "sm-fab-menu__action-label")
                .text(entry.label.to_owned())
                .into_node(),
        );

        list.push_child(
            Element::new("li")
                .attr("class", "sm-fab-menu__item")
                .attr("role", "none")
                .child(action_el.into_node())
                .into_node(),
        );
    }

    let mut open_icon_wrap = Element::new("span")
        .attr("class", "sm-fab-menu__icon-open")
        .child(icon_node(&options.icon, Some("sm-fab__icon")));
    if options.open {
        open_icon_wrap.push_flag("hidden", true);
    }
    let mut close_icon_wrap = Element::new("span")
        .attr("class", "sm-fab-menu__icon-close")
        .child(icon_node(&options.close_icon, Some("sm-fab__icon")));
    if !options.open {
        close_icon_wrap.push_flag("hidden", true);
    }

    let toggle = Element::new("button")
        .attr("type", "button")
        .attr(
            "class",
            format!(
                "sm-fab sm-fab--standard {} sm-fab-menu__toggle",
                options.palette.class_name()
            ),
        )
        .attr(
            "aria-label",
            if options.open {
                options.close_label.to_owned()
            } else {
                options.accessible_name.to_owned()
            },
        )
        .attr("aria-haspopup", "menu")
        .flag("aria-expanded", options.open)
        .attr("aria-controls", list_id)
        .flag("data-sm-fab-toggle", true)
        .attr("data-sm-open-label", options.accessible_name.to_owned())
        .attr("data-sm-close-label", options.close_label.to_owned())
        .child(open_icon_wrap.into_node())
        .child(close_icon_wrap.into_node());

    let mut root_classes = vec!["sm-fab-menu", options.palette.class_name()];
    if options.open {
        root_classes.push("sm-fab-menu--open");
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", root_classes.join(" "))
        .attr("data-sm-placement", "top-end");
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(list.into_node());
    root.push_child(toggle.into_node());

    Some(
        Element::new("surface-fab-menu")
            .attr("class", "sm-fab-menu-host")
            .child(root.into_node())
            .into_node(),
    )
}

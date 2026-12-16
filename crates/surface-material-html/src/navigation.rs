//! Material 3 HTML navigation components: top app bar, navigation rail,
//! navigation drawer (`<surface-drawer>`), and responsive app scaffold.

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Node};

// ---------------------------------------------------------------------------
// Shared Navigation Destination
// ---------------------------------------------------------------------------

/// A navigation destination link used by [`nav_rail`] and [`nav_drawer`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavDestination<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub href: Href,
    pub icon: IconSource,
    pub active_icon: Option<IconSource>,
    pub active: bool,
    /// Optional badge: `Some("")` renders a small dot; `Some("3")` renders a count pill.
    pub badge: Option<&'a str>,
    pub disabled: bool,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> NavDestination<'a> {
    pub fn new(id: &'a str, label: &'a str, href: Href, icon: impl Into<IconSource>) -> Self {
        Self {
            id,
            label,
            href,
            icon: icon.into(),
            active_icon: None,
            active: false,
            badge: None,
            disabled: false,
            data_attrs: Vec::new(),
        }
    }

    pub fn active_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.active_icon = Some(icon.into());
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn badge_dot(mut self) -> Self {
        self.badge = Some("");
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

// ---------------------------------------------------------------------------
// Top App Bar (<header class="sm-app-bar">)
// ---------------------------------------------------------------------------

/// Height and title alignment variant for [`top_app_bar`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TopAppBarAppearance {
    #[default]
    Small,
    CenterAligned,
    Medium,
    Large,
}

impl TopAppBarAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Small => "sm-app-bar--small",
            Self::CenterAligned => "sm-app-bar--center-aligned",
            Self::Medium => "sm-app-bar--medium",
            Self::Large => "sm-app-bar--large",
        }
    }
}

/// Options for a Material 3 top app bar (`<header class="sm-app-bar">`).
#[non_exhaustive]
pub struct TopAppBarOptions<'a, H: Host> {
    pub id: &'a str,
    pub title: &'a str,
    pub heading_level: u8,
    pub appearance: TopAppBarAppearance,
    pub elevated: bool,
    pub leading: Option<H::Slot>,
    pub actions: Vec<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TopAppBarOptions<'a, H> {
    pub fn new(id: &'a str, title: &'a str) -> Self {
        Self {
            id,
            title,
            heading_level: 1,
            appearance: TopAppBarAppearance::Small,
            elevated: false,
            leading: None,
            actions: Vec::new(),
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level;
        self
    }

    pub fn appearance(mut self, appearance: TopAppBarAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn elevated(mut self, elevated: bool) -> Self {
        self.elevated = elevated;
        self
    }

    pub fn leading(mut self, slot: H::Slot) -> Self {
        self.leading = Some(slot);
        self
    }

    pub fn action(mut self, slot: H::Slot) -> Self {
        self.actions.push(slot);
        self
    }

    pub fn actions(mut self, slots: impl IntoIterator<Item = H::Slot>) -> Self {
        self.actions.extend(slots);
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

/// Build a Material 3 top app bar (`<header class="sm-app-bar">`).
///
/// Returns `None` for an invalid `id`, blank `title`, `heading_level` outside
/// `1..=6`, or invalid `data-*` attributes.
pub fn top_app_bar<H: Host>(options: TopAppBarOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.title.trim().is_empty() {
        return None;
    }
    let heading_tag = heading_tag(options.heading_level)?;

    let mut classes = vec!["sm-app-bar", options.appearance.class_name()];
    if options.elevated {
        classes.push("sm-app-bar--elevated");
    }

    let mut header = Element::new("header")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "));
    header.push_density(options.density);
    header.push_data_attrs(options.data_attrs)?;

    if let Some(leading) = options.leading {
        header.push_child(
            Element::new("div")
                .attr("class", "sm-app-bar__leading")
                .child(Node::Slot(leading))
                .into_node(),
        );
    }

    header.push_child(
        Element::new(heading_tag)
            .attr("class", "sm-app-bar__title")
            .text(options.title.to_owned())
            .into_node(),
    );

    if !options.actions.is_empty() {
        let mut actions_el = Element::new("div").attr("class", "sm-app-bar__actions");
        for slot in options.actions {
            actions_el.push_child(Node::Slot(slot));
        }
        header.push_child(actions_el.into_node());
    }

    Some(header.into_node())
}

// ---------------------------------------------------------------------------
// Navigation Rail (<nav class="sm-nav-rail">)
// ---------------------------------------------------------------------------

/// Options for a Material 3 navigation rail (`<nav class="sm-nav-rail">`).
#[non_exhaustive]
pub struct NavRailOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub header: Option<H::Slot>,
    pub destinations: Vec<NavDestination<'a>>,
    pub footer: Option<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> NavRailOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            header: None,
            destinations: Vec::new(),
            footer: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn header(mut self, slot: H::Slot) -> Self {
        self.header = Some(slot);
        self
    }

    pub fn destination(mut self, destination: NavDestination<'a>) -> Self {
        self.destinations.push(destination);
        self
    }

    pub fn destinations(
        mut self,
        destinations: impl IntoIterator<Item = NavDestination<'a>>,
    ) -> Self {
        self.destinations.extend(destinations);
        self
    }

    pub fn footer(mut self, slot: H::Slot) -> Self {
        self.footer = Some(slot);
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

/// Build a Material 3 navigation rail (`<nav class="sm-nav-rail">`).
///
/// Returns `None` for an invalid `id`, blank `label`, empty `destinations`,
/// any destination with an invalid `id` or blank `label`, or invalid `data-*`
/// attributes.
pub fn nav_rail<H: Host>(options: NavRailOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || options.destinations.is_empty()
    {
        return None;
    }

    let mut nav = Element::new("nav")
        .attr("id", options.id.to_owned())
        .attr("class", "sm-nav-rail")
        .attr("aria-label", options.label.to_owned());
    nav.push_density(options.density);
    nav.push_data_attrs(options.data_attrs)?;

    if let Some(header) = options.header {
        nav.push_child(
            Element::new("div")
                .attr("class", "sm-nav-rail__header")
                .child(Node::Slot(header))
                .into_node(),
        );
    }

    let mut list = Element::new("ul").attr("class", "sm-nav-rail__list");
    for dest in options.destinations {
        if !is_valid_id(dest.id) || dest.label.trim().is_empty() {
            return None;
        }
        let mut link_classes = vec!["sm-nav-rail__link"];
        if dest.active {
            link_classes.push("sm-nav-rail__link--active");
        }
        if dest.disabled {
            link_classes.push("sm-nav-rail__link--disabled");
        }

        let mut link = Element::new("a").attr("id", dest.id.to_owned());
        if dest.disabled {
            link.push_attr("role", "link");
            link.push_flag("aria-disabled", true);
        } else {
            link.push_attr("href", dest.href.into_string());
        }
        link.push_attr("class", link_classes.join(" "));
        if dest.active {
            link.push_attr("aria-current", "page");
        }
        link.push_data_attrs(dest.data_attrs)?;

        let chosen_icon = if dest.active {
            dest.active_icon.as_ref().unwrap_or(&dest.icon)
        } else {
            &dest.icon
        };
        let mut indicator = Element::new("span")
            .attr("class", "sm-nav-rail__indicator")
            .child(icon_node(chosen_icon, Some("sm-nav-rail__icon")));

        if let Some(badge_text) = dest.badge {
            if badge_text.is_empty() {
                indicator.push_child(
                    Element::new("span")
                        .attr("class", "sm-nav-rail__badge sm-nav-rail__badge--dot")
                        .flag("aria-hidden", true)
                        .into_node(),
                );
            } else {
                indicator.push_child(
                    Element::new("span")
                        .attr("class", "sm-nav-rail__badge sm-nav-rail__badge--label")
                        .text(badge_text.to_owned())
                        .into_node(),
                );
            }
        }

        link.push_child(indicator.into_node());
        link.push_child(
            Element::new("span")
                .attr("class", "sm-nav-rail__label")
                .text(dest.label.to_owned())
                .into_node(),
        );

        list.push_child(
            Element::new("li")
                .attr("class", "sm-nav-rail__item")
                .child(link.into_node())
                .into_node(),
        );
    }
    nav.push_child(list.into_node());

    if let Some(footer) = options.footer {
        nav.push_child(
            Element::new("div")
                .attr("class", "sm-nav-rail__footer")
                .child(Node::Slot(footer))
                .into_node(),
        );
    }

    Some(nav.into_node())
}

// ---------------------------------------------------------------------------
// Navigation Drawer (<surface-drawer>)
// ---------------------------------------------------------------------------

/// Presentation mode of a Material 3 navigation drawer.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavDrawerKind {
    #[default]
    Standard,
    Modal,
}

impl NavDrawerKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Standard => "sm-drawer--standard",
            Self::Modal => "sm-drawer--modal",
        }
    }
}

/// A titled or untitled section of destinations inside a [`nav_drawer`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavDrawerSection<'a> {
    pub heading: Option<&'a str>,
    pub destinations: Vec<NavDestination<'a>>,
}

impl<'a> NavDrawerSection<'a> {
    pub fn new(destinations: impl IntoIterator<Item = NavDestination<'a>>) -> Self {
        Self {
            heading: None,
            destinations: destinations.into_iter().collect(),
        }
    }

    pub fn heading(mut self, heading: &'a str) -> Self {
        self.heading = Some(heading);
        self
    }
}

/// Options for a Material 3 navigation drawer (`<surface-drawer>`).
#[non_exhaustive]
pub struct NavDrawerOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: NavDrawerKind,
    pub open: bool,
    pub header: Option<H::Slot>,
    pub sections: Vec<NavDrawerSection<'a>>,
    pub footer: Option<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> NavDrawerOptions<'a, H> {
    /// Create a Standard navigation drawer (open by default).
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: NavDrawerKind::Standard,
            open: true,
            header: None,
            sections: Vec::new(),
            footer: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    /// Create a Modal navigation drawer (closed by default).
    pub fn modal(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: NavDrawerKind::Modal,
            open: false,
            header: None,
            sections: Vec::new(),
            footer: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: NavDrawerKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn header(mut self, slot: H::Slot) -> Self {
        self.header = Some(slot);
        self
    }

    pub fn section(mut self, section: NavDrawerSection<'a>) -> Self {
        self.sections.push(section);
        self
    }

    pub fn sections(mut self, sections: impl IntoIterator<Item = NavDrawerSection<'a>>) -> Self {
        self.sections.extend(sections);
        self
    }

    pub fn footer(mut self, slot: H::Slot) -> Self {
        self.footer = Some(slot);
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

/// Build a Material 3 navigation drawer wrapped in `<surface-drawer class="sm-drawer-host">`.
///
/// Any trigger button can toggle this drawer via `data-sm-drawer-toggle="<id>"`.
///
/// Returns `None` for an invalid `id`, blank `label`, empty `sections` (or a
/// section with no destinations), any invalid destination, or invalid `data-*`
/// attributes.
pub fn nav_drawer<H: Host>(options: NavDrawerOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() || options.sections.is_empty() {
        return None;
    }

    let mut classes = vec!["sm-drawer", options.kind.class_name()];
    if options.open {
        classes.push("sm-drawer--open");
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "))
        .flag("data-sm-open", options.open);
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    if options.kind == NavDrawerKind::Modal {
        root.push_child(
            Element::new("div")
                .attr("class", "sm-drawer__scrim")
                .flag("data-sm-drawer-close", true)
                .flag("aria-hidden", true)
                .into_node(),
        );
    }

    let mut panel = Element::new("nav")
        .attr("class", "sm-drawer__panel")
        .attr("aria-label", options.label.to_owned());
    if options.kind == NavDrawerKind::Modal {
        panel.push_flag("aria-modal", true);
    }

    if let Some(header) = options.header {
        panel.push_child(
            Element::new("div")
                .attr("class", "sm-drawer__header")
                .child(Node::Slot(header))
                .into_node(),
        );
    }

    let mut content = Element::new("div").attr("class", "sm-drawer__content");
    let section_count = options.sections.len();

    for (sec_idx, section) in options.sections.into_iter().enumerate() {
        if section.destinations.is_empty() {
            return None;
        }
        if let Some(heading) = section.heading.filter(|h| !h.trim().is_empty()) {
            content.push_child(
                Element::new("div")
                    .attr("class", "sm-drawer__section-heading")
                    .text(heading.to_owned())
                    .into_node(),
            );
        }

        let mut list = Element::new("ul").attr("class", "sm-drawer__list");
        for dest in section.destinations {
            if !is_valid_id(dest.id) || dest.label.trim().is_empty() {
                return None;
            }
            let mut link_classes = vec!["sm-drawer__link"];
            if dest.active {
                link_classes.push("sm-drawer__link--active");
            }
            if dest.disabled {
                link_classes.push("sm-drawer__link--disabled");
            }

            let mut link = Element::new("a").attr("id", dest.id.to_owned());
            if dest.disabled {
                link.push_attr("role", "link");
                link.push_flag("aria-disabled", true);
            } else {
                link.push_attr("href", dest.href.into_string());
            }
            link.push_attr("class", link_classes.join(" "));
            if dest.active {
                link.push_attr("aria-current", "page");
            }
            link.push_data_attrs(dest.data_attrs)?;

            let chosen_icon = if dest.active {
                dest.active_icon.as_ref().unwrap_or(&dest.icon)
            } else {
                &dest.icon
            };
            link.push_child(icon_node(chosen_icon, Some("sm-drawer__icon")));
            link.push_child(
                Element::new("span")
                    .attr("class", "sm-drawer__label")
                    .text(dest.label.to_owned())
                    .into_node(),
            );

            if let Some(badge_text) = dest.badge.filter(|b| !b.is_empty()) {
                link.push_child(
                    Element::new("span")
                        .attr("class", "sm-drawer__badge")
                        .text(badge_text.to_owned())
                        .into_node(),
                );
            }

            list.push_child(
                Element::new("li")
                    .attr("class", "sm-drawer__item")
                    .child(link.into_node())
                    .into_node(),
            );
        }
        content.push_child(list.into_node());

        if sec_idx + 1 < section_count {
            content.push_child(
                Element::new("hr")
                    .attr("class", "sm-drawer__divider")
                    .into_node(),
            );
        }
    }

    panel.push_child(content.into_node());

    if let Some(footer) = options.footer {
        panel.push_child(
            Element::new("div")
                .attr("class", "sm-drawer__footer")
                .child(Node::Slot(footer))
                .into_node(),
        );
    }

    root.push_child(panel.into_node());

    Some(
        Element::new("surface-drawer")
            .attr("class", "sm-drawer-host")
            .attr("data-sm-drawer-id", options.id.to_owned())
            .child(root.into_node())
            .into_node(),
    )
}

// ---------------------------------------------------------------------------
// App Scaffold (<div class="sm-scaffold">)
// ---------------------------------------------------------------------------

/// Options for a responsive Material 3 application scaffold composing
/// top app bar + rail/drawer navigation + `<main>` content slot.
#[non_exhaustive]
pub struct AppScaffoldOptions<'a, H: Host> {
    pub id: &'a str,
    pub main_id: Option<&'a str>,
    pub skip_link_label: Option<&'a str>,
    pub top_bar: Option<H::Slot>,
    pub navigation: Option<H::Slot>,
    pub main: H::Slot,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> AppScaffoldOptions<'a, H> {
    pub fn new(id: &'a str, main: H::Slot) -> Self {
        Self {
            id,
            main_id: None,
            skip_link_label: Some("Skip to main content"),
            top_bar: None,
            navigation: None,
            main,
            data_attrs: Vec::new(),
        }
    }

    pub fn main_id(mut self, main_id: &'a str) -> Self {
        self.main_id = Some(main_id);
        self
    }

    pub fn skip_link_label(mut self, label: Option<&'a str>) -> Self {
        self.skip_link_label = label;
        self
    }

    pub fn top_bar(mut self, slot: H::Slot) -> Self {
        self.top_bar = Some(slot);
        self
    }

    pub fn navigation(mut self, slot: H::Slot) -> Self {
        self.navigation = Some(slot);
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

/// Build a responsive Material 3 app scaffold (`<div class="sm-scaffold">`).
///
/// Returns `None` for an invalid `id`, invalid `main_id`, or invalid `data-*`
/// attributes.
pub fn app_scaffold<H: Host>(options: AppScaffoldOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) {
        return None;
    }
    let main_id = match options.main_id {
        Some(custom) => {
            if !is_valid_id(custom) {
                return None;
            }
            custom.to_owned()
        }
        None => format!("{}-main", options.id),
    };

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", "sm-scaffold");
    root.push_data_attrs(options.data_attrs)?;

    if let Some(skip_label) = options.skip_link_label.filter(|s| !s.trim().is_empty()) {
        root.push_child(
            Element::new("a")
                .attr("class", "sm-scaffold__skip")
                .attr("href", format!("#{main_id}"))
                .text(skip_label.to_owned())
                .into_node(),
        );
    }

    if let Some(top_bar) = options.top_bar {
        root.push_child(
            Element::new("div")
                .attr("class", "sm-scaffold__top-bar")
                .child(Node::Slot(top_bar))
                .into_node(),
        );
    }

    let mut body = Element::new("div").attr("class", "sm-scaffold__body");
    if let Some(nav) = options.navigation {
        body.push_child(
            Element::new("div")
                .attr("class", "sm-scaffold__nav")
                .child(Node::Slot(nav))
                .into_node(),
        );
    }
    body.push_child(
        Element::new("main")
            .attr("id", main_id)
            .attr("class", "sm-scaffold__main")
            .attr("tabindex", "-1")
            .child(Node::Slot(options.main))
            .into_node(),
    );

    root.push_child(body.into_node());
    Some(root.into_node())
}

fn heading_tag(level: u8) -> Option<&'static str> {
    match level {
        1 => Some("h1"),
        2 => Some("h2"),
        3 => Some("h3"),
        4 => Some("h4"),
        5 => Some("h5"),
        6 => Some("h6"),
        _ => None,
    }
}

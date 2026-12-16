//! Material 3 HTML tabs component (`<surface-tabs>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Visual style of a Material 3 tab bar.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsAppearance {
    #[default]
    Primary,
    Secondary,
}

impl TabsAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Primary => "sm-tabs--primary",
            Self::Secondary => "sm-tabs--secondary",
        }
    }
}

/// A single tab and its associated panel slot.
#[non_exhaustive]
pub struct TabItem<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub icon: Option<IconSource>,
    pub badge: Option<&'a str>,
    pub disabled: bool,
    pub panel: H::Slot,
}

impl<'a, H: Host> TabItem<'a, H> {
    pub fn new(id: &'a str, label: &'a str, panel: H::Slot) -> Self {
        Self {
            id,
            label,
            icon: None,
            badge: None,
            disabled: false,
            panel,
        }
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn badge(mut self, badge: &'a str) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Options for a Material 3 HTML tabs component (`<surface-tabs>`).
#[non_exhaustive]
pub struct TabsOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub appearance: TabsAppearance,
    pub tabs: Vec<TabItem<'a, H>>,
    pub active_index: usize,
    pub on_change: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TabsOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            appearance: TabsAppearance::Primary,
            tabs: Vec::new(),
            active_index: 0,
            on_change: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn appearance(mut self, appearance: TabsAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn tab(mut self, tab: TabItem<'a, H>) -> Self {
        self.tabs.push(tab);
        self
    }

    pub fn tabs(mut self, tabs: impl IntoIterator<Item = TabItem<'a, H>>) -> Self {
        self.tabs.extend(tabs);
        self
    }

    pub fn active_index(mut self, index: usize) -> Self {
        self.active_index = index;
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

/// Build a Material 3 HTML tabs component wrapped in `<surface-tabs class="sm-tabs-host">`.
///
/// Returns `None` for an invalid `id`, blank `label`, empty `tabs`,
/// `active_index >= tabs.len()`, duplicate or invalid tab IDs, blank tab
/// labels, or invalid `data-*` attributes.
pub fn tabs<H: Host>(options: TabsOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || options.tabs.is_empty()
        || options.active_index >= options.tabs.len()
    {
        return None;
    }

    let mut seen_tab_ids = HashSet::with_capacity(options.tabs.len());
    let mut tablist = Element::new("div")
        .attr("class", "sm-tabs__list")
        .attr("role", "tablist")
        .attr("aria-label", options.label.to_owned());
    let mut panels = Element::new("div").attr("class", "sm-tabs__panels");

    for (idx, item) in options.tabs.into_iter().enumerate() {
        if !is_valid_id(item.id) || item.label.trim().is_empty() || !seen_tab_ids.insert(item.id) {
            return None;
        }

        let is_active = idx == options.active_index;
        let tab_id = format!("{}-tab-{}", options.id, item.id);
        let panel_id = format!("{}-panel-{}", options.id, item.id);

        let mut tab_classes = vec!["sm-tabs__tab"];
        if is_active {
            tab_classes.push("sm-tabs__tab--active");
        }
        if item.icon.is_some() {
            tab_classes.push("sm-tabs__tab--with-icon");
        }

        let mut tab_btn = Element::new("button")
            .attr("id", tab_id.clone())
            .attr("type", "button")
            .attr("class", tab_classes.join(" "))
            .attr("role", "tab")
            .flag("aria-selected", is_active)
            .attr("aria-controls", panel_id.clone())
            .attr("tabindex", if is_active { "0" } else { "-1" });

        if item.disabled {
            tab_btn.push_flag("disabled", true);
        }

        if let Some(icon) = item.icon {
            tab_btn.push_child(icon_node(&icon, Some("sm-tabs__icon")));
        }

        tab_btn.push_child(
            Element::new("span")
                .attr("class", "sm-tabs__label")
                .text(item.label.to_owned())
                .into_node(),
        );

        if let Some(badge) = item.badge.filter(|b| !b.is_empty()) {
            tab_btn.push_child(
                Element::new("span")
                    .attr("class", "sm-tabs__badge")
                    .text(badge.to_owned())
                    .into_node(),
            );
        }

        tab_btn.push_child(
            Element::new("span")
                .attr("class", "sm-tabs__indicator")
                .flag("aria-hidden", true)
                .into_node(),
        );

        tablist.push_child(tab_btn.into_node());

        let mut panel_el = Element::new("div")
            .attr("id", panel_id)
            .attr("class", "sm-tabs__panel")
            .attr("role", "tabpanel")
            .attr("aria-labelledby", tab_id)
            .attr("tabindex", "0");
        if !is_active {
            panel_el.push_flag("hidden", true);
        }
        panel_el.push_child(Node::Slot(item.panel));
        panels.push_child(panel_el.into_node());
    }

    let mut root = Element::new("div").attr("id", options.id.to_owned()).attr(
        "class",
        format!("sm-tabs {}", options.appearance.class_name()),
    );
    if let Some(handler) = options.on_change {
        root.push_event(Event::Change, handler);
    }
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(tablist.into_node());
    root.push_child(panels.into_node());

    Some(
        Element::new("surface-tabs")
            .attr("class", "sm-tabs-host")
            .child(root.into_node())
            .into_node(),
    )
}

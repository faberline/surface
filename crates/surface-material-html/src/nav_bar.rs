//! Material 3 HTML Navigation Bar component (`<nav class="sm-nav-bar">`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::icon::icon_node;
use crate::navigation::NavDestination;
use crate::node::{is_valid_id, Element, Node};

/// Layout variant of a Material 3 Navigation Bar.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NavBarLayout {
    /// Bottom navigation bar with stacked icon pill + label (base 80dp).
    #[default]
    Vertical,
    /// Expressive flexible navigation bar with leading icon beside label (base 64dp).
    Horizontal,
}

impl NavBarLayout {
    fn class_name(self) -> &'static str {
        match self {
            Self::Vertical => "sm-nav-bar--vertical",
            Self::Horizontal => "sm-nav-bar--horizontal",
        }
    }
}

/// Options for a Material 3 HTML Navigation Bar (`<nav class="sm-nav-bar">`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavBarOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub layout: NavBarLayout,
    pub destinations: Vec<NavDestination<'a>>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> NavBarOptions<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            layout: NavBarLayout::Vertical,
            destinations: Vec::new(),
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn layout(mut self, layout: NavBarLayout) -> Self {
        self.layout = layout;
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

/// Build a Material 3 Navigation Bar (`<nav class="sm-nav-bar">`).
///
/// Returns `None` for an invalid `id`, blank `label`, fewer than 2 or more
/// than 6 destinations, any invalid `NavDestination`, or invalid `data-*`
/// attributes.
pub fn nav_bar<H: Host>(options: NavBarOptions<'_>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || !(2..=6).contains(&options.destinations.len())
    {
        return None;
    }

    let mut nav = Element::new("nav")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!("sm-nav-bar {}", options.layout.class_name()),
        )
        .attr("aria-label", options.label.to_owned());
    nav.push_density(options.density);
    nav.push_data_attrs(options.data_attrs)?;

    let mut list = Element::new("ul").attr("class", "sm-nav-bar__list");
    for dest in options.destinations {
        if !is_valid_id(dest.id) || dest.label.trim().is_empty() {
            return None;
        }
        let mut link_classes = vec!["sm-nav-bar__link"];
        if dest.active {
            link_classes.push("sm-nav-bar__link--active");
        }
        if dest.disabled {
            link_classes.push("sm-nav-bar__link--disabled");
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
            .attr("class", "sm-nav-bar__indicator")
            .child(icon_node(chosen_icon, Some("sm-nav-bar__icon")));

        if let Some(badge_text) = dest.badge {
            if badge_text.is_empty() {
                indicator.push_child(
                    Element::new("span")
                        .attr("class", "sm-nav-bar__badge sm-nav-bar__badge--dot")
                        .flag("aria-hidden", true)
                        .into_node(),
                );
            } else {
                indicator.push_child(
                    Element::new("span")
                        .attr("class", "sm-nav-bar__badge sm-nav-bar__badge--label")
                        .text(badge_text.to_owned())
                        .into_node(),
                );
            }
        }

        link.push_child(indicator.into_node());
        link.push_child(
            Element::new("span")
                .attr("class", "sm-nav-bar__label")
                .text(dest.label.to_owned())
                .into_node(),
        );

        list.push_child(
            Element::new("li")
                .attr("class", "sm-nav-bar__item")
                .child(link.into_node())
                .into_node(),
        );
    }

    nav.push_child(list.into_node());
    Some(nav.into_node())
}

//! Material 3 HTML Carousel component (`<surface-carousel>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Node};

/// Visual layout strategy for a Material 3 carousel.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CarouselLayout {
    #[default]
    MultiBrowse,
    Uncontained,
    Hero,
    FullScreen,
}

impl CarouselLayout {
    fn class_name(self) -> &'static str {
        match self {
            Self::MultiBrowse => "sm-carousel--multi-browse",
            Self::Uncontained => "sm-carousel--uncontained",
            Self::Hero => "sm-carousel--hero",
            Self::FullScreen => "sm-carousel--full-screen",
        }
    }
}

/// A single slide item inside a [`carousel`].
#[non_exhaustive]
pub struct CarouselItem<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub content: H::Slot,
}

impl<'a, H: Host> CarouselItem<'a, H> {
    pub fn new(id: &'a str, label: &'a str, content: H::Slot) -> Self {
        Self { id, label, content }
    }
}

/// Options for a Material 3 HTML Carousel (`<surface-carousel>`).
#[non_exhaustive]
pub struct CarouselOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub layout: CarouselLayout,
    pub items: Vec<CarouselItem<'a, H>>,
    pub show_controls: bool,
    pub prev_label: &'a str,
    pub next_label: &'a str,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> CarouselOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            layout: CarouselLayout::MultiBrowse,
            items: Vec::new(),
            show_controls: true,
            prev_label: "Previous item",
            next_label: "Next item",
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn layout(mut self, layout: CarouselLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn item(mut self, item: CarouselItem<'a, H>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = CarouselItem<'a, H>>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn show_controls(mut self, show: bool) -> Self {
        self.show_controls = show;
        self
    }

    pub fn prev_label(mut self, label: &'a str) -> Self {
        self.prev_label = label;
        self
    }

    pub fn next_label(mut self, label: &'a str) -> Self {
        self.next_label = label;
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

/// Build a Material 3 HTML Carousel wrapped in `<surface-carousel class="sm-carousel-host">`.
///
/// Returns `None` for an invalid `id`, blank `label`, empty `items`, duplicate
/// or invalid slide IDs, blank slide labels, or invalid `data-*` attributes.
pub fn carousel<H: Host>(options: CarouselOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() || options.items.is_empty() {
        return None;
    }

    let mut seen_ids = HashSet::with_capacity(options.items.len());
    let mut track = Element::new("div")
        .attr("class", "sm-carousel__track")
        .attr("role", "list");

    for (idx, item) in options.items.into_iter().enumerate() {
        if !is_valid_id(item.id) || item.label.trim().is_empty() || !seen_ids.insert(item.id) {
            return None;
        }
        let slide = Element::new("div")
            .attr("id", item.id.to_owned())
            .attr("class", "sm-carousel__item")
            .attr("role", "listitem")
            .attr("aria-roledescription", "slide")
            .attr("aria-label", item.label.to_owned())
            .attr("tabindex", if idx == 0 { "0" } else { "-1" })
            .child(Node::Slot(item.content));
        track.push_child(slide.into_node());
    }

    let mut root = Element::new("section")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!("sm-carousel {}", options.layout.class_name()),
        )
        .attr("role", "region")
        .attr("aria-roledescription", "carousel")
        .attr("aria-label", options.label.to_owned());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    if options.show_controls {
        let prev_aria = if options.prev_label.trim().is_empty() {
            "Previous item"
        } else {
            options.prev_label
        };
        let next_aria = if options.next_label.trim().is_empty() {
            "Next item"
        } else {
            options.next_label
        };
        let controls = Element::new("div")
            .attr("class", "sm-carousel__controls")
            .child(
                Element::new("button")
                    .attr("type", "button")
                    .attr("class", "sm-carousel__nav sm-carousel__nav--prev")
                    .attr("aria-label", prev_aria.to_owned())
                    .flag("data-sm-carousel-prev", true)
                    .child(icon_node(
                        &IconSource::Symbol(MaterialSymbol::ChevronLeft),
                        Some("sm-carousel__nav-icon"),
                    ))
                    .into_node(),
            )
            .child(
                Element::new("button")
                    .attr("type", "button")
                    .attr("class", "sm-carousel__nav sm-carousel__nav--next")
                    .attr("aria-label", next_aria.to_owned())
                    .flag("data-sm-carousel-next", true)
                    .child(icon_node(
                        &IconSource::Symbol(MaterialSymbol::ChevronRight),
                        Some("sm-carousel__nav-icon"),
                    ))
                    .into_node(),
            );
        root.push_child(controls.into_node());
    }

    root.push_child(track.into_node());

    Some(
        Element::new("surface-carousel")
            .attr("class", "sm-carousel-host")
            .child(root.into_node())
            .into_node(),
    )
}

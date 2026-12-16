//! Material 3 Expressive HTML Toolbar component (`<surface-toolbar>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::node::{is_valid_id, Element, Node};

/// Layout kind of a Material 3 Expressive toolbar.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolbarKind {
    #[default]
    Docked,
    Floating,
}

impl ToolbarKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Docked => "sm-toolbar--docked",
            Self::Floating => "sm-toolbar--floating",
        }
    }
}

/// Color palette of a Material 3 Expressive toolbar.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolbarPalette {
    #[default]
    Standard,
    Vibrant,
}

impl ToolbarPalette {
    fn class_name(self) -> &'static str {
        match self {
            Self::Standard => "sm-toolbar--standard",
            Self::Vibrant => "sm-toolbar--vibrant",
        }
    }
}

/// Orientation of a Material 3 toolbar (`Vertical` is only valid on `Floating`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolbarOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl ToolbarOrientation {
    fn class_name(self) -> &'static str {
        match self {
            Self::Horizontal => "sm-toolbar--horizontal",
            Self::Vertical => "sm-toolbar--vertical",
        }
    }

    fn aria_value(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Options for a Material 3 Expressive HTML toolbar (`<surface-toolbar>`).
#[non_exhaustive]
pub struct ToolbarOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: ToolbarKind,
    pub palette: ToolbarPalette,
    pub orientation: ToolbarOrientation,
    pub items: Vec<H::Slot>,
    pub fab: Option<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ToolbarOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: ToolbarKind::Docked,
            palette: ToolbarPalette::Standard,
            orientation: ToolbarOrientation::Horizontal,
            items: Vec::new(),
            fab: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: ToolbarKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn palette(mut self, palette: ToolbarPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn orientation(mut self, orientation: ToolbarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn item(mut self, slot: H::Slot) -> Self {
        self.items.push(slot);
        self
    }

    pub fn items(mut self, slots: impl IntoIterator<Item = H::Slot>) -> Self {
        self.items.extend(slots);
        self
    }

    pub fn fab(mut self, slot: H::Slot) -> Self {
        self.fab = Some(slot);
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

/// Build a Material 3 Expressive toolbar wrapped in `<surface-toolbar class="sm-toolbar-host">`.
///
/// Returns `None` for an invalid `id`, blank `label`, empty `items`,
/// `Vertical` orientation on a `Docked` toolbar, or invalid `data-*` attributes.
pub fn toolbar<H: Host>(options: ToolbarOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || options.items.is_empty()
        || (options.kind == ToolbarKind::Docked
            && options.orientation == ToolbarOrientation::Vertical)
    {
        return None;
    }

    let mut bar = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!(
                "sm-toolbar {} {} {}",
                options.kind.class_name(),
                options.palette.class_name(),
                options.orientation.class_name(),
            ),
        )
        .attr("role", "toolbar")
        .attr("aria-label", options.label.to_owned())
        .attr("aria-orientation", options.orientation.aria_value());
    bar.push_density(options.density);
    bar.push_data_attrs(options.data_attrs)?;

    for item in options.items {
        bar.push_child(Node::Slot(item));
    }

    let mut wrap = Element::new("div")
        .attr(
            "class",
            format!("sm-toolbar-wrap {}", options.orientation.class_name()),
        )
        .child(bar.into_node());

    if let Some(fab_slot) = options.fab {
        wrap.push_child(
            Element::new("div")
                .attr("class", "sm-toolbar__fab")
                .child(Node::Slot(fab_slot))
                .into_node(),
        );
    }

    Some(
        Element::new("surface-toolbar")
            .attr("class", "sm-toolbar-host")
            .child(wrap.into_node())
            .into_node(),
    )
}

//! Material 3 HTML Bottom Sheet and Side Sheet components (`<surface-sheet>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Presentation mode of a Material 3 sheet.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SheetKind {
    #[default]
    Modal,
    Standard,
}

impl SheetKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Modal => "sm-sheet--modal",
            Self::Standard => "sm-sheet--standard",
        }
    }
}

/// Logical inline edge for a Material 3 [`side_sheet`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SideSheetEdge {
    #[default]
    End,
    Start,
}

impl SideSheetEdge {
    fn class_name(self) -> &'static str {
        match self {
            Self::End => "sm-sheet--edge-end",
            Self::Start => "sm-sheet--edge-start",
        }
    }
}

/// Options for a Material 3 HTML Bottom Sheet (`<surface-sheet>`).
#[non_exhaustive]
pub struct BottomSheetOptions<'a, H: Host> {
    pub id: &'a str,
    pub headline: &'a str,
    pub kind: SheetKind,
    pub open: bool,
    pub show_drag_handle: bool,
    pub body: Option<H::Slot>,
    pub actions: Vec<H::Slot>,
    pub close_label: &'a str,
    pub close_on_backdrop: bool,
    pub density: Option<Density>,
    pub on_close: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> BottomSheetOptions<'a, H> {
    pub fn new(id: &'a str, headline: &'a str) -> Self {
        Self {
            id,
            headline,
            kind: SheetKind::Modal,
            open: false,
            show_drag_handle: true,
            body: None,
            actions: Vec::new(),
            close_label: "Close",
            close_on_backdrop: true,
            density: None,
            on_close: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn standard(id: &'a str, headline: &'a str) -> Self {
        Self {
            kind: SheetKind::Standard,
            open: true,
            ..Self::new(id, headline)
        }
    }

    pub fn kind(mut self, kind: SheetKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn show_drag_handle(mut self, show: bool) -> Self {
        self.show_drag_handle = show;
        self
    }

    pub fn body(mut self, slot: H::Slot) -> Self {
        self.body = Some(slot);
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

    pub fn close_label(mut self, label: &'a str) -> Self {
        self.close_label = label;
        self
    }

    pub fn close_on_backdrop(mut self, allow: bool) -> Self {
        self.close_on_backdrop = allow;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    pub fn on_close(mut self, handler: H::Handler) -> Self {
        self.on_close = Some(handler);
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

/// Options for a Material 3 HTML Side Sheet (`<surface-sheet>`).
#[non_exhaustive]
pub struct SideSheetOptions<'a, H: Host> {
    pub id: &'a str,
    pub headline: &'a str,
    pub kind: SheetKind,
    pub edge: SideSheetEdge,
    pub open: bool,
    pub body: Option<H::Slot>,
    pub actions: Vec<H::Slot>,
    pub close_label: &'a str,
    pub close_on_backdrop: bool,
    pub density: Option<Density>,
    pub on_close: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SideSheetOptions<'a, H> {
    pub fn new(id: &'a str, headline: &'a str) -> Self {
        Self {
            id,
            headline,
            kind: SheetKind::Modal,
            edge: SideSheetEdge::End,
            open: false,
            body: None,
            actions: Vec::new(),
            close_label: "Close",
            close_on_backdrop: true,
            density: None,
            on_close: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn standard(id: &'a str, headline: &'a str) -> Self {
        Self {
            kind: SheetKind::Standard,
            open: true,
            ..Self::new(id, headline)
        }
    }

    pub fn kind(mut self, kind: SheetKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn edge(mut self, edge: SideSheetEdge) -> Self {
        self.edge = edge;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn body(mut self, slot: H::Slot) -> Self {
        self.body = Some(slot);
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

    pub fn close_label(mut self, label: &'a str) -> Self {
        self.close_label = label;
        self
    }

    pub fn close_on_backdrop(mut self, allow: bool) -> Self {
        self.close_on_backdrop = allow;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    pub fn on_close(mut self, handler: H::Handler) -> Self {
        self.on_close = Some(handler);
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

/// Build a Material 3 HTML Bottom Sheet wrapped in `<surface-sheet class="sm-sheet-host">`.
///
/// Returns `None` for an invalid `id`, blank `headline`, or invalid `data-*` attributes.
pub fn bottom_sheet<H: Host>(options: BottomSheetOptions<'_, H>) -> Option<Node<H>> {
    build_sheet(
        options.id,
        options.headline,
        options.kind,
        "sm-sheet--bottom",
        None,
        options.open,
        options.show_drag_handle,
        options.body,
        options.actions,
        options.close_label,
        options.close_on_backdrop,
        options.density,
        options.on_close,
        options.data_attrs,
    )
}

/// Build a Material 3 HTML Side Sheet wrapped in `<surface-sheet class="sm-sheet-host">`.
///
/// Returns `None` for an invalid `id`, blank `headline`, or invalid `data-*` attributes.
pub fn side_sheet<H: Host>(options: SideSheetOptions<'_, H>) -> Option<Node<H>> {
    build_sheet(
        options.id,
        options.headline,
        options.kind,
        "sm-sheet--side",
        Some(options.edge.class_name()),
        options.open,
        false,
        options.body,
        options.actions,
        options.close_label,
        options.close_on_backdrop,
        options.density,
        options.on_close,
        options.data_attrs,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_sheet<H: Host>(
    id: &str,
    headline: &str,
    kind: SheetKind,
    position_class: &'static str,
    edge_class: Option<&'static str>,
    open: bool,
    show_drag_handle: bool,
    body: Option<H::Slot>,
    actions: Vec<H::Slot>,
    close_label: &str,
    close_on_backdrop: bool,
    density: Option<Density>,
    on_close: Option<H::Handler>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Node<H>> {
    if !is_valid_id(id) || headline.trim().is_empty() {
        return None;
    }

    let headline_id = format!("{id}-headline");
    let close_aria = if close_label.trim().is_empty() {
        "Close"
    } else {
        close_label
    };

    let mut classes = vec!["sm-sheet", position_class, kind.class_name()];
    if let Some(edge) = edge_class {
        classes.push(edge);
    }
    if open {
        classes.push("sm-sheet--open");
    }

    let tag = match kind {
        SheetKind::Modal => "dialog",
        SheetKind::Standard => "aside",
    };

    let mut root = Element::new(tag)
        .attr("id", id.to_owned())
        .attr("class", classes.join(" "))
        .attr("aria-labelledby", headline_id.clone());

    match kind {
        SheetKind::Modal => {
            if open {
                root.push_flag("open", true);
            }
            if !close_on_backdrop {
                root.push_flag("data-sm-close-on-backdrop", false);
            }
        }
        SheetKind::Standard => {
            root.push_flag("data-sm-open", open);
            if !open {
                root.push_flag("hidden", true);
            }
        }
    }

    if let Some(handler) = on_close {
        root.push_event(Event::Close, handler);
    }
    root.push_density(density);
    root.push_data_attrs(data_attrs)?;

    let mut surface = Element::new("div").attr("class", "sm-sheet__surface");
    if show_drag_handle {
        surface.push_child(
            Element::new("div")
                .attr("class", "sm-sheet__handle-wrap")
                .flag("aria-hidden", true)
                .child(
                    Element::new("span")
                        .attr("class", "sm-sheet__handle")
                        .into_node(),
                )
                .into_node(),
        );
    }

    let header = Element::new("div")
        .attr("class", "sm-sheet__header")
        .child(
            Element::new("h2")
                .attr("id", headline_id)
                .attr("class", "sm-sheet__headline")
                .text(headline.to_owned())
                .into_node(),
        )
        .child(
            Element::new("button")
                .attr("type", "button")
                .attr("class", "sm-sheet__close")
                .attr("aria-label", close_aria.to_owned())
                .flag("data-sm-sheet-close", true)
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::Close),
                    Some("sm-sheet__close-icon"),
                ))
                .into_node(),
        );
    surface.push_child(header.into_node());

    if let Some(body_slot) = body {
        surface.push_child(
            Element::new("div")
                .attr("class", "sm-sheet__body")
                .child(Node::Slot(body_slot))
                .into_node(),
        );
    }

    if !actions.is_empty() {
        let mut actions_el = Element::new("div").attr("class", "sm-sheet__actions");
        for slot in actions {
            actions_el.push_child(Node::Slot(slot));
        }
        surface.push_child(actions_el.into_node());
    }

    root.push_child(surface.into_node());

    Some(
        Element::new("surface-sheet")
            .attr("class", "sm-sheet-host")
            .attr("data-sm-sheet-id", id.to_owned())
            .child(root.into_node())
            .into_node(),
    )
}

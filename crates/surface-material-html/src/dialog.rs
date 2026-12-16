//! Material 3 HTML dialog component (`<surface-dialog>` wrapping `<dialog>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Options for a Material 3 HTML dialog (`<surface-dialog>`).
#[non_exhaustive]
pub struct DialogOptions<'a, H: Host> {
    pub id: &'a str,
    pub headline: &'a str,
    pub open: bool,
    pub icon: Option<IconSource>,
    pub supporting_text: Option<&'a str>,
    pub body: Option<H::Slot>,
    pub actions: Vec<H::Slot>,
    pub close_on_backdrop: bool,
    pub on_close: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> DialogOptions<'a, H> {
    pub fn new(id: &'a str, headline: &'a str) -> Self {
        Self {
            id,
            headline,
            open: false,
            icon: None,
            supporting_text: None,
            body: None,
            actions: Vec::new(),
            close_on_backdrop: true,
            on_close: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn body(mut self, body: H::Slot) -> Self {
        self.body = Some(body);
        self
    }

    pub fn action(mut self, action: H::Slot) -> Self {
        self.actions.push(action);
        self
    }

    pub fn actions(mut self, actions: impl IntoIterator<Item = H::Slot>) -> Self {
        self.actions.extend(actions);
        self
    }

    pub fn close_on_backdrop(mut self, allow: bool) -> Self {
        self.close_on_backdrop = allow;
        self
    }

    pub fn on_close(mut self, handler: H::Handler) -> Self {
        self.on_close = Some(handler);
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

/// Build a Material 3 HTML dialog wrapped in `<surface-dialog class="sm-dialog-host">`.
///
/// Triggers anywhere on the page can open this dialog with
/// `data-sm-dialog-open="<id>"`, and buttons inside the dialog can close it
/// with `data-sm-dialog-close`.
///
/// Returns `None` for an invalid `id`, blank `headline`, or invalid `data-*`
/// attributes.
pub fn dialog<H: Host>(options: DialogOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.headline.trim().is_empty() {
        return None;
    }

    let headline_id = format!("{}-headline", options.id);
    let supporting = options.supporting_text.filter(|s| !s.trim().is_empty());
    let supporting_id = supporting.map(|_| format!("{}-supporting", options.id));

    let mut dialog_el = Element::new("dialog");
    dialog_el.push_attr("id", options.id.to_owned());
    dialog_el.push_attr("class", "sm-dialog");
    dialog_el.push_attr("aria-labelledby", headline_id.clone());
    if let Some(ref sid) = supporting_id {
        dialog_el.push_attr("aria-describedby", sid.clone());
    }
    if options.open {
        dialog_el.push_flag("open", true);
    }
    if !options.close_on_backdrop {
        dialog_el.push_flag("data-sm-close-on-backdrop", false);
    }
    if let Some(handler) = options.on_close {
        dialog_el.push_event(Event::Close, handler);
    }
    dialog_el.push_density(options.density);
    dialog_el.push_data_attrs(options.data_attrs)?;

    let mut surface = Element::new("div").attr("class", "sm-dialog__surface");

    let mut header = Element::new("div").attr(
        "class",
        if options.icon.is_some() {
            "sm-dialog__header sm-dialog__header--centered"
        } else {
            "sm-dialog__header"
        },
    );
    if let Some(icon) = options.icon {
        header.push_child(
            Element::new("span")
                .attr("class", "sm-dialog__icon")
                .child(icon_node(&icon, None))
                .into_node(),
        );
    }
    header.push_child(
        Element::new("h2")
            .attr("id", headline_id)
            .attr("class", "sm-dialog__headline")
            .text(options.headline.to_owned())
            .into_node(),
    );
    surface.push_child(header.into_node());

    if let (Some(text), Some(sid)) = (supporting, supporting_id) {
        surface.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-dialog__supporting")
                .text(text.to_owned())
                .into_node(),
        );
    }

    if let Some(body) = options.body {
        surface.push_child(
            Element::new("div")
                .attr("class", "sm-dialog__body")
                .child(Node::Slot(body))
                .into_node(),
        );
    }

    if !options.actions.is_empty() {
        let mut actions_row = Element::new("div").attr("class", "sm-dialog__actions");
        for action in options.actions {
            actions_row.push_child(Node::Slot(action));
        }
        surface.push_child(actions_row.into_node());
    }

    dialog_el.push_child(surface.into_node());

    Some(
        Element::new("surface-dialog")
            .attr("class", "sm-dialog-host")
            .attr("data-sm-dialog-id", options.id.to_owned())
            .child(dialog_el.into_node())
            .into_node(),
    )
}

//! Material 3 HTML Plain and Rich Tooltip component (`<surface-tooltip>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::node::{is_valid_id, Element, Node};

/// Visual style of a Material 3 tooltip.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipKind {
    #[default]
    Plain,
    Rich,
}

impl TooltipKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Plain => "sm-tooltip--plain",
            Self::Rich => "sm-tooltip--rich",
        }
    }
}

/// Preferred anchor edge of a Material 3 tooltip (auto-flips at viewport edges).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Start,
    End,
}

impl TooltipPlacement {
    fn data_value(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Options for a Material 3 HTML tooltip (`<surface-tooltip>`).
#[non_exhaustive]
pub struct TooltipOptions<'a, H: Host> {
    pub id: &'a str,
    pub trigger: H::Slot,
    pub text: &'a str,
    pub kind: TooltipKind,
    pub subhead: Option<&'a str>,
    pub action: Option<H::Slot>,
    pub placement: TooltipPlacement,
    pub open: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TooltipOptions<'a, H> {
    pub fn new(id: &'a str, trigger: H::Slot, text: &'a str) -> Self {
        Self {
            id,
            trigger,
            text,
            kind: TooltipKind::Plain,
            subhead: None,
            action: None,
            placement: TooltipPlacement::Top,
            open: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: TooltipKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn rich(mut self) -> Self {
        self.kind = TooltipKind::Rich;
        self
    }

    pub fn subhead(mut self, subhead: &'a str) -> Self {
        self.subhead = Some(subhead);
        self
    }

    pub fn action(mut self, slot: H::Slot) -> Self {
        self.action = Some(slot);
        self
    }

    pub fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = placement;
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

/// Build a Material 3 HTML Plain or Rich tooltip wrapped in `<surface-tooltip class="sm-tooltip-host">`.
///
/// Returns `None` for an invalid `id`, blank `text`, an `action` attached to a
/// `Plain` tooltip, or invalid `data-*` attributes.
pub fn tooltip<H: Host>(options: TooltipOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.text.trim().is_empty() {
        return None;
    }
    if options.kind == TooltipKind::Plain && options.action.is_some() {
        return None;
    }

    let tip_id = format!("{}-tip", options.id);

    let mut classes = vec!["sm-tooltip", options.kind.class_name()];
    if options.open {
        classes.push("sm-tooltip--open");
    }

    let trigger_el = Element::new("span")
        .attr("class", "sm-tooltip__trigger")
        .flag("data-sm-tooltip-trigger", true)
        .attr("aria-describedby", tip_id.clone())
        .child(Node::Slot(options.trigger));

    let mut popup = Element::new("span")
        .attr("id", tip_id)
        .attr("class", "sm-tooltip__popup")
        .attr("role", "tooltip");
    if !options.open {
        popup.push_flag("hidden", true);
    }

    if options.kind == TooltipKind::Rich {
        if let Some(sub) = options.subhead.filter(|s| !s.trim().is_empty()) {
            popup.push_child(
                Element::new("span")
                    .attr("class", "sm-tooltip__subhead")
                    .text(sub.to_owned())
                    .into_node(),
            );
        }
        popup.push_child(
            Element::new("span")
                .attr("class", "sm-tooltip__text")
                .text(options.text.to_owned())
                .into_node(),
        );
        if let Some(action) = options.action {
            popup.push_child(
                Element::new("span")
                    .attr("class", "sm-tooltip__actions")
                    .child(Node::Slot(action))
                    .into_node(),
            );
        }
    } else {
        popup.push_child(Node::Text(Cow::Owned(options.text.to_owned())));
    }

    let mut root = Element::new("span")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "))
        .attr("data-sm-placement", options.placement.data_value());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(trigger_el.into_node());
    root.push_child(popup.into_node());

    Some(
        Element::new("surface-tooltip")
            .attr("class", "sm-tooltip-host")
            .child(root.into_node())
            .into_node(),
    )
}

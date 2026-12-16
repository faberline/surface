//! Material 3 HTML List component (`<surface-list>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::Density;

use crate::button::SubmitAction;
use crate::host::Host;
use crate::href::Href;
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Visual container style of a Material 3 list.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListStyle {
    #[default]
    Standard,
    Expressive,
    Segmented,
}

impl ListStyle {
    fn class_name(self) -> &'static str {
        match self {
            Self::Standard => "sm-list--standard",
            Self::Expressive => "sm-list--expressive",
            Self::Segmented => "sm-list--segmented",
        }
    }
}

/// Selection mode of a Material 3 list.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ListSelection {
    #[default]
    None,
    Single,
    Multiple,
}

impl ListSelection {
    fn data_value(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

/// Primary row action for a [`ListItem`].
#[non_exhaustive]
#[derive(Default)]
pub enum ListItemAction<H: Host> {
    #[default]
    None,
    Link(Href),
    Submit(SubmitAction),
    Command(H::Handler),
}

/// A 1-, 2-, or 3-line row inside a Material 3 [`list`].
#[non_exhaustive]
pub struct ListItem<'a, H: Host> {
    pub id: &'a str,
    pub headline: &'a str,
    pub overline: Option<&'a str>,
    pub supporting_text: Option<&'a str>,
    pub leading: Option<H::Slot>,
    pub trailing: Option<H::Slot>,
    pub action: ListItemAction<H>,
    pub selected: bool,
    pub disabled: bool,
    pub expanded: Option<bool>,
    pub children: Vec<H::Slot>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ListItem<'a, H> {
    pub fn new(id: &'a str, headline: &'a str) -> Self {
        Self {
            id,
            headline,
            overline: None,
            supporting_text: None,
            leading: None,
            trailing: None,
            action: ListItemAction::None,
            selected: false,
            disabled: false,
            expanded: None,
            children: Vec::new(),
            data_attrs: Vec::new(),
        }
    }

    pub fn overline(mut self, text: &'a str) -> Self {
        self.overline = Some(text);
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn leading(mut self, slot: H::Slot) -> Self {
        self.leading = Some(slot);
        self
    }

    pub fn trailing(mut self, slot: H::Slot) -> Self {
        self.trailing = Some(slot);
        self
    }

    pub fn action(mut self, action: ListItemAction<H>) -> Self {
        self.action = action;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn child(mut self, slot: H::Slot) -> Self {
        self.children.push(slot);
        self
    }

    pub fn children(mut self, slots: impl IntoIterator<Item = H::Slot>) -> Self {
        self.children.extend(slots);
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

/// Options for a Material 3 HTML list (`<surface-list>`).
#[non_exhaustive]
pub struct ListOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub style: ListStyle,
    pub selection: ListSelection,
    pub items: Vec<ListItem<'a, H>>,
    pub dividers: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ListOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            style: ListStyle::Standard,
            selection: ListSelection::None,
            items: Vec::new(),
            dividers: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn style(mut self, style: ListStyle) -> Self {
        self.style = style;
        self
    }

    pub fn selection(mut self, selection: ListSelection) -> Self {
        self.selection = selection;
        self
    }

    pub fn item(mut self, item: ListItem<'a, H>) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListItem<'a, H>>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn dividers(mut self, dividers: bool) -> Self {
        self.dividers = dividers;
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

/// Build a Material 3 HTML list wrapped in `<surface-list class="sm-list-host">`.
///
/// Returns `None` for an invalid `id`, blank `label`, empty `items`, duplicate
/// or invalid item IDs, blank item headlines, or invalid `form` / `data-*`
/// attributes.
pub fn list<H: Host>(options: ListOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() || options.items.is_empty() {
        return None;
    }

    let mut seen_ids = HashSet::with_capacity(options.items.len());
    for item in &options.items {
        if !is_valid_id(item.id)
            || item.headline.trim().is_empty()
            || !seen_ids.insert(item.id)
        {
            return None;
        }
    }

    let is_selectable = options.selection != ListSelection::None;
    let roving_index = options
        .items
        .iter()
        .position(|i| i.selected && !i.disabled)
        .or_else(|| options.items.iter().position(|i| !i.disabled));

    let mut list_classes = vec!["sm-list", options.style.class_name()];
    if options.dividers {
        list_classes.push("sm-list--dividers");
    }

    let mut ul = Element::new("ul")
        .attr("id", options.id.to_owned())
        .attr("class", list_classes.join(" "))
        .attr("aria-label", options.label.to_owned());
    if is_selectable {
        ul.push_attr("role", "listbox");
        if options.selection == ListSelection::Multiple {
            ul.push_flag("aria-multiselectable", true);
        }
    }
    ul.push_density(options.density);
    ul.push_data_attrs(options.data_attrs)?;

    for (idx, item) in options.items.into_iter().enumerate() {
        let overline = item.overline.filter(|s| !s.trim().is_empty());
        let supporting = item.supporting_text.filter(|s| !s.trim().is_empty());
        let line_class = match (overline.is_some(), supporting.is_some()) {
            (true, true) => "sm-list__item--three-line",
            (true, false) | (false, true) => "sm-list__item--two-line",
            (false, false) => "sm-list__item--one-line",
        };

        let mut li_classes = vec!["sm-list__item", line_class];
        if item.selected {
            li_classes.push("sm-list__item--selected");
        }
        if item.disabled {
            li_classes.push("sm-list__item--disabled");
        }
        let has_action = !matches!(item.action, ListItemAction::None);
        if has_action || is_selectable {
            li_classes.push("sm-list__item--interactive");
        }

        let mut li = Element::new("li")
            .attr("id", item.id.to_owned())
            .attr("class", li_classes.join(" "));
        if is_selectable {
            li.push_attr("role", "option");
            li.push_flag("aria-selected", item.selected);
            if item.disabled {
                li.push_flag("aria-disabled", true);
            }
            if !has_action {
                li.push_attr(
                    "tabindex",
                    if roving_index == Some(idx) { "0" } else { "-1" },
                );
            }
        }
        li.push_data_attrs(item.data_attrs)?;

        let mut text_block = Element::new("span").attr("class", "sm-list__text");
        if let Some(ov) = overline {
            text_block.push_child(
                Element::new("span")
                    .attr("class", "sm-list__overline")
                    .text(ov.to_owned())
                    .into_node(),
            );
        }
        text_block.push_child(
            Element::new("span")
                .attr("class", "sm-list__headline")
                .text(item.headline.to_owned())
                .into_node(),
        );
        if let Some(sup) = supporting {
            text_block.push_child(
                Element::new("span")
                    .attr("class", "sm-list__supporting")
                    .text(sup.to_owned())
                    .into_node(),
            );
        }

        let mut row = Element::new("div").attr("class", "sm-list__row");
        if let Some(leading) = item.leading {
            row.push_child(
                Element::new("div")
                    .attr("class", "sm-list__leading")
                    .child(Node::Slot(leading))
                    .into_node(),
            );
        }

        match item.action {
            ListItemAction::None => {
                row.push_child(
                    Element::new("div")
                        .attr("class", "sm-list__content")
                        .child(text_block.into_node())
                        .into_node(),
                );
            }
            ListItemAction::Link(href) => {
                let mut a = Element::new("a")
                    .attr("class", "sm-list__action")
                    .attr(
                        "tabindex",
                        if roving_index == Some(idx) { "0" } else { "-1" },
                    );
                if item.disabled {
                    a.push_attr("role", "link");
                    a.push_flag("aria-disabled", true);
                } else {
                    a.push_attr("href", href.into_string());
                }
                a.push_child(text_block.into_node());
                row.push_child(a.into_node());
            }
            ListItemAction::Submit(submit) => {
                let mut btn = Element::new("button")
                    .attr("type", "submit")
                    .attr("class", "sm-list__action")
                    .attr(
                        "tabindex",
                        if roving_index == Some(idx) { "0" } else { "-1" },
                    );
                apply_submit_attrs(&mut btn, submit)?;
                if item.disabled {
                    btn.push_flag("disabled", true);
                }
                btn.push_child(text_block.into_node());
                row.push_child(btn.into_node());
            }
            ListItemAction::Command(handler) => {
                let mut btn = Element::new("button")
                    .attr("type", "button")
                    .attr("class", "sm-list__action")
                    .attr(
                        "tabindex",
                        if roving_index == Some(idx) { "0" } else { "-1" },
                    )
                    .event(Event::Click, handler);
                if item.disabled {
                    btn.push_flag("disabled", true);
                }
                btn.push_child(text_block.into_node());
                row.push_child(btn.into_node());
            }
        }

        if let Some(trailing) = item.trailing {
            row.push_child(
                Element::new("div")
                    .attr("class", "sm-list__trailing")
                    .child(Node::Slot(trailing))
                    .into_node(),
            );
        }

        if !item.children.is_empty() {
            let mut details = Element::new("details").attr("class", "sm-list__disclosure");
            if item.expanded == Some(true) {
                details.push_flag("open", true);
            }
            details.push_child(
                Element::new("summary")
                    .attr("class", "sm-list__summary")
                    .child(row.into_node())
                    .into_node(),
            );
            let mut nested = Element::new("div").attr("class", "sm-list__children");
            for child in item.children {
                nested.push_child(Node::Slot(child));
            }
            details.push_child(nested.into_node());
            li.push_child(details.into_node());
        } else {
            li.push_child(row.into_node());
        }

        ul.push_child(li.into_node());
    }

    Some(
        Element::new("surface-list")
            .attr("class", "sm-list-host")
            .attr("data-sm-selection", options.selection.data_value())
            .child(ul.into_node())
            .into_node(),
    )
}

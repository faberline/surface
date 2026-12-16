//! Material 3 HTML Search Bar & Search View combobox component (`<surface-search>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::SubmitAction;
use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Presentation mode of a Material 3 search component.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SearchKind {
    #[default]
    Bar,
    View,
}

impl SearchKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Bar => "sm-search--bar",
            Self::View => "sm-search--view",
        }
    }
}

/// Action performed when a search suggestion row is activated.
#[non_exhaustive]
pub enum SearchSuggestionAction<'a, H: Host> {
    /// Fill the search input with the given text value.
    SelectValue(&'a str),
    /// Navigate to a safe URL.
    Link(Href),
    /// Submit a surrounding form.
    Submit(SubmitAction),
    /// Invoke a host click handler.
    Command(H::Handler),
}

/// A single candidate suggestion inside a [`search`] combobox listbox.
#[non_exhaustive]
pub struct SearchSuggestion<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub supporting_text: Option<&'a str>,
    pub leading_icon: Option<IconSource>,
    pub action: SearchSuggestionAction<'a, H>,
}

impl<'a, H: Host> SearchSuggestion<'a, H> {
    pub fn new(id: &'a str, label: &'a str, action: SearchSuggestionAction<'a, H>) -> Self {
        Self {
            id,
            label,
            supporting_text: None,
            leading_icon: None,
            action,
        }
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }
}

/// Options for a Material 3 HTML Search Bar / Search View (`<surface-search>`).
#[non_exhaustive]
pub struct SearchOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub kind: SearchKind,
    pub placeholder: Option<&'a str>,
    pub value: &'a str,
    pub leading_icon: IconSource,
    pub clear_label: &'a str,
    pub trailing: Option<H::Slot>,
    pub suggestions: Vec<SearchSuggestion<'a, H>>,
    pub open: bool,
    pub disabled: bool,
    pub density: Option<Density>,
    pub on_input: Option<H::Handler>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SearchOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            kind: SearchKind::Bar,
            placeholder: None,
            value: "",
            leading_icon: IconSource::Symbol(MaterialSymbol::Search),
            clear_label: "Clear search",
            trailing: None,
            suggestions: Vec::new(),
            open: false,
            disabled: false,
            density: None,
            on_input: None,
            on_change: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: SearchKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = Some(placeholder);
        self
    }

    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = icon.into();
        self
    }

    pub fn clear_label(mut self, label: &'a str) -> Self {
        self.clear_label = label;
        self
    }

    pub fn trailing(mut self, slot: H::Slot) -> Self {
        self.trailing = Some(slot);
        self
    }

    pub fn suggestion(mut self, suggestion: SearchSuggestion<'a, H>) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    pub fn suggestions(
        mut self,
        suggestions: impl IntoIterator<Item = SearchSuggestion<'a, H>>,
    ) -> Self {
        self.suggestions.extend(suggestions);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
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

    pub fn on_input(mut self, handler: H::Handler) -> Self {
        self.on_input = Some(handler);
        self
    }

    pub fn on_change(mut self, handler: H::Handler) -> Self {
        self.on_change = Some(handler);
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

/// Build a Material 3 HTML Search Bar / Search View combobox wrapped in `<surface-search class="sm-search-host">`.
///
/// Returns `None` for an invalid `id`, blank `name` or `label`, duplicate or
/// invalid suggestion IDs, blank suggestion labels, or invalid `form` /
/// `data-*` attributes.
pub fn search<H: Host>(options: SearchOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }

    let input_id = format!("{}-input", options.id);
    let listbox_id = format!("{}-listbox", options.id);
    let has_listbox = !options.suggestions.is_empty() || options.kind == SearchKind::View;

    let mut classes = vec!["sm-search", options.kind.class_name()];
    if options.open {
        classes.push("sm-search--open");
    }
    if options.disabled {
        classes.push("sm-search--disabled");
    }

    let mut input = Element::new("input")
        .attr("id", input_id)
        .attr("class", "sm-search__input")
        .attr("type", "search")
        .attr("name", options.name.to_owned())
        .attr("value", options.value.to_owned())
        .attr("aria-label", options.label.to_owned());

    if has_listbox {
        input.push_attr("role", "combobox");
        input.push_attr("aria-autocomplete", "list");
        input.push_flag("aria-expanded", options.open);
        input.push_attr("aria-controls", listbox_id.clone());
    }
    if let Some(ph) = options.placeholder.filter(|p| !p.is_empty()) {
        input.push_attr("placeholder", ph.to_owned());
    }
    if options.disabled {
        input.push_flag("disabled", true);
    }
    if let Some(handler) = options.on_input {
        input.push_event(Event::Input, handler);
    }
    if let Some(handler) = options.on_change {
        input.push_event(Event::Change, handler);
    }

    let clear_aria = if options.clear_label.trim().is_empty() {
        "Clear search"
    } else {
        options.clear_label
    };
    let mut clear_btn = Element::new("button")
        .attr("type", "button")
        .attr("class", "sm-search__clear")
        .attr("aria-label", clear_aria.to_owned())
        .flag("data-sm-search-clear", true)
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::Close),
            Some("sm-search__clear-icon"),
        ));
    if options.value.is_empty() {
        clear_btn.push_flag("hidden", true);
    }
    if options.disabled {
        clear_btn.push_flag("disabled", true);
    }

    let mut bar = Element::new("div")
        .attr("class", "sm-search__bar")
        .child(
            Element::new("span")
                .attr("class", "sm-search__leading")
                .flag("aria-hidden", true)
                .child(icon_node(&options.leading_icon, Some("sm-search__icon")))
                .into_node(),
        )
        .child(input.into_node())
        .child(clear_btn.into_node());

    if let Some(trailing) = options.trailing {
        bar.push_child(
            Element::new("div")
                .attr("class", "sm-search__trailing")
                .child(Node::Slot(trailing))
                .into_node(),
        );
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(bar.into_node());

    if has_listbox {
        let mut seen_ids = HashSet::with_capacity(options.suggestions.len());
        let mut list = Element::new("ul")
            .attr("id", listbox_id)
            .attr("class", "sm-search__list")
            .attr("role", "listbox")
            .attr("aria-label", format!("{} suggestions", options.label));
        if !options.open {
            list.push_flag("hidden", true);
        }

        for sugg in options.suggestions {
            if !is_valid_id(sugg.id) || sugg.label.trim().is_empty() || !seen_ids.insert(sugg.id) {
                return None;
            }
            let mut li = Element::new("li")
                .attr("id", sugg.id.to_owned())
                .attr("class", "sm-search__option")
                .attr("role", "option")
                .flag("aria-selected", false);

            let content_el = match sugg.action {
                SearchSuggestionAction::SelectValue(val) => {
                    li.push_attr("data-sm-search-value", val.to_owned());
                    let mut span = Element::new("span").attr("class", "sm-search__option-content");
                    append_suggestion_inner(
                        &mut span,
                        sugg.leading_icon,
                        sugg.label,
                        sugg.supporting_text,
                    );
                    span.into_node()
                }
                SearchSuggestionAction::Link(href) => {
                    li.push_attr("data-sm-search-value", sugg.label.to_owned());
                    let mut a = Element::new("a")
                        .attr("class", "sm-search__option-link")
                        .attr("href", href.into_string())
                        .attr("tabindex", "-1");
                    append_suggestion_inner(
                        &mut a,
                        sugg.leading_icon,
                        sugg.label,
                        sugg.supporting_text,
                    );
                    a.into_node()
                }
                SearchSuggestionAction::Submit(submit) => {
                    li.push_attr("data-sm-search-value", sugg.label.to_owned());
                    let mut btn = Element::new("button")
                        .attr("type", "submit")
                        .attr("class", "sm-search__option-action")
                        .attr("tabindex", "-1");
                    apply_submit_attrs(&mut btn, submit)?;
                    append_suggestion_inner(
                        &mut btn,
                        sugg.leading_icon,
                        sugg.label,
                        sugg.supporting_text,
                    );
                    btn.into_node()
                }
                SearchSuggestionAction::Command(handler) => {
                    li.push_attr("data-sm-search-value", sugg.label.to_owned());
                    let mut btn = Element::new("button")
                        .attr("type", "button")
                        .attr("class", "sm-search__option-action")
                        .attr("tabindex", "-1")
                        .event(Event::Click, handler);
                    append_suggestion_inner(
                        &mut btn,
                        sugg.leading_icon,
                        sugg.label,
                        sugg.supporting_text,
                    );
                    btn.into_node()
                }
            };

            li.push_child(content_el);
            list.push_child(li.into_node());
        }

        root.push_child(list.into_node());
    }

    Some(
        Element::new("surface-search")
            .attr("class", "sm-search-host")
            .child(root.into_node())
            .into_node(),
    )
}

fn append_suggestion_inner<H: Host>(
    parent: &mut Element<H>,
    leading_icon: Option<IconSource>,
    label: &str,
    supporting_text: Option<&str>,
) {
    if let Some(icon) = leading_icon {
        parent.push_child(icon_node(&icon, Some("sm-search__option-icon")));
    }
    let mut text_wrap = Element::new("span")
        .attr("class", "sm-search__option-text")
        .child(
            Element::new("span")
                .attr("class", "sm-search__option-label")
                .text(label.to_owned())
                .into_node(),
        );
    if let Some(support) = supporting_text.filter(|s| !s.trim().is_empty()) {
        text_wrap.push_child(
            Element::new("span")
                .attr("class", "sm-search__option-supporting")
                .text(support.to_owned())
                .into_node(),
        );
    }
    parent.push_child(text_wrap.into_node());
}

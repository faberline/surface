//! Material 3 Elevated, Filled, and Outlined HTML card components.

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::SubmitAction;
use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Visual surface style of a Material 3 card.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardKind {
    Elevated,
    Filled,
    #[default]
    Outlined,
}

impl CardKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Elevated => "sm-card--elevated",
            Self::Filled => "sm-card--filled",
            Self::Outlined => "sm-card--outlined",
        }
    }
}

/// Semantic HTML container element for a passive or link card.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardTag {
    /// `<div role="group">` (Material spec default).
    #[default]
    Group,
    /// `<article>` landmark element.
    Article,
    /// `<section>` landmark element.
    Section,
}

impl CardTag {
    fn tag_name(self) -> &'static str {
        match self {
            Self::Group => "div",
            Self::Article => "article",
            Self::Section => "section",
        }
    }
}

/// Button action for press and toggle cards (form submit or host command).
#[non_exhaustive]
pub enum CardButtonAction<H: Host> {
    Submit(SubmitAction),
    Command(H::Handler),
}

/// Interactive action for an action card.
#[non_exhaustive]
pub enum CardAction<H: Host> {
    /// Stretched link card (`<a class="sm-card__target">`). Requires a title.
    Link(Href),
    /// Whole-card press button (`<button>`). Cannot contain body or actions slots.
    Press(CardButtonAction<H>),
    /// Whole-card toggle button (`<button aria-pressed="...">`) with selection mark.
    Toggle {
        checked: bool,
        action: CardButtonAction<H>,
    },
}

/// Content slots and text blocks rendered inside a card.
#[non_exhaustive]
pub struct CardContent<'a, H: Host> {
    pub title: Option<&'a str>,
    pub subtitle: Option<&'a str>,
    pub supporting: Option<&'a str>,
    pub media: Option<H::Slot>,
    pub body: Option<H::Slot>,
    pub actions: Vec<H::Slot>,
}

impl<H: Host> Default for CardContent<'_, H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, H: Host> CardContent<'a, H> {
    pub fn new() -> Self {
        Self {
            title: None,
            subtitle: None,
            supporting: None,
            media: None,
            body: None,
            actions: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    pub fn supporting(mut self, supporting: &'a str) -> Self {
        self.supporting = Some(supporting);
        self
    }

    pub fn media(mut self, media: H::Slot) -> Self {
        self.media = Some(media);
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
}

/// Options for a Material 3 HTML card.
#[non_exhaustive]
pub struct CardOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: Option<&'a str>,
    pub kind: CardKind,
    pub tag: CardTag,
    /// Heading level (`1..=6`, default `3`) for passive and link cards.
    pub heading_level: u8,
    pub disabled: bool,
    pub action: Option<CardAction<H>>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> CardOptions<'a, H> {
    pub fn new(id: &'a str) -> Self {
        Self {
            id,
            name: None,
            kind: CardKind::Outlined,
            tag: CardTag::Group,
            heading_level: 3,
            disabled: false,
            action: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    pub fn kind(mut self, kind: CardKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn tag(mut self, tag: CardTag) -> Self {
        self.tag = tag;
        self
    }

    pub fn heading_level(mut self, level: u8) -> Self {
        self.heading_level = level;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn action(mut self, action: CardAction<H>) -> Self {
        self.action = Some(action);
        self
    }

    pub fn link(mut self, href: Href) -> Self {
        self.action = Some(CardAction::Link(href));
        self
    }

    pub fn press(mut self, action: CardButtonAction<H>) -> Self {
        self.action = Some(CardAction::Press(action));
        self
    }

    pub fn toggle(mut self, checked: bool, action: CardButtonAction<H>) -> Self {
        self.action = Some(CardAction::Toggle { checked, action });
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

/// Build a Material 3 HTML card wrapped in `<surface-card class="sm-card-host">`.
///
/// Returns `None` for:
/// - a blank or whitespace-containing `id`
/// - `heading_level` outside `1..=6`
/// - a card with neither non-blank `title` nor non-blank `name`
/// - a `Link` card without a non-blank `title`
/// - a `Press` or `Toggle` card with a `body` slot or `actions` slots
/// - invalid `form` or `data-*` attributes
pub fn card<H: Host>(options: CardOptions<'_, H>, content: CardContent<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) {
        return None;
    }
    let heading_tag = heading_tag(options.heading_level)?;
    let title = content.title.filter(|s| !s.trim().is_empty());
    let subtitle = content.subtitle.filter(|s| !s.trim().is_empty());
    let supporting = content.supporting.filter(|s| !s.trim().is_empty());
    let name = options.name.filter(|s| !s.trim().is_empty());

    if title.is_none() && name.is_none() {
        return None;
    }

    let mut inner = match options.action {
        None => build_passive_card(
            options.id,
            name,
            options.kind,
            options.tag,
            heading_tag,
            title,
            subtitle,
            supporting,
            content.media,
            content.body,
            content.actions,
            options.data_attrs,
        )?,
        Some(CardAction::Link(href)) => build_link_card(
            options.id,
            name,
            options.kind,
            options.tag,
            heading_tag,
            options.disabled,
            href,
            title?,
            subtitle,
            supporting,
            content.media,
            content.body,
            content.actions,
            options.data_attrs,
        )?,
        Some(CardAction::Press(button_action)) => build_button_card(
            options.id,
            name,
            options.kind,
            options.disabled,
            None,
            button_action,
            title,
            subtitle,
            supporting,
            content.media,
            content.body,
            content.actions,
            options.data_attrs,
        )?,
        Some(CardAction::Toggle { checked, action }) => build_button_card(
            options.id,
            name,
            options.kind,
            options.disabled,
            Some(checked),
            action,
            title,
            subtitle,
            supporting,
            content.media,
            content.body,
            content.actions,
            options.data_attrs,
        )?,
    };

    inner.push_density(options.density);

    Some(
        Element::new("surface-card")
            .attr("class", "sm-card-host")
            .child(inner.into_node())
            .into_node(),
    )
}

#[allow(clippy::too_many_arguments)]
fn build_passive_card<H: Host>(
    id: &str,
    name: Option<&str>,
    kind: CardKind,
    tag: CardTag,
    heading_tag: &'static str,
    title: Option<&str>,
    subtitle: Option<&str>,
    supporting: Option<&str>,
    media: Option<H::Slot>,
    body: Option<H::Slot>,
    actions: Vec<H::Slot>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Element<H>> {
    let mut el = Element::new(tag.tag_name());
    el.push_attr("id", id.to_owned());
    el.push_attr("class", format!("sm-card {}", kind.class_name()));
    if tag == CardTag::Group {
        el.push_attr("role", "group");
    }

    let title_id = format!("{id}-title");
    if let Some(name) = name {
        el.push_attr("aria-label", name.to_owned());
    } else if title.is_some() {
        el.push_attr("aria-labelledby", title_id.clone());
    }

    el.push_data_attrs(data_attrs)?;

    if let Some(media) = media {
        el.push_child(
            Element::new("div")
                .attr("class", "sm-card__media")
                .child(Node::Slot(media))
                .into_node(),
        );
    }

    if title.is_some() || subtitle.is_some() {
        let mut heading = Element::new("div").attr("class", "sm-card__heading");
        if let Some(title) = title {
            let mut h = Element::new(heading_tag);
            if name.is_none() {
                h.push_attr("id", title_id);
            }
            h.push_attr("class", "sm-card__title");
            h.push_child(Node::Text(Cow::Owned(title.to_owned())));
            heading.push_child(h.into_node());
        }
        if let Some(subtitle) = subtitle {
            heading.push_child(
                Element::new("p")
                    .attr("class", "sm-card__subtitle")
                    .text(subtitle.to_owned())
                    .into_node(),
            );
        }
        el.push_child(heading.into_node());
    }

    if let Some(supporting) = supporting {
        el.push_child(
            Element::new("p")
                .attr("class", "sm-card__supporting")
                .text(supporting.to_owned())
                .into_node(),
        );
    }

    if let Some(body) = body {
        el.push_child(
            Element::new("div")
                .attr("class", "sm-card__body")
                .child(Node::Slot(body))
                .into_node(),
        );
    }

    if !actions.is_empty() {
        let mut row = Element::new("div").attr("class", "sm-card__actions");
        for slot in actions {
            row.push_child(Node::Slot(slot));
        }
        el.push_child(row.into_node());
    }

    Some(el)
}

#[allow(clippy::too_many_arguments)]
fn build_link_card<H: Host>(
    id: &str,
    name: Option<&str>,
    kind: CardKind,
    tag: CardTag,
    heading_tag: &'static str,
    disabled: bool,
    href: Href,
    title: &str,
    subtitle: Option<&str>,
    supporting: Option<&str>,
    media: Option<H::Slot>,
    body: Option<H::Slot>,
    actions: Vec<H::Slot>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Element<H>> {
    let mut el = Element::new(tag.tag_name());
    el.push_attr("id", id.to_owned());
    let mut class = format!("sm-card {} sm-card--link", kind.class_name());
    if disabled {
        class.push_str(" sm-card--disabled");
    }
    el.push_attr("class", class);
    el.push_data_attrs(data_attrs)?;

    if let Some(media) = media {
        el.push_child(
            Element::new("div")
                .attr("class", "sm-card__media")
                .child(Node::Slot(media))
                .into_node(),
        );
    }

    let mut link = Element::new("a").attr("class", "sm-card__target");
    if disabled {
        link.push_attr("role", "link");
        link.push_flag("aria-disabled", true);
    } else {
        link.push_attr("href", href.into_string());
    }
    if let Some(name) = name {
        link.push_attr("aria-label", name.to_owned());
    }
    link.push_child(Node::Text(Cow::Owned(title.to_owned())));

    let mut heading = Element::new("div").attr("class", "sm-card__heading");
    heading.push_child(
        Element::new(heading_tag)
            .attr("class", "sm-card__title")
            .child(link.into_node())
            .into_node(),
    );
    if let Some(subtitle) = subtitle {
        heading.push_child(
            Element::new("p")
                .attr("class", "sm-card__subtitle")
                .text(subtitle.to_owned())
                .into_node(),
        );
    }
    el.push_child(heading.into_node());

    if let Some(supporting) = supporting {
        el.push_child(
            Element::new("p")
                .attr("class", "sm-card__supporting")
                .text(supporting.to_owned())
                .into_node(),
        );
    }

    if let Some(body) = body {
        el.push_child(
            Element::new("div")
                .attr("class", "sm-card__body")
                .child(Node::Slot(body))
                .into_node(),
        );
    }

    if !actions.is_empty() {
        let mut row = Element::new("div").attr("class", "sm-card__actions");
        for slot in actions {
            row.push_child(Node::Slot(slot));
        }
        el.push_child(row.into_node());
    }

    Some(el)
}

#[allow(clippy::too_many_arguments)]
fn build_button_card<H: Host>(
    id: &str,
    name: Option<&str>,
    kind: CardKind,
    disabled: bool,
    checked: Option<bool>,
    action: CardButtonAction<H>,
    title: Option<&str>,
    subtitle: Option<&str>,
    supporting: Option<&str>,
    media: Option<H::Slot>,
    body: Option<H::Slot>,
    actions: Vec<H::Slot>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
) -> Option<Element<H>> {
    // HTML Standard forbids block elements and nested controls inside <button>.
    if body.is_some() || !actions.is_empty() {
        return None;
    }

    let mut el = Element::new("button");
    el.push_attr("id", id.to_owned());

    match action {
        CardButtonAction::Submit(submit) => {
            el.push_attr("type", "submit");
            if let Some(name) = submit.name {
                if !name.is_empty() {
                    el.push_attr("name", name);
                }
            }
            if let Some(value) = submit.value {
                el.push_attr("value", value);
            }
            if let Some(form) = submit.form {
                if !is_valid_id(&form) {
                    return None;
                }
                el.push_attr("form", form);
            }
        }
        CardButtonAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    el.push_attr(
        "class",
        format!("sm-card {} sm-card--press", kind.class_name()),
    );

    if let Some(name) = name {
        el.push_attr("aria-label", name.to_owned());
    }
    if let Some(pressed) = checked {
        el.push_flag("aria-pressed", pressed);
    }
    if disabled {
        el.push_flag("disabled", true);
    }
    el.push_data_attrs(data_attrs)?;

    if checked.is_some() {
        el.push_child(
            Element::new("span")
                .attr("class", "sm-card__mark")
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::Check),
                    Some("sm-card__mark-icon"),
                ))
                .into_node(),
        );
    }

    if let Some(media) = media {
        el.push_child(
            Element::new("span")
                .attr("class", "sm-card__media")
                .child(Node::Slot(media))
                .into_node(),
        );
    }

    if title.is_some() || subtitle.is_some() {
        let mut heading = Element::new("span").attr("class", "sm-card__heading");
        if let Some(title) = title {
            heading.push_child(
                Element::new("span")
                    .attr("class", "sm-card__title")
                    .text(title.to_owned())
                    .into_node(),
            );
        }
        if let Some(subtitle) = subtitle {
            heading.push_child(
                Element::new("span")
                    .attr("class", "sm-card__subtitle")
                    .text(subtitle.to_owned())
                    .into_node(),
            );
        }
        el.push_child(heading.into_node());
    }

    if let Some(supporting) = supporting {
        el.push_child(
            Element::new("span")
                .attr("class", "sm-card__supporting")
                .text(supporting.to_owned())
                .into_node(),
        );
    }

    Some(el)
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

//! Material 3 HTML feedback & status components: chip, chip group, badge,
//! snackbar (`<surface-snackbar>`), and banner.

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::SubmitAction;
use crate::host::Host;
use crate::href::Href;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

// ---------------------------------------------------------------------------
// Chip & Chip Group
// ---------------------------------------------------------------------------

/// Material 3 chip category.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChipKind {
    #[default]
    Assist,
    Filter,
    Input,
    Suggestion,
}

impl ChipKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Assist => "sm-chip--assist",
            Self::Filter => "sm-chip--filter",
            Self::Input => "sm-chip--input",
            Self::Suggestion => "sm-chip--suggestion",
        }
    }
}

/// Primary action performed by a chip.
#[non_exhaustive]
pub enum ChipAction<H: Host> {
    /// Non-interactive display chip (`<span>`).
    None,
    /// Link chip (`<a href="...">`).
    Link(Href),
    /// Form submit chip (`<button type="submit">`).
    Submit(SubmitAction),
    /// Command chip (`<button type="button">`) with a host click handler.
    Command(H::Handler),
}

/// Remove button action on an Input chip (rendered as a sibling `<button>`).
#[non_exhaustive]
pub enum ChipRemoveAction<H: Host> {
    Submit(SubmitAction),
    Command(H::Handler),
}

/// Options for a Material 3 HTML chip.
#[non_exhaustive]
pub struct ChipOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: ChipKind,
    pub selected: bool,
    pub disabled: bool,
    pub icon: Option<IconSource>,
    pub action: ChipAction<H>,
    pub remove: Option<ChipRemoveAction<H>>,
    pub remove_label: Option<&'a str>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ChipOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: ChipKind::Assist,
            selected: false,
            disabled: false,
            icon: None,
            action: ChipAction::None,
            remove: None,
            remove_label: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: ChipKind) -> Self {
        self.kind = kind;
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

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn action(mut self, action: ChipAction<H>) -> Self {
        self.action = action;
        self
    }

    pub fn remove(mut self, action: ChipRemoveAction<H>) -> Self {
        self.remove = Some(action);
        self
    }

    pub fn remove_label(mut self, label: &'a str) -> Self {
        self.remove_label = Some(label);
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

/// Build a Material 3 HTML chip.
///
/// When `remove` is set, the remove button is rendered as a sibling inside a
/// `.sm-chip` wrapper so interactive controls are never nested.
///
/// Returns `None` for an invalid `id`, blank `label`, or invalid `form` /
/// `data-*` attributes.
pub fn chip<H: Host>(options: ChipOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() {
        return None;
    }

    let mut chip_classes = vec!["sm-chip", options.kind.class_name()];
    if options.selected {
        chip_classes.push("sm-chip--selected");
    }
    if options.disabled {
        chip_classes.push("sm-chip--disabled");
    }
    if options.remove.is_some() {
        chip_classes.push("sm-chip--removable");
    }

    let is_button = matches!(
        options.action,
        ChipAction::Submit(_) | ChipAction::Command(_)
    );
    let is_link = matches!(options.action, ChipAction::Link(_));

    let primary_tag = if is_link {
        "a"
    } else if is_button {
        "button"
    } else {
        "span"
    };

    let mut primary = Element::new(primary_tag);
    if options.remove.is_some() {
        primary.push_attr("class", "sm-chip__primary");
    } else {
        primary.push_attr("id", options.id.to_owned());
        primary.push_attr("class", chip_classes.join(" "));
    }

    match options.action {
        ChipAction::None => {}
        ChipAction::Link(href) => {
            if options.disabled {
                primary.push_attr("role", "link");
                primary.push_flag("aria-disabled", true);
            } else {
                primary.push_attr("href", href.into_string());
            }
        }
        ChipAction::Submit(submit) => {
            primary.push_attr("type", "submit");
            apply_submit_attrs(&mut primary, submit)?;
            if options.kind == ChipKind::Filter {
                primary.push_flag("aria-pressed", options.selected);
            }
            if options.disabled {
                primary.push_flag("disabled", true);
            }
        }
        ChipAction::Command(handler) => {
            primary.push_attr("type", "button");
            primary.push_event(Event::Click, handler);
            if options.kind == ChipKind::Filter {
                primary.push_flag("aria-pressed", options.selected);
            }
            if options.disabled {
                primary.push_flag("disabled", true);
            }
        }
    }

    if options.kind == ChipKind::Filter && options.selected {
        primary.push_child(icon_node(
            &IconSource::Symbol(MaterialSymbol::Check),
            Some("sm-chip__icon sm-chip__check"),
        ));
    } else if let Some(icon) = options.icon {
        primary.push_child(icon_node(&icon, Some("sm-chip__icon")));
    }

    primary.push_child(
        Element::new("span")
            .attr("class", "sm-chip__label")
            .text(options.label.to_owned())
            .into_node(),
    );

    if let Some(remove_action) = options.remove {
        // Re-set class cleanly on wrapper and keep primary class on inner control.
        let mut wrapper = Element::new("span")
            .attr("id", options.id.to_owned())
            .attr("class", chip_classes.join(" "));
        wrapper.push_density(options.density);
        wrapper.push_data_attrs(options.data_attrs)?;

        let mut remove_btn = Element::new("button").attr("class", "sm-chip__remove");
        match remove_action {
            ChipRemoveAction::Submit(submit) => {
                remove_btn.push_attr("type", "submit");
                apply_submit_attrs(&mut remove_btn, submit)?;
            }
            ChipRemoveAction::Command(handler) => {
                remove_btn.push_attr("type", "button");
                remove_btn.push_event(Event::Click, handler);
            }
        }
        let remove_aria = options
            .remove_label
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("Remove {}", options.label));
        remove_btn.push_attr("aria-label", remove_aria);
        if options.disabled {
            remove_btn.push_flag("disabled", true);
        }
        remove_btn.push_child(icon_node(
            &IconSource::Symbol(MaterialSymbol::Close),
            Some("sm-chip__remove-icon"),
        ));

        wrapper.push_child(primary.into_node());
        wrapper.push_child(remove_btn.into_node());
        Some(wrapper.into_node())
    } else {
        primary.push_density(options.density);
        primary.push_data_attrs(options.data_attrs)?;
        Some(primary.into_node())
    }
}

/// Options for a Material 3 chip group container (`<div role="group">`).
#[non_exhaustive]
pub struct ChipGroupOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub chips: Vec<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ChipGroupOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            chips: Vec::new(),
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn chip(mut self, slot: H::Slot) -> Self {
        self.chips.push(slot);
        self
    }

    pub fn chips(mut self, slots: impl IntoIterator<Item = H::Slot>) -> Self {
        self.chips.extend(slots);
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

/// Build a Material 3 chip group (`<div class="sm-chip-group" role="group">`).
///
/// Returns `None` for an invalid `id`, blank `label`, or invalid `data-*`
/// attributes.
pub fn chip_group<H: Host>(options: ChipGroupOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() {
        return None;
    }

    let mut group = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", "sm-chip-group")
        .attr("role", "group")
        .attr("aria-label", options.label.to_owned());
    group.push_density(options.density);
    group.push_data_attrs(options.data_attrs)?;

    for slot in options.chips {
        group.push_child(Node::Slot(slot));
    }

    Some(group.into_node())
}

// ---------------------------------------------------------------------------
// Badge
// ---------------------------------------------------------------------------

/// Visual form of a Material 3 badge.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeKind<'a> {
    /// Small 6px dot indicator.
    Dot,
    /// Compact numeric or short text badge pill.
    Label(&'a str),
}

/// Options for a Material 3 HTML badge.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadgeOptions<'a> {
    pub kind: BadgeKind<'a>,
    pub accessible_name: Option<&'a str>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> BadgeOptions<'a> {
    pub fn dot() -> Self {
        Self {
            kind: BadgeKind::Dot,
            accessible_name: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn label(text: &'a str) -> Self {
        Self {
            kind: BadgeKind::Label(text),
            accessible_name: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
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

/// Build a Material 3 HTML badge (`<span class="sm-badge">`).
///
/// Returns `None` for a `BadgeKind::Label` with blank text or invalid `data-*`
/// attributes.
pub fn badge<H: Host>(options: BadgeOptions<'_>) -> Option<Node<H>> {
    let mut el = Element::new("span");
    match options.kind {
        BadgeKind::Dot => {
            el.push_attr("class", "sm-badge sm-badge--dot");
            if let Some(name) = options.accessible_name.filter(|s| !s.trim().is_empty()) {
                el.push_attr("aria-label", name.to_owned());
            } else {
                el.push_flag("aria-hidden", true);
            }
        }
        BadgeKind::Label(text) => {
            if text.trim().is_empty() {
                return None;
            }
            el.push_attr("class", "sm-badge sm-badge--label");
            if let Some(name) = options.accessible_name.filter(|s| !s.trim().is_empty()) {
                el.push_attr("aria-label", name.to_owned());
            }
            el.push_child(Node::Text(Cow::Owned(text.to_owned())));
        }
    }
    el.push_data_attrs(options.data_attrs)?;
    Some(el.into_node())
}

// ---------------------------------------------------------------------------
// Snackbar (<surface-snackbar>)
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML snackbar (`<surface-snackbar>`).
#[non_exhaustive]
pub struct SnackbarOptions<'a, H: Host> {
    pub id: &'a str,
    pub message: &'a str,
    pub open: bool,
    pub action: Option<H::Slot>,
    pub dismissible: bool,
    pub dismiss_label: &'a str,
    pub timeout_ms: Option<u32>,
    pub on_close: Option<H::Handler>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SnackbarOptions<'a, H> {
    pub fn new(id: &'a str, message: &'a str) -> Self {
        Self {
            id,
            message,
            open: true,
            action: None,
            dismissible: false,
            dismiss_label: "Dismiss",
            timeout_ms: None,
            on_close: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn action(mut self, slot: H::Slot) -> Self {
        self.action = Some(slot);
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    pub fn dismiss_label(mut self, label: &'a str) -> Self {
        self.dismiss_label = label;
        self
    }

    pub fn timeout_ms(mut self, ms: u32) -> Self {
        self.timeout_ms = Some(ms);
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

/// Build a Material 3 HTML snackbar wrapped in `<surface-snackbar class="sm-snackbar-host">`.
///
/// Returns `None` for an invalid `id`, blank `message`, or invalid `data-*`
/// attributes.
pub fn snackbar<H: Host>(options: SnackbarOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.message.trim().is_empty() {
        return None;
    }

    let class = if options.open {
        "sm-snackbar sm-snackbar--open"
    } else {
        "sm-snackbar"
    };

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", class)
        .attr("role", "status")
        .attr("aria-live", "polite")
        .flag("aria-atomic", true);

    if !options.open {
        root.push_flag("hidden", true);
    }
    if let Some(ms) = options.timeout_ms {
        if ms > 0 {
            root.push_attr("data-sm-timeout-ms", ms.to_string());
        }
    }
    if let Some(handler) = options.on_close {
        root.push_event(Event::Close, handler);
    }
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    root.push_child(
        Element::new("span")
            .attr("class", "sm-snackbar__message")
            .text(options.message.to_owned())
            .into_node(),
    );

    if let Some(action) = options.action {
        root.push_child(
            Element::new("div")
                .attr("class", "sm-snackbar__action")
                .child(Node::Slot(action))
                .into_node(),
        );
    }

    if options.dismissible {
        let dismiss_label = if options.dismiss_label.trim().is_empty() {
            "Dismiss"
        } else {
            options.dismiss_label
        };
        root.push_child(
            Element::new("button")
                .attr("type", "button")
                .attr("class", "sm-snackbar__dismiss")
                .attr("aria-label", dismiss_label.to_owned())
                .flag("data-sm-snackbar-dismiss", true)
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::Close),
                    Some("sm-snackbar__dismiss-icon"),
                ))
                .into_node(),
        );
    }

    Some(
        Element::new("surface-snackbar")
            .attr("class", "sm-snackbar-host")
            .child(root.into_node())
            .into_node(),
    )
}

// ---------------------------------------------------------------------------
// Banner
// ---------------------------------------------------------------------------

/// Severity level for a [`banner`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BannerSeverity {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl BannerSeverity {
    fn class_name(self) -> &'static str {
        match self {
            Self::Info => "sm-banner--info",
            Self::Success => "sm-banner--success",
            Self::Warning => "sm-banner--warning",
            Self::Error => "sm-banner--error",
        }
    }

    fn default_role(self) -> &'static str {
        match self {
            Self::Info | Self::Success => "status",
            Self::Warning | Self::Error => "alert",
        }
    }

    fn default_icon(self) -> MaterialSymbol {
        match self {
            Self::Info => MaterialSymbol::Info,
            Self::Success => MaterialSymbol::CheckCircle,
            Self::Warning => MaterialSymbol::Warning,
            Self::Error => MaterialSymbol::Error,
        }
    }
}

/// Options for a Material 3 HTML banner (`role="alert"` or `role="status"`).
#[non_exhaustive]
pub struct BannerOptions<'a, H: Host> {
    pub id: &'a str,
    pub message: &'a str,
    pub title: Option<&'a str>,
    pub severity: BannerSeverity,
    pub role: Option<&'a str>,
    pub icon: Option<IconSource>,
    pub show_icon: bool,
    pub actions: Vec<H::Slot>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> BannerOptions<'a, H> {
    pub fn new(id: &'a str, message: &'a str) -> Self {
        Self {
            id,
            message,
            title: None,
            severity: BannerSeverity::Info,
            role: None,
            icon: None,
            show_icon: true,
            actions: Vec::new(),
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    pub fn severity(mut self, severity: BannerSeverity) -> Self {
        self.severity = severity;
        self
    }

    /// Override ARIA role (`"alert"` or `"status"`).
    pub fn role(mut self, role: &'a str) -> Self {
        self.role = Some(role);
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self.show_icon = true;
        self
    }

    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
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

/// Build a Material 3 HTML banner (`<div class="sm-banner" role="alert|status">`).
///
/// Returns `None` for an invalid `id`, blank `message`, a `role` other than
/// `"alert"` or `"status"`, or invalid `data-*` attributes.
pub fn banner<H: Host>(options: BannerOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.message.trim().is_empty() {
        return None;
    }

    let role: &'static str = match options.role {
        Some("alert") => "alert",
        Some("status") => "status",
        Some(_) => return None,
        None => options.severity.default_role(),
    };

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr(
            "class",
            format!("sm-banner {}", options.severity.class_name()),
        )
        .attr("role", role);
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    if options.show_icon {
        let icon_src = options
            .icon
            .unwrap_or_else(|| IconSource::Symbol(options.severity.default_icon()));
        root.push_child(
            Element::new("span")
                .attr("class", "sm-banner__icon")
                .child(icon_node(&icon_src, None))
                .into_node(),
        );
    }

    let mut content = Element::new("div").attr("class", "sm-banner__content");
    if let Some(title) = options.title.filter(|t| !t.trim().is_empty()) {
        content.push_child(
            Element::new("p")
                .attr("class", "sm-banner__title")
                .text(title.to_owned())
                .into_node(),
        );
    }
    content.push_child(
        Element::new("p")
            .attr("class", "sm-banner__message")
            .text(options.message.to_owned())
            .into_node(),
    );
    root.push_child(content.into_node());

    if !options.actions.is_empty() {
        let mut actions_el = Element::new("div").attr("class", "sm-banner__actions");
        for slot in options.actions {
            actions_el.push_child(Node::Slot(slot));
        }
        root.push_child(actions_el.into_node());
    }

    Some(root.into_node())
}

fn apply_submit_attrs<H: Host>(el: &mut Element<H>, submit: SubmitAction) -> Option<()> {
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
    Some(())
}

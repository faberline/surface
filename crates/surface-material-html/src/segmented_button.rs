//! Material 3 HTML segmented button component (`<surface-segmented-button>`).

use std::borrow::Cow;
use std::collections::HashSet;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::button::SubmitAction;
use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Selection mode of a Material 3 segmented button group.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SegmentedSelection {
    #[default]
    Single,
    Multiple,
}

impl SegmentedSelection {
    fn data_value(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multiple",
        }
    }
}

/// Action performed by an individual segment button.
#[non_exhaustive]
pub enum SegmentAction<H: Host> {
    /// Form submit button (`<button type="submit">`).
    Submit(SubmitAction),
    /// Command button (`<button type="button">`) with a click handler.
    Command(H::Handler),
}

/// A single segment item inside a [`segmented_button`].
#[non_exhaustive]
pub struct SegmentItem<'a, H: Host> {
    pub id: &'a str,
    pub label: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub icon: Option<IconSource>,
    pub selected: bool,
    pub disabled: bool,
    pub action: SegmentAction<H>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SegmentItem<'a, H> {
    /// Create a labeled segment item.
    pub fn new(id: &'a str, label: &'a str, action: SegmentAction<H>) -> Self {
        Self {
            id,
            label: Some(label),
            accessible_name: None,
            icon: None,
            selected: false,
            disabled: false,
            action,
            data_attrs: Vec::new(),
        }
    }

    /// Create an icon-only segment item with a required accessible name.
    pub fn icon_only(
        id: &'a str,
        accessible_name: &'a str,
        icon: impl Into<IconSource>,
        action: SegmentAction<H>,
    ) -> Self {
        Self {
            id,
            label: None,
            accessible_name: Some(accessible_name),
            icon: Some(icon.into()),
            selected: false,
            disabled: false,
            action,
            data_attrs: Vec::new(),
        }
    }

    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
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

    pub fn data(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.data_attrs.push((name.into(), value.into()));
        self
    }
}

/// Options for a Material 3 HTML segmented button (`<surface-segmented-button>`).
#[non_exhaustive]
pub struct SegmentedButtonOptions<'a, H: Host> {
    pub id: &'a str,
    pub label: &'a str,
    pub selection: SegmentedSelection,
    pub segments: Vec<SegmentItem<'a, H>>,
    pub show_check: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SegmentedButtonOptions<'a, H> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            selection: SegmentedSelection::Single,
            segments: Vec::new(),
            show_check: true,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn selection(mut self, selection: SegmentedSelection) -> Self {
        self.selection = selection;
        self
    }

    pub fn segment(mut self, segment: SegmentItem<'a, H>) -> Self {
        self.segments.push(segment);
        self
    }

    pub fn segments(mut self, segments: impl IntoIterator<Item = SegmentItem<'a, H>>) -> Self {
        self.segments.extend(segments);
        self
    }

    pub fn show_check(mut self, show: bool) -> Self {
        self.show_check = show;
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

/// Build a Material 3 HTML segmented button wrapped in `<surface-segmented-button class="sm-segmented-button-host">`.
///
/// Enforces roving `tabindex` (`0` on the active selected enabled segment, or the
/// first enabled segment; `-1` on all others).
///
/// Returns `None` for an invalid `id`, blank `label`, fewer than 2 or more than
/// 5 segments, duplicate or invalid segment IDs, unnamed segments, or invalid
/// `form` / `data-*` attributes.
pub fn segmented_button<H: Host>(options: SegmentedButtonOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.label.trim().is_empty()
        || !(2..=5).contains(&options.segments.len())
    {
        return None;
    }

    let mut seen_ids = HashSet::with_capacity(options.segments.len());
    for seg in &options.segments {
        if !is_valid_id(seg.id) || !seen_ids.insert(seg.id) {
            return None;
        }
        let has_label = seg.label.is_some_and(|l| !l.trim().is_empty());
        let has_a11y_icon = seg.icon.is_some()
            && seg
                .accessible_name
                .is_some_and(|n| !n.trim().is_empty());
        if !has_label && !has_a11y_icon {
            return None;
        }
    }

    let roving_index = options
        .segments
        .iter()
        .position(|s| s.selected && !s.disabled)
        .or_else(|| options.segments.iter().position(|s| !s.disabled));

    let group_role = match options.selection {
        SegmentedSelection::Single => "radiogroup",
        SegmentedSelection::Multiple => "group",
    };

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", "sm-segmented")
        .attr("role", group_role)
        .attr("aria-label", options.label.to_owned());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    for (idx, seg) in options.segments.into_iter().enumerate() {
        let mut classes = vec!["sm-segmented__item"];
        if seg.selected {
            classes.push("sm-segmented__item--selected");
        }
        let label_text = seg.label.filter(|l| !l.trim().is_empty());
        if label_text.is_none() {
            classes.push("sm-segmented__item--icon-only");
        }

        let mut btn = Element::new("button").attr("id", seg.id.to_owned());
        match seg.action {
            SegmentAction::Submit(submit) => {
                btn.push_attr("type", "submit");
                apply_submit_attrs(&mut btn, submit)?;
            }
            SegmentAction::Command(handler) => {
                btn.push_attr("type", "button");
                btn.push_event(Event::Click, handler);
            }
        }

        match options.selection {
            SegmentedSelection::Single => {
                btn.push_attr("role", "radio");
                btn.push_flag("aria-checked", seg.selected);
            }
            SegmentedSelection::Multiple => {
                btn.push_flag("aria-pressed", seg.selected);
            }
        }

        if let Some(a11y) = seg.accessible_name.filter(|s| !s.trim().is_empty()) {
            btn.push_attr("aria-label", a11y.to_owned());
        }

        let tabindex = if roving_index == Some(idx) { "0" } else { "-1" };
        btn.push_attr("tabindex", tabindex);
        btn.push_attr("class", classes.join(" "));
        if seg.disabled {
            btn.push_flag("disabled", true);
        }
        btn.push_data_attrs(seg.data_attrs)?;

        if options.show_check {
            let mut check_wrap = Element::new("span")
                .attr("class", "sm-segmented__check-wrap")
                .flag("aria-hidden", true)
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::Check),
                    Some("sm-segmented__check"),
                ));
            if !seg.selected {
                check_wrap.push_flag("hidden", true);
            }
            btn.push_child(check_wrap.into_node());
        }

        if let Some(icon) = seg.icon {
            let mut icon_wrap = Element::new("span")
                .attr("class", "sm-segmented__icon-wrap")
                .flag("aria-hidden", true)
                .child(icon_node(&icon, Some("sm-segmented__icon")));
            if options.show_check && seg.selected && label_text.is_some() {
                icon_wrap.push_flag("hidden", true);
            }
            btn.push_child(icon_wrap.into_node());
        }

        if let Some(label) = label_text {
            btn.push_child(
                Element::new("span")
                    .attr("class", "sm-segmented__label")
                    .text(label.to_owned())
                    .into_node(),
            );
        }

        root.push_child(btn.into_node());
    }

    Some(
        Element::new("surface-segmented-button")
            .attr("class", "sm-segmented-button-host")
            .attr("data-sm-selection", options.selection.data_value())
            .flag("data-sm-show-check", options.show_check)
            .child(root.into_node())
            .into_node(),
    )
}

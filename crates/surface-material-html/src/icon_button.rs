//! Material 3 HTML icon button component (`<surface-icon-button>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::button::ButtonAction;
use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{apply_submit_attrs, is_valid_id, Element, Event, Node};

/// Visual container style of a Material 3 icon button.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconButtonAppearance {
    #[default]
    Standard,
    Filled,
    Tonal,
    Outlined,
}

impl IconButtonAppearance {
    fn class_name(self) -> &'static str {
        match self {
            Self::Standard => "sm-icon-button--standard",
            Self::Filled => "sm-icon-button--filled",
            Self::Tonal => "sm-icon-button--tonal",
            Self::Outlined => "sm-icon-button--outlined",
        }
    }
}

/// Size preset for a Material 3 icon button (`ExtraSmall` through `ExtraLarge`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconButtonSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl IconButtonSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::ExtraSmall => "sm-icon-button--extra-small",
            Self::Small => "sm-icon-button--small",
            Self::Medium => "sm-icon-button--medium",
            Self::Large => "sm-icon-button--large",
            Self::ExtraLarge => "sm-icon-button--extra-large",
        }
    }
}

/// Width proportion of an Expressive Material 3 icon button.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconButtonWidth {
    #[default]
    Default,
    Narrow,
    Wide,
}

impl IconButtonWidth {
    fn class_name(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Narrow => Some("sm-icon-button--narrow"),
            Self::Wide => Some("sm-icon-button--wide"),
        }
    }
}

/// Resting corner shape of a Material 3 icon button (swaps when toggled on).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconButtonShape {
    #[default]
    Round,
    Square,
}

impl IconButtonShape {
    fn class_name(self) -> &'static str {
        match self {
            Self::Round => "sm-icon-button--round",
            Self::Square => "sm-icon-button--square",
        }
    }
}

/// Options for a Material 3 HTML icon button (`<surface-icon-button>`).
#[non_exhaustive]
pub struct IconButtonOptions<'a, H: Host> {
    pub id: &'a str,
    pub accessible_name: &'a str,
    pub icon: IconSource,
    pub selected_icon: Option<IconSource>,
    pub appearance: IconButtonAppearance,
    pub size: IconButtonSize,
    pub width: IconButtonWidth,
    pub shape: IconButtonShape,
    pub action: ButtonAction<H>,
    /// Toggle state (`aria-pressed`). Rejected when `action` is `ButtonAction::Link`.
    pub selected: Option<bool>,
    pub disabled: bool,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> IconButtonOptions<'a, H> {
    pub fn new(
        id: &'a str,
        accessible_name: &'a str,
        icon: impl Into<IconSource>,
        action: ButtonAction<H>,
    ) -> Self {
        Self {
            id,
            accessible_name,
            icon: icon.into(),
            selected_icon: None,
            appearance: IconButtonAppearance::Standard,
            size: IconButtonSize::Small,
            width: IconButtonWidth::Default,
            shape: IconButtonShape::Round,
            action,
            selected: None,
            disabled: false,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn selected_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.selected_icon = Some(icon.into());
        self
    }

    pub fn appearance(mut self, appearance: IconButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn size(mut self, size: IconButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn width(mut self, width: IconButtonWidth) -> Self {
        self.width = width;
        self
    }

    pub fn shape(mut self, shape: IconButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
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

    pub fn data(
        mut self,
        name: impl Into<Cow<'static, str>>,
        value: impl Into<Cow<'static, str>>,
    ) -> Self {
        self.data_attrs.push((name.into(), value.into()));
        self
    }
}

/// Build a Material 3 HTML icon button wrapped in `<surface-icon-button class="sm-icon-button-host">`.
///
/// Returns `None` for an invalid `id`, blank `accessible_name`, `selected.is_some()`
/// on a `Link`, or invalid `form` / `data-*` attributes.
pub fn icon_button<H: Host>(options: IconButtonOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.accessible_name.trim().is_empty() {
        return None;
    }
    let is_link = matches!(options.action, ButtonAction::Link(_));
    if options.selected.is_some() && is_link {
        return None;
    }

    let mut classes = vec![
        "sm-icon-button",
        options.appearance.class_name(),
        options.size.class_name(),
        options.shape.class_name(),
    ];
    if let Some(w) = options.width.class_name() {
        classes.push(w);
    }
    if options.selected == Some(true) {
        classes.push("sm-icon-button--selected");
    }

    let mut el = Element::new(if is_link { "a" } else { "button" });
    el.push_attr("id", options.id.to_owned());

    match options.action {
        ButtonAction::Submit(submit) => {
            el.push_attr("type", "submit");
            apply_submit_attrs(&mut el, submit)?;
        }
        ButtonAction::Link(href) => {
            if !options.disabled {
                el.push_attr("href", href.into_string());
            }
        }
        ButtonAction::Command(handler) => {
            el.push_attr("type", "button");
            el.push_event(Event::Click, handler);
        }
    }

    el.push_attr("class", classes.join(" "));
    if is_link && options.disabled {
        el.push_attr("role", "link");
        el.push_flag("aria-disabled", true);
    }
    el.push_attr("aria-label", options.accessible_name.to_owned());
    if let Some(pressed) = options.selected {
        el.push_flag("aria-pressed", pressed);
    }
    if !is_link && options.disabled {
        el.push_flag("disabled", true);
    }
    el.push_density(options.density);
    el.push_data_attrs(options.data_attrs)?;

    if let Some(sel_icon) = options.selected_icon {
        let is_selected = options.selected == Some(true);
        let mut unselected_wrap = Element::new("span")
            .attr(
                "class",
                "sm-icon-button__icon-slot sm-icon-button__icon-slot--unselected",
            )
            .child(icon_node(&options.icon, Some("sm-icon-button__icon")));
        if is_selected {
            unselected_wrap.push_flag("hidden", true);
        }
        let mut selected_wrap = Element::new("span")
            .attr(
                "class",
                "sm-icon-button__icon-slot sm-icon-button__icon-slot--selected",
            )
            .child(icon_node(&sel_icon, Some("sm-icon-button__icon")));
        if !is_selected {
            selected_wrap.push_flag("hidden", true);
        }
        el.push_child(unselected_wrap.into_node());
        el.push_child(selected_wrap.into_node());
    } else {
        el.push_child(icon_node(&options.icon, Some("sm-icon-button__icon")));
    }

    Some(
        Element::new("surface-icon-button")
            .attr("class", "sm-icon-button-host")
            .child(el.into_node())
            .into_node(),
    )
}

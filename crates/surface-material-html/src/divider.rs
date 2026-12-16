//! Material 3 HTML Divider component (`<hr>` / `role="separator"`).

use std::borrow::Cow;

use crate::host::Host;
use crate::node::{Element, Node};

/// Inline inset margin style of a Material 3 divider.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerInset {
    #[default]
    Full,
    Leading,
    Middle,
}

impl DividerInset {
    fn class_name(self) -> &'static str {
        match self {
            Self::Full => "sm-divider--full",
            Self::Leading => "sm-divider--inset",
            Self::Middle => "sm-divider--middle-inset",
        }
    }
}

/// Orientation of a Material 3 divider.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerOrientation {
    #[default]
    Horizontal,
    Vertical,
}

impl DividerOrientation {
    fn class_name(self) -> &'static str {
        match self {
            Self::Horizontal => "sm-divider--horizontal",
            Self::Vertical => "sm-divider--vertical",
        }
    }
}

/// Stroke weight of a Material 3 divider (density-invariant `1px` or `8px`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DividerWeight {
    #[default]
    Regular,
    Heavy,
}

impl DividerWeight {
    fn class_name(self) -> &'static str {
        match self {
            Self::Regular => "sm-divider--regular",
            Self::Heavy => "sm-divider--heavy",
        }
    }
}

/// Options for a Material 3 HTML divider.
#[non_exhaustive]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DividerOptions<'a> {
    pub inset: DividerInset,
    pub orientation: DividerOrientation,
    pub weight: DividerWeight,
    pub decorative: bool,
    pub label: Option<&'a str>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> DividerOptions<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn inset(mut self, inset: DividerInset) -> Self {
        self.inset = inset;
        self
    }

    pub fn orientation(mut self, orientation: DividerOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn vertical(mut self) -> Self {
        self.orientation = DividerOrientation::Vertical;
        self
    }

    pub fn weight(mut self, weight: DividerWeight) -> Self {
        self.weight = weight;
        self
    }

    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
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

/// Build a Material 3 HTML divider (`<hr>` when horizontal, `<div role="separator" aria-orientation="vertical">` when vertical).
///
/// Returns `None` for invalid `data-*` attributes.
pub fn divider<H: Host>(options: DividerOptions<'_>) -> Option<Node<H>> {
    let class = format!(
        "sm-divider {} {} {}",
        options.orientation.class_name(),
        options.inset.class_name(),
        options.weight.class_name(),
    );

    let mut el = match options.orientation {
        DividerOrientation::Horizontal => Element::new("hr").attr("class", class),
        DividerOrientation::Vertical => Element::new("div")
            .attr("class", class)
            .attr("role", "separator")
            .attr("aria-orientation", "vertical"),
    };

    if options.decorative {
        el.push_flag("aria-hidden", true);
    } else if let Some(lbl) = options.label.filter(|s| !s.trim().is_empty()) {
        el.push_attr("aria-label", lbl.to_owned());
    }

    el.push_data_attrs(options.data_attrs)?;
    Some(el.into_node())
}

//! Material 3 HTML Progress Indicators (Linear & Circular) and Expressive
//! Loading Indicator.

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::node::{is_valid_id, Element, Node};

/// Geometry kind of a Material 3 progress indicator.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressKind {
    #[default]
    Linear,
    Circular,
}

impl ProgressKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Linear => "sm-progress--linear",
            Self::Circular => "sm-progress--circular",
        }
    }
}

/// Track style of a Material 3 progress indicator (`Flat` or M3 Expressive `Wavy`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressShape {
    #[default]
    Flat,
    Wavy,
}

impl ProgressShape {
    fn class_name(self) -> &'static str {
        match self {
            Self::Flat => "sm-progress--flat",
            Self::Wavy => "sm-progress--wavy",
        }
    }
}

/// Options for a Material 3 HTML progress indicator (`role="progressbar"`).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressIndicatorOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: ProgressKind,
    pub shape: ProgressShape,
    /// `None` for indeterminate; `Some(0.0..=1.0)` for determinate progress.
    pub value: Option<f32>,
    pub value_text: Option<&'a str>,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> ProgressIndicatorOptions<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: ProgressKind::Linear,
            shape: ProgressShape::Flat,
            value: None,
            value_text: None,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn linear(id: &'a str, label: &'a str) -> Self {
        Self::new(id, label).kind(ProgressKind::Linear)
    }

    pub fn circular(id: &'a str, label: &'a str) -> Self {
        Self::new(id, label).kind(ProgressKind::Circular)
    }

    pub fn kind(mut self, kind: ProgressKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn shape(mut self, shape: ProgressShape) -> Self {
        self.shape = shape;
        self
    }

    /// Set determinate progress fraction in `0.0..=1.0`.
    pub fn value(mut self, value: f32) -> Self {
        self.value = Some(value);
        self
    }

    pub fn value_text(mut self, text: &'a str) -> Self {
        self.value_text = Some(text);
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

/// Build a Material 3 Linear or Circular progress indicator (`role="progressbar"`).
///
/// Returns `None` for an invalid `id`, blank `label`, a determinate `value`
/// outside `0.0..=1.0` or non-finite, or invalid `data-*` attributes.
pub fn progress_indicator<H: Host>(options: ProgressIndicatorOptions<'_>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() {
        return None;
    }

    let pct: Option<u32> = match options.value {
        None => None,
        Some(v) => {
            if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                return None;
            }
            Some((v * 100.0).round() as u32)
        }
    };

    let mut classes = vec![
        "sm-progress",
        options.kind.class_name(),
        options.shape.class_name(),
    ];
    if pct.is_some() {
        classes.push("sm-progress--determinate");
    } else {
        classes.push("sm-progress--indeterminate");
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "))
        .attr("role", "progressbar")
        .attr("aria-label", options.label.to_owned());

    if let Some(p) = pct {
        root.push_attr("aria-valuemin", "0");
        root.push_attr("aria-valuemax", "100");
        root.push_attr("aria-valuenow", p.to_string());
        root.push_attr("data-sm-progress", p.to_string());
    }
    if let Some(vt) = options.value_text.filter(|s| !s.trim().is_empty()) {
        root.push_attr("aria-valuetext", vt.to_owned());
    }
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    match options.kind {
        ProgressKind::Linear => {
            let mut native = Element::new("progress")
                .attr("class", "sm-progress__native")
                .attr("max", "100")
                .flag("aria-hidden", true);
            if let Some(p) = pct {
                native.push_attr("value", p.to_string());
                native.push_child(Node::Text(Cow::Owned(format!("{p}%"))));
            }
            root.push_child(native.into_node());
            if pct.is_none() {
                root.push_child(
                    Element::new("span")
                        .attr("class", "sm-progress__bar")
                        .flag("aria-hidden", true)
                        .into_node(),
                );
            }
        }
        ProgressKind::Circular => {
            let wavy = options.shape == ProgressShape::Wavy;
            let mut indicator = if wavy {
                Element::new("path")
                    .attr("class", "sm-progress__indicator-circle")
                    .attr("d", wavy_ring_path())
            } else {
                Element::new("circle")
                    .attr("class", "sm-progress__indicator-circle")
                    .attr("cx", "24")
                    .attr("cy", "24")
                    .attr("r", "20")
            }
            .attr("pathLength", "100");
            if let Some(p) = pct {
                let offset = 100u32.saturating_sub(p);
                indicator.push_attr("stroke-dasharray", "100");
                indicator.push_attr("stroke-dashoffset", offset.to_string());
            }
            let svg = Element::new("svg")
                .attr("class", "sm-progress__svg")
                .attr("viewBox", "0 0 48 48")
                .flag("aria-hidden", true)
                .attr("focusable", "false")
                .child(
                    if wavy {
                        Element::new("path")
                            .attr("class", "sm-progress__track-circle")
                            .attr("d", wavy_ring_path())
                    } else {
                        Element::new("circle")
                            .attr("class", "sm-progress__track-circle")
                            .attr("cx", "24")
                            .attr("cy", "24")
                            .attr("r", "20")
                    }
                    .into_node(),
                )
                .child(indicator.into_node());
            root.push_child(svg.into_node());
        }
    }

    Some(root.into_node())
}

/// Closed wave around the 48x48 viewBox: radius 20 plus a 1.5 sine ripple with
/// 12 crests, sampled in 144 steps. Used by the wavy circular indicator.
fn wavy_ring_path() -> String {
    const STEPS: usize = 144;
    const CRESTS: f32 = 12.0;
    let mut d = String::new();
    for i in 0..STEPS {
        let theta = i as f32 / STEPS as f32 * std::f32::consts::TAU;
        let r = 20.0 + 1.5 * (CRESTS * theta).sin();
        let (x, y) = (24.0 + r * theta.cos(), 24.0 + r * theta.sin());
        d.push_str(if i == 0 { "M" } else { "L" });
        d.push_str(&format!("{x:.2} {y:.2}"));
    }
    d.push('Z');
    d
}

/// Convenience builder for a Linear Material 3 progress indicator.
pub fn linear_progress<H: Host>(options: ProgressIndicatorOptions<'_>) -> Option<Node<H>> {
    progress_indicator(options.kind(ProgressKind::Linear))
}

/// Convenience builder for a Circular Material 3 progress indicator.
pub fn circular_progress<H: Host>(options: ProgressIndicatorOptions<'_>) -> Option<Node<H>> {
    progress_indicator(options.kind(ProgressKind::Circular))
}

// ---------------------------------------------------------------------------
// M3 Expressive Loading Indicator
// ---------------------------------------------------------------------------

/// Presentation style of an M3 Expressive loading indicator.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LoadingIndicatorKind {
    #[default]
    Default,
    Contained,
}

impl LoadingIndicatorKind {
    fn class_name(self) -> &'static str {
        match self {
            Self::Default => "sm-loading--default",
            Self::Contained => "sm-loading--contained",
        }
    }
}

/// Options for a Material 3 Expressive loading indicator.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadingIndicatorOptions<'a> {
    pub id: &'a str,
    pub label: &'a str,
    pub kind: LoadingIndicatorKind,
    pub density: Option<Density>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a> LoadingIndicatorOptions<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            kind: LoadingIndicatorKind::Default,
            density: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn kind(mut self, kind: LoadingIndicatorKind) -> Self {
        self.kind = kind;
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

/// Soft-scallop 4-lobe Expressive loading silhouette in `0 0 48 48` viewBox.
const EXPRESSIVE_LOADER_PATH: &str =
    "M24 5 C29 5 31 11 35 13 C39 15 43 19 43 24 C43 29 39 33 35 35 C31 37 29 43 24 43 C19 43 17 37 13 35 C9 33 5 29 5 24 C5 19 9 15 13 13 C17 11 19 5 24 5 Z";

/// Build a Material 3 Expressive loading indicator (`role="progressbar" aria-busy="true"`).
///
/// Automatically halts rotation/morph under `@media (prefers-reduced-motion: reduce)`.
///
/// Returns `None` for an invalid `id`, blank `label`, or invalid `data-*` attributes.
pub fn loading_indicator<H: Host>(options: LoadingIndicatorOptions<'_>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.label.trim().is_empty() {
        return None;
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", format!("sm-loading {}", options.kind.class_name()))
        .attr("role", "progressbar")
        .attr("aria-label", options.label.to_owned())
        .flag("aria-busy", true);
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    let svg = Element::new("svg")
        .attr("class", "sm-loading__svg")
        .attr("viewBox", "0 0 48 48")
        .flag("aria-hidden", true)
        .attr("focusable", "false")
        .child(
            Element::new("path")
                .attr("class", "sm-loading__shape")
                .attr("d", EXPRESSIVE_LOADER_PATH)
                .into_node(),
        );
    root.push_child(svg.into_node());
    Some(root.into_node())
}

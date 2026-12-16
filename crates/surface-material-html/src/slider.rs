//! Material 3 HTML slider component (`<surface-slider>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Visual track thickness preset for a Material 3 slider.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

impl SliderSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::ExtraSmall => "sm-slider--extra-small",
            Self::Small => "sm-slider--small",
            Self::Medium => "sm-slider--medium",
            Self::Large => "sm-slider--large",
            Self::ExtraLarge => "sm-slider--extra-large",
        }
    }
}

/// Options for a Material 3 HTML slider (`<surface-slider>` wrapping `<input type="range">`).
#[non_exhaustive]
pub struct SliderOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub min: f64,
    pub max: f64,
    pub value: f64,
    pub step: Option<f64>,
    pub size: SliderSize,
    pub show_value_indicator: bool,
    pub value_text: Option<&'a str>,
    pub leading_icon: Option<IconSource>,
    pub trailing_icon: Option<IconSource>,
    pub disabled: bool,
    pub density: Option<Density>,
    pub on_input: Option<H::Handler>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> SliderOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            min: 0.0,
            max: 100.0,
            value: 0.0,
            step: None,
            size: SliderSize::Small,
            show_value_indicator: true,
            value_text: None,
            leading_icon: None,
            trailing_icon: None,
            disabled: false,
            density: None,
            on_input: None,
            on_change: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    pub fn size(mut self, size: SliderSize) -> Self {
        self.size = size;
        self
    }

    pub fn show_value_indicator(mut self, show: bool) -> Self {
        self.show_value_indicator = show;
        self
    }

    pub fn value_text(mut self, text: &'a str) -> Self {
        self.value_text = Some(text);
        self
    }

    pub fn leading_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    pub fn trailing_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.trailing_icon = Some(icon.into());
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

/// Build a Material 3 HTML slider wrapped in `<surface-slider class="sm-slider-host">`.
///
/// Returns `None` for an invalid `id`, blank `name` or `label`, non-finite
/// `min`/`max`/`value`, `min >= max`, non-positive/non-finite `step`, or
/// invalid `data-*` attributes.
pub fn slider<H: Host>(options: SliderOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }
    if !options.min.is_finite()
        || !options.max.is_finite()
        || !options.value.is_finite()
        || options.min >= options.max
    {
        return None;
    }
    if let Some(step) = options.step {
        if !step.is_finite() || step <= 0.0 {
            return None;
        }
    }

    let clamped = options.value.clamp(options.min, options.max);
    let value_str = fmt_f64(clamped);

    let mut classes = vec!["sm-slider", options.size.class_name()];
    if options.step.is_some() {
        classes.push("sm-slider--discrete");
    }
    if options.disabled {
        classes.push("sm-slider--disabled");
    }

    let mut input = Element::new("input")
        .attr("id", options.id.to_owned())
        .attr("class", "sm-slider__input")
        .attr("type", "range")
        .attr("name", options.name.to_owned())
        .attr("min", fmt_f64(options.min))
        .attr("max", fmt_f64(options.max))
        .attr("value", value_str.clone());

    if let Some(step) = options.step {
        input.push_attr("step", fmt_f64(step));
    }
    if let Some(vt) = options.value_text.filter(|s| !s.trim().is_empty()) {
        input.push_attr("aria-valuetext", vt.to_owned());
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

    let mut control = Element::new("div").attr("class", "sm-slider__control");
    if let Some(icon) = options.leading_icon {
        control.push_child(
            Element::new("span")
                .attr("class", "sm-slider__icon sm-slider__icon--leading")
                .child(icon_node(&icon, None))
                .into_node(),
        );
    }

    let mut track_wrap = Element::new("div")
        .attr("class", "sm-slider__track-wrap")
        .child(input.into_node());

    if let Some(step) = options.step {
        let stop_count = ((options.max - options.min) / step).floor() as usize + 1;
        if (2..=25).contains(&stop_count) {
            let mut stops = Element::new("div")
                .attr("class", "sm-slider__stops")
                .flag("aria-hidden", true);
            for i in 0..stop_count {
                let stop_val = options.min + (i as f64) * step;
                let active = stop_val <= clamped + f64::EPSILON;
                let stop_class = if active {
                    "sm-slider__stop sm-slider__stop--active"
                } else {
                    "sm-slider__stop"
                };
                stops.push_child(
                    Element::new("span")
                        .attr("class", stop_class)
                        .attr("data-sm-stop-value", fmt_f64(stop_val))
                        .into_node(),
                );
            }
            track_wrap.push_child(stops.into_node());
        }
    }

    if options.show_value_indicator {
        let display = options
            .value_text
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&value_str);
        track_wrap.push_child(
            Element::new("output")
                .attr("class", "sm-slider__bubble")
                .attr("for", options.id.to_owned())
                .flag("aria-hidden", true)
                .text(display.to_owned())
                .into_node(),
        );
    }

    control.push_child(track_wrap.into_node());

    if let Some(icon) = options.trailing_icon {
        control.push_child(
            Element::new("span")
                .attr("class", "sm-slider__icon sm-slider__icon--trailing")
                .child(icon_node(&icon, None))
                .into_node(),
        );
    }

    let mut root = Element::new("div").attr("class", classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(
        Element::new("label")
            .attr("class", "sm-slider__label")
            .attr("for", options.id.to_owned())
            .text(options.label.to_owned())
            .into_node(),
    );
    root.push_child(control.into_node());

    Some(
        Element::new("surface-slider")
            .attr("class", "sm-slider-host")
            .child(root.into_node())
            .into_node(),
    )
}

fn fmt_f64(value: f64) -> String {
    if value == 0.0 {
        return String::from("0");
    }
    let formatted = format!("{value:.4}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" {
        String::from("0")
    } else {
        trimmed.to_owned()
    }
}

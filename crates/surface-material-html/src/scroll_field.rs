//! Material 3 HTML scroll field (drum/wheel selector) component (`<surface-scroll-field>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Visual size preset of a Material 3 scroll field.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollFieldSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ScrollFieldSize {
    fn class_name(self) -> &'static str {
        match self {
            Self::Small => "sm-scroll-field--small",
            Self::Medium => "sm-scroll-field--medium",
            Self::Large => "sm-scroll-field--large",
        }
    }
}

/// A named choice inside [`ScrollFieldKind::Choices`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ScrollChoice<'a> {
    pub id: &'a str,
    pub label: &'a str,
}

impl<'a> ScrollChoice<'a> {
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self { id, label }
    }
}

/// Value domain of a [`scroll_field`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScrollFieldKind<'a> {
    Numeric {
        min: i64,
        max: i64,
        step: i64,
        value: i64,
        unit: Option<&'a str>,
    },
    Choices {
        options: Vec<ScrollChoice<'a>>,
        selected_id: Option<&'a str>,
    },
}

/// Options for a Material 3 HTML scroll field (`<surface-scroll-field>`).
#[non_exhaustive]
pub struct ScrollFieldOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub kind: ScrollFieldKind<'a>,
    pub size: ScrollFieldSize,
    pub looping: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub required: bool,
    pub density: Option<Density>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> ScrollFieldOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str, kind: ScrollFieldKind<'a>) -> Self {
        Self {
            id,
            name,
            label,
            kind,
            size: ScrollFieldSize::Medium,
            looping: false,
            supporting_text: None,
            error: None,
            disabled: false,
            required: false,
            density: None,
            on_change: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn size(mut self, size: ScrollFieldSize) -> Self {
        self.size = size;
        self
    }

    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }

    pub fn supporting_text(mut self, text: &'a str) -> Self {
        self.supporting_text = Some(text);
        self
    }

    pub fn error(mut self, error: &'a str) -> Self {
        self.error = Some(error);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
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

/// Build a Material 3 HTML scroll field wrapped in `<surface-scroll-field class="sm-scroll-field-host">`.
///
/// Emits a zero-JS native `<input type="number" role="spinbutton">` (for
/// `Numeric`) or `<select>` (for `Choices`) paired with step buttons and a
/// snap-scroll drum wheel.
///
/// Returns `None` for an invalid `id`, blank `name` or `label`, invalid numeric
/// bounds (`min >= max` or `step <= 0`), empty choices, invalid choice entries,
/// or invalid `data-*` attributes.
pub fn scroll_field<H: Host>(options: ScrollFieldOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }

    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let has_error = active_error.is_some();
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let support_id = support_text.map(|_| format!("{}-support", options.id));

    let mut classes = vec!["sm-scroll-field", options.size.class_name()];
    if has_error {
        classes.push("sm-scroll-field--error");
    }
    if options.disabled {
        classes.push("sm-scroll-field--disabled");
    }

    let mut wheel = Element::new("ul")
        .attr("class", "sm-scroll-field__wheel")
        .flag("aria-hidden", true);
    let mut native_control: Element<H>;
    let mut unit_label: Option<&str> = None;

    match options.kind {
        ScrollFieldKind::Numeric {
            min,
            max,
            step,
            value,
            unit,
        } => {
            if min >= max || step <= 0 {
                return None;
            }
            let clamped = value.clamp(min, max);
            unit_label = unit.filter(|u| !u.trim().is_empty());

            native_control = Element::new("input")
                .attr("id", options.id.to_owned())
                .attr("class", "sm-scroll-field__input")
                .attr("type", "number")
                .attr("role", "spinbutton")
                .attr("name", options.name.to_owned())
                .attr("min", min.to_string())
                .attr("max", max.to_string())
                .attr("step", step.to_string())
                .attr("value", clamped.to_string())
                .attr("aria-valuemin", min.to_string())
                .attr("aria-valuemax", max.to_string())
                .attr("aria-valuenow", clamped.to_string());

            let total_steps = ((max - min) / step).min(60);
            for i in 0..=total_steps {
                let v = min + i * step;
                let item_class = if v == clamped {
                    "sm-scroll-field__option sm-scroll-field__option--active"
                } else {
                    "sm-scroll-field__option"
                };
                wheel.push_child(
                    Element::new("li")
                        .attr("class", item_class)
                        .attr("data-sm-scroll-value", v.to_string())
                        .text(v.to_string())
                        .into_node(),
                );
            }
        }
        ScrollFieldKind::Choices {
            options: choices,
            selected_id,
        } => {
            if choices.is_empty() {
                return None;
            }
            native_control = Element::new("select")
                .attr("id", options.id.to_owned())
                .attr("class", "sm-scroll-field__select")
                .attr("name", options.name.to_owned());

            let active_id = selected_id.unwrap_or(choices[0].id);
            for choice in choices {
                if choice.id.trim().is_empty() || choice.label.trim().is_empty() {
                    return None;
                }
                let is_selected = choice.id == active_id;
                let mut opt_el = Element::new("option")
                    .attr("value", choice.id.to_owned())
                    .text(choice.label.to_owned());
                if is_selected {
                    opt_el.push_flag("selected", true);
                }
                native_control.push_child(opt_el.into_node());

                let item_class = if is_selected {
                    "sm-scroll-field__option sm-scroll-field__option--active"
                } else {
                    "sm-scroll-field__option"
                };
                wheel.push_child(
                    Element::new("li")
                        .attr("class", item_class)
                        .attr("data-sm-scroll-value", choice.id.to_owned())
                        .text(choice.label.to_owned())
                        .into_node(),
                );
            }
        }
    }

    if options.required {
        native_control.push_flag("required", true);
    }
    if options.disabled {
        native_control.push_flag("disabled", true);
    }
    if has_error {
        native_control.push_flag("aria-invalid", true);
    }
    if let Some(ref sid) = support_id {
        native_control.push_attr("aria-describedby", sid.clone());
    }
    if let Some(handler) = options.on_change {
        native_control.push_event(Event::Change, handler);
    }

    let mut dec_btn = Element::new("button")
        .attr("type", "button")
        .attr("class", "sm-scroll-field__step sm-scroll-field__step--dec")
        .attr("aria-label", format!("Previous {}", options.label))
        .flag("data-sm-scroll-step", true)
        .attr("data-sm-step-dir", "-1")
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::KeyboardArrowUp),
            Some("sm-scroll-field__step-icon"),
        ));
    let mut inc_btn = Element::new("button")
        .attr("type", "button")
        .attr("class", "sm-scroll-field__step sm-scroll-field__step--inc")
        .attr("aria-label", format!("Next {}", options.label))
        .flag("data-sm-scroll-step", true)
        .attr("data-sm-step-dir", "1")
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::KeyboardArrowDown),
            Some("sm-scroll-field__step-icon"),
        ));
    if options.disabled {
        dec_btn.push_flag("disabled", true);
        inc_btn.push_flag("disabled", true);
    }

    let mut body = Element::new("div")
        .attr("class", "sm-scroll-field__body")
        .child(dec_btn.into_node())
        .child(native_control.into_node());
    if let Some(unit) = unit_label {
        body.push_child(
            Element::new("span")
                .attr("class", "sm-scroll-field__unit")
                .text(unit.to_owned())
                .into_node(),
        );
    }
    body.push_child(inc_btn.into_node());

    let mut root = Element::new("div")
        .attr("class", classes.join(" "))
        .flag("data-sm-looping", options.looping);
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(
        Element::new("label")
            .attr("class", "sm-scroll-field__label")
            .attr("for", options.id.to_owned())
            .text(options.label.to_owned())
            .into_node(),
    );
    root.push_child(body.into_node());
    root.push_child(wheel.into_node());

    if let (Some(text), Some(sid)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-scroll-field__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-scroll-field")
            .attr("class", "sm-scroll-field-host")
            .child(root.into_node())
            .into_node(),
    )
}

//! Material 3 HTML Time Picker component (Input, Dial, and Scroll modes)
//! (`<surface-time-picker>`).

use std::borrow::Cow;

use surface_material_tokens::Density;

use crate::host::Host;
use crate::node::{is_valid_id, Element, Event, Node};

/// Interaction layout mode of a Material 3 time picker.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimePickerMode {
    #[default]
    Input,
    Dial,
    Scroll,
}

impl TimePickerMode {
    fn class_name(self) -> &'static str {
        match self {
            Self::Input => "sm-time-picker--input",
            Self::Dial => "sm-time-picker--dial",
            Self::Scroll => "sm-time-picker--scroll",
        }
    }

    fn data_value(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Dial => "dial",
            Self::Scroll => "scroll",
        }
    }
}

/// 24-hour or 12-hour (AM/PM) clock display format.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TimeClockFormat {
    #[default]
    Hour24,
    Hour12,
}

impl TimeClockFormat {
    fn data_value(self) -> &'static str {
        match self {
            Self::Hour24 => "24h",
            Self::Hour12 => "12h",
        }
    }
}

/// Options for a Material 3 HTML Time Picker (`<surface-time-picker>`).
#[non_exhaustive]
pub struct TimePickerOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub mode: TimePickerMode,
    pub format: TimeClockFormat,
    /// Valid hour in `0..=23`.
    pub hour: Option<u8>,
    /// Valid minute in `0..=59`.
    pub minute: Option<u8>,
    pub open: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub required: bool,
    pub density: Option<Density>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> TimePickerOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            mode: TimePickerMode::Input,
            format: TimeClockFormat::Hour24,
            hour: None,
            minute: None,
            open: false,
            supporting_text: None,
            error: None,
            disabled: false,
            required: false,
            density: None,
            on_change: None,
            data_attrs: Vec::new(),
        }
    }

    pub fn mode(mut self, mode: TimePickerMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn format(mut self, format: TimeClockFormat) -> Self {
        self.format = format;
        self
    }

    pub fn time(mut self, hour: u8, minute: u8) -> Self {
        self.hour = Some(hour);
        self.minute = Some(minute);
        self
    }

    pub fn hour(mut self, hour: u8) -> Self {
        self.hour = Some(hour);
        self
    }

    pub fn minute(mut self, minute: u8) -> Self {
        self.minute = Some(minute);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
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

/// Build a Material 3 HTML Time Picker wrapped in `<surface-time-picker class="sm-time-picker-host">`.
///
/// Emits a zero-JS progressive `<input type="time">` fallback paired with
/// interactive hour/minute spinbuttons, optional AM/PM period selector, and
/// mode-specific Dial or Scroll controls (strictly CSP-safe, zero inline styles).
///
/// Returns `None` for an invalid `id`, blank `name` or `label`, `hour > 23`,
/// `minute > 59`, or invalid `data-*` attributes.
pub fn time_picker<H: Host>(options: TimePickerOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id) || options.name.trim().is_empty() || options.label.trim().is_empty()
    {
        return None;
    }
    if options.hour.is_some_and(|h| h > 23) || options.minute.is_some_and(|m| m > 59) {
        return None;
    }

    let hour24 = options.hour.unwrap_or(9);
    let minute = options.minute.unwrap_or(0);
    let is_pm = hour24 >= 12;
    let display_hour = match options.format {
        TimeClockFormat::Hour24 => hour24,
        TimeClockFormat::Hour12 => match hour24 % 12 {
            0 => 12,
            h => h,
        },
    };
    let (min_hour, max_hour) = match options.format {
        TimeClockFormat::Hour24 => (0u8, 23u8),
        TimeClockFormat::Hour12 => (1u8, 12u8),
    };

    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let has_error = active_error.is_some();
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let support_id = support_text.map(|_| format!("{}-support", options.id));
    let native_id = format!("{}-native", options.id);
    let hour_id = format!("{}-hour", options.id);
    let minute_id = format!("{}-minute", options.id);

    let mut classes = vec!["sm-time-picker", options.mode.class_name()];
    if options.open {
        classes.push("sm-time-picker--open");
    }
    if has_error {
        classes.push("sm-time-picker--error");
    }
    if options.disabled {
        classes.push("sm-time-picker--disabled");
    }

    let mut native_input = Element::new("input")
        .attr("id", native_id.clone())
        .attr("class", "sm-time-picker__native")
        .attr("type", "time")
        .attr("name", options.name.to_owned())
        .flag("data-sm-time-native", true);
    if options.hour.is_some() || options.minute.is_some() {
        native_input.push_attr("value", format!("{hour24:02}:{minute:02}"));
    }
    if options.required {
        native_input.push_flag("required", true);
    }
    if options.disabled {
        native_input.push_flag("disabled", true);
    }
    if has_error {
        native_input.push_flag("aria-invalid", true);
    }
    if let Some(ref sid) = support_id {
        native_input.push_attr("aria-describedby", sid.clone());
    }
    if let Some(handler) = options.on_change {
        native_input.push_event(Event::Change, handler);
    }

    let mut hour_input = Element::new("input")
        .attr("id", hour_id.clone())
        .attr("class", "sm-time-picker__segment sm-time-picker__hour")
        .attr("type", "text")
        .attr("inputmode", "numeric")
        .attr("role", "spinbutton")
        .attr("aria-label", format!("{} hour", options.label))
        .attr("aria-valuemin", min_hour.to_string())
        .attr("aria-valuemax", max_hour.to_string())
        .attr("aria-valuenow", display_hour.to_string())
        .attr("value", format!("{display_hour:02}"))
        .attr("maxlength", "2")
        .flag("data-sm-time-hour", true);
    let mut minute_input = Element::new("input")
        .attr("id", minute_id.clone())
        .attr("class", "sm-time-picker__segment sm-time-picker__minute")
        .attr("type", "text")
        .attr("inputmode", "numeric")
        .attr("role", "spinbutton")
        .attr("aria-label", format!("{} minute", options.label))
        .attr("aria-valuemin", "0")
        .attr("aria-valuemax", "59")
        .attr("aria-valuenow", minute.to_string())
        .attr("value", format!("{minute:02}"))
        .attr("maxlength", "2")
        .flag("data-sm-time-minute", true);

    if options.disabled {
        hour_input.push_flag("disabled", true);
        minute_input.push_flag("disabled", true);
    }

    let mut segments = Element::new("div")
        .attr("class", "sm-time-picker__segments")
        .attr("role", "group")
        .attr("aria-label", options.label.to_owned())
        .child(
            Element::new("div")
                .attr("class", "sm-time-picker__field")
                .child(hour_input.into_node())
                .child(
                    Element::new("label")
                        .attr("class", "sm-time-picker__unit")
                        .attr("for", hour_id)
                        .text("Hour")
                        .into_node(),
                )
                .into_node(),
        )
        .child(
            Element::new("span")
                .attr("class", "sm-time-picker__colon")
                .flag("aria-hidden", true)
                .text(":")
                .into_node(),
        )
        .child(
            Element::new("div")
                .attr("class", "sm-time-picker__field")
                .child(minute_input.into_node())
                .child(
                    Element::new("label")
                        .attr("class", "sm-time-picker__unit")
                        .attr("for", minute_id)
                        .text("Minute")
                        .into_node(),
                )
                .into_node(),
        );

    if options.format == TimeClockFormat::Hour12 {
        let mut am_btn = Element::new("button")
            .attr("type", "button")
            .attr(
                "class",
                if !is_pm {
                    "sm-time-picker__period-btn sm-time-picker__period-btn--active"
                } else {
                    "sm-time-picker__period-btn"
                },
            )
            .flag("aria-pressed", !is_pm)
            .attr("data-sm-time-period", "am")
            .text("AM");
        let mut pm_btn = Element::new("button")
            .attr("type", "button")
            .attr(
                "class",
                if is_pm {
                    "sm-time-picker__period-btn sm-time-picker__period-btn--active"
                } else {
                    "sm-time-picker__period-btn"
                },
            )
            .flag("aria-pressed", is_pm)
            .attr("data-sm-time-period", "pm")
            .text("PM");
        if options.disabled {
            am_btn.push_flag("disabled", true);
            pm_btn.push_flag("disabled", true);
        }
        segments.push_child(
            Element::new("div")
                .attr("class", "sm-time-picker__period")
                .attr("role", "group")
                .attr("aria-label", "Period")
                .child(am_btn.into_node())
                .child(pm_btn.into_node())
                .into_node(),
        );
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "))
        .attr("data-sm-time-mode", options.mode.data_value())
        .attr("data-sm-time-format", options.format.data_value())
        .attr("data-sm-hour", hour24.to_string())
        .attr("data-sm-minute", minute.to_string());
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;

    root.push_child(
        Element::new("label")
            .attr("class", "sm-time-picker__label")
            .attr("for", native_id)
            .text(options.label.to_owned())
            .into_node(),
    );
    root.push_child(native_input.into_node());
    root.push_child(segments.into_node());

    if options.mode == TimePickerMode::Dial {
        let mut dial = Element::new("div")
            .attr("class", "sm-time-picker__dial")
            .attr("role", "listbox")
            .attr("aria-label", "Clock face")
            .attr("data-sm-dial-step", (display_hour % 12).to_string());
        dial.push_child(
            Element::new("span")
                .attr("class", "sm-time-picker__dial-hand")
                .flag("aria-hidden", true)
                .into_node(),
        );
        for tick in 1..=12u8 {
            let active = (display_hour % 12) == (tick % 12);
            let tick_class = if active {
                "sm-time-picker__dial-mark sm-time-picker__dial-mark--active"
            } else {
                "sm-time-picker__dial-mark"
            };
            let mut mark = Element::new("button")
                .attr("type", "button")
                .attr("class", tick_class)
                .attr("role", "option")
                .flag("aria-selected", active)
                .attr("data-sm-dial-value", tick.to_string())
                .text(tick.to_string());
            if options.disabled {
                mark.push_flag("disabled", true);
            }
            dial.push_child(mark.into_node());
        }
        root.push_child(dial.into_node());
    }

    if let (Some(text), Some(sid)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-time-picker__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-time-picker")
            .attr("class", "sm-time-picker-host")
            .child(root.into_node())
            .into_node(),
    )
}

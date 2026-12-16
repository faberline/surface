//! Material 3 HTML Date Picker, Date Range Picker, and Docked Date Picker
//! components (`<surface-date-picker>`).

use std::borrow::Cow;

use surface_material_tokens::{Density, MaterialSymbol};

use crate::host::Host;
use crate::icon::{icon_node, IconSource};
use crate::node::{is_valid_id, Element, Event, Node};

/// Validated Gregorian calendar date (`year`, `month: 1..=12`, `day: 1..=days_in_month`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl CalendarDate {
    /// Construct a validated Gregorian calendar date, returning `None` for invalid month/day.
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month < 1 || month > 12 {
            return None;
        }
        let max_day = days_in_month(year, month);
        if day < 1 || day > max_day {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Format as ISO-8601 `YYYY-MM-DD` (zero-padded for `<input type="date">`).
    pub fn format_iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }

    /// Day of week (`0 = Sunday`, `1 = Monday`, ..., `6 = Saturday`).
    pub const fn weekday(self) -> u8 {
        // Sakamoto's algorithm for Gregorian weekday (0 = Sunday).
        const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let y = if self.month < 3 {
            self.year - 1
        } else {
            self.year
        };
        let w = (y + y / 4 - y / 100 + y / 400 + T[(self.month - 1) as usize] + self.day as i32)
            .rem_euclid(7);
        w as u8
    }
}

/// Number of days in a Gregorian `(year, month)` (`month` in `1..=12`).
pub const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAY_ABBRS: [(&str, &str); 7] = [
    ("S", "Sunday"),
    ("M", "Monday"),
    ("T", "Tuesday"),
    ("W", "Wednesday"),
    ("T", "Thursday"),
    ("F", "Friday"),
    ("S", "Saturday"),
];

// ---------------------------------------------------------------------------
// Modal Date Picker
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML Modal Date Picker (`<surface-date-picker>`).
#[non_exhaustive]
pub struct DatePickerOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub value: Option<CalendarDate>,
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    pub display_month: Option<(i32, u8)>,
    pub first_day_of_week: u8,
    pub open: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub required: bool,
    pub density: Option<Density>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> DatePickerOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            value: None,
            min: None,
            max: None,
            display_month: None,
            first_day_of_week: 0,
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

    pub fn value(mut self, date: CalendarDate) -> Self {
        self.value = Some(date);
        self
    }

    pub fn min(mut self, date: CalendarDate) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: CalendarDate) -> Self {
        self.max = Some(date);
        self
    }

    pub fn display_month(mut self, year: i32, month: u8) -> Self {
        self.display_month = Some((year, month));
        self
    }

    pub fn first_day_of_week(mut self, day: u8) -> Self {
        self.first_day_of_week = day;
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

/// Build a Material 3 HTML Modal Date Picker wrapped in `<surface-date-picker>`.
pub fn date_picker<H: Host>(options: DatePickerOptions<'_, H>) -> Option<Node<H>> {
    build_single_date_picker(
        options.id,
        options.name,
        options.label,
        options.value,
        options.min,
        options.max,
        options.display_month,
        options.first_day_of_week,
        options.open,
        options.supporting_text,
        options.error,
        options.disabled,
        options.required,
        options.density,
        options.on_change,
        options.data_attrs,
        true,
    )
}

// ---------------------------------------------------------------------------
// Docked Date Picker
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML Docked Date Picker (`<surface-date-picker>`).
#[non_exhaustive]
pub struct DockedDatePickerOptions<'a, H: Host> {
    pub id: &'a str,
    pub name: &'a str,
    pub label: &'a str,
    pub value: Option<CalendarDate>,
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    pub display_month: Option<(i32, u8)>,
    pub first_day_of_week: u8,
    pub open: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub required: bool,
    pub density: Option<Density>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> DockedDatePickerOptions<'a, H> {
    pub fn new(id: &'a str, name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            name,
            label,
            value: None,
            min: None,
            max: None,
            display_month: None,
            first_day_of_week: 0,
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

    pub fn value(mut self, date: CalendarDate) -> Self {
        self.value = Some(date);
        self
    }

    pub fn min(mut self, date: CalendarDate) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: CalendarDate) -> Self {
        self.max = Some(date);
        self
    }

    pub fn display_month(mut self, year: i32, month: u8) -> Self {
        self.display_month = Some((year, month));
        self
    }

    pub fn first_day_of_week(mut self, day: u8) -> Self {
        self.first_day_of_week = day;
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

/// Build a Material 3 HTML Docked Date Picker wrapped in `<surface-date-picker>`.
pub fn docked_date_picker<H: Host>(options: DockedDatePickerOptions<'_, H>) -> Option<Node<H>> {
    build_single_date_picker(
        options.id,
        options.name,
        options.label,
        options.value,
        options.min,
        options.max,
        options.display_month,
        options.first_day_of_week,
        options.open,
        options.supporting_text,
        options.error,
        options.disabled,
        options.required,
        options.density,
        options.on_change,
        options.data_attrs,
        false,
    )
}

// ---------------------------------------------------------------------------
// Date Range Picker
// ---------------------------------------------------------------------------

/// Options for a Material 3 HTML Date Range Picker (`<surface-date-picker>`).
#[non_exhaustive]
pub struct DateRangePickerOptions<'a, H: Host> {
    pub id: &'a str,
    pub start_name: &'a str,
    pub end_name: &'a str,
    pub label: &'a str,
    pub start: Option<CalendarDate>,
    pub end: Option<CalendarDate>,
    pub min: Option<CalendarDate>,
    pub max: Option<CalendarDate>,
    pub display_month: Option<(i32, u8)>,
    pub first_day_of_week: u8,
    pub open: bool,
    pub supporting_text: Option<&'a str>,
    pub error: Option<&'a str>,
    pub disabled: bool,
    pub required: bool,
    pub density: Option<Density>,
    pub on_change: Option<H::Handler>,
    pub data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
}

impl<'a, H: Host> DateRangePickerOptions<'a, H> {
    pub fn new(id: &'a str, start_name: &'a str, end_name: &'a str, label: &'a str) -> Self {
        Self {
            id,
            start_name,
            end_name,
            label,
            start: None,
            end: None,
            min: None,
            max: None,
            display_month: None,
            first_day_of_week: 0,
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

    pub fn range(mut self, start: Option<CalendarDate>, end: Option<CalendarDate>) -> Self {
        self.start = start;
        self.end = end;
        self
    }

    pub fn min(mut self, date: CalendarDate) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: CalendarDate) -> Self {
        self.max = Some(date);
        self
    }

    pub fn display_month(mut self, year: i32, month: u8) -> Self {
        self.display_month = Some((year, month));
        self
    }

    pub fn first_day_of_week(mut self, day: u8) -> Self {
        self.first_day_of_week = day;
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

/// Build a Material 3 HTML Date Range Picker wrapped in `<surface-date-picker>`.
pub fn date_range_picker<H: Host>(options: DateRangePickerOptions<'_, H>) -> Option<Node<H>> {
    if !is_valid_id(options.id)
        || options.start_name.trim().is_empty()
        || options.end_name.trim().is_empty()
        || options.label.trim().is_empty()
        || options.first_day_of_week > 6
    {
        return None;
    }
    if let (Some(min), Some(max)) = (options.min, options.max) {
        if min > max {
            return None;
        }
    }
    if let (Some(s), Some(e)) = (options.start, options.end) {
        if s > e {
            return None;
        }
    }

    let (year, month) =
        resolve_display_month(options.display_month, options.start.or(options.end))?;
    let active_error = if options.disabled {
        None
    } else {
        options.error.filter(|s| !s.trim().is_empty())
    };
    let has_error = active_error.is_some();
    let support_text = active_error.or_else(|| options.supporting_text.filter(|s| !s.is_empty()));
    let support_id = support_text.map(|_| format!("{}-support", options.id));
    let panel_id = format!("{}-panel", options.id);

    let start_id = format!("{}-start", options.id);
    let end_id = format!("{}-end", options.id);

    let start_input = build_date_input(
        &start_id,
        options.start_name,
        options.start,
        options.min,
        options.max,
        options.disabled,
        options.required,
        has_error,
        support_id.as_deref(),
        None,
        "data-sm-date-start",
    );
    let end_input = build_date_input(
        &end_id,
        options.end_name,
        options.end,
        options.min,
        options.max,
        options.disabled,
        options.required,
        has_error,
        support_id.as_deref(),
        options.on_change,
        "data-sm-date-end",
    );

    let mut toggle = Element::new("button")
        .attr("type", "button")
        .attr("class", "sm-date-picker__toggle")
        .attr("aria-label", format!("Open {} calendar", options.label))
        .attr("aria-haspopup", "dialog")
        .flag("aria-expanded", options.open)
        .attr("aria-controls", panel_id.clone())
        .flag("data-sm-date-toggle", true)
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::CalendarToday),
            Some("sm-date-picker__toggle-icon"),
        ));
    if options.disabled {
        toggle.push_flag("disabled", true);
    }

    let fields = Element::new("div")
        .attr(
            "class",
            "sm-date-picker__field sm-date-picker__field--range",
        )
        .child(
            Element::new("label")
                .attr("class", "sm-date-picker__label")
                .attr("for", start_id)
                .text(format!("{} start", options.label))
                .into_node(),
        )
        .child(start_input.into_node())
        .child(
            Element::new("label")
                .attr("class", "sm-date-picker__label")
                .attr("for", end_id)
                .text(format!("{} end", options.label))
                .into_node(),
        )
        .child(end_input.into_node())
        .child(toggle.into_node());

    let panel = build_calendar_panel(
        &panel_id,
        options.label,
        year,
        month,
        options.first_day_of_week,
        options.start,
        options.end,
        options.min,
        options.max,
        options.open,
        true,
    );

    let mut classes = vec![
        "sm-date-picker",
        "sm-date-picker--range",
        "sm-date-picker--modal",
    ];
    if has_error {
        classes.push("sm-date-picker--error");
    }
    if options.disabled {
        classes.push("sm-date-picker--disabled");
    }

    let mut root = Element::new("div")
        .attr("id", options.id.to_owned())
        .attr("class", classes.join(" "));
    root.push_density(options.density);
    root.push_data_attrs(options.data_attrs)?;
    root.push_child(fields.into_node());
    root.push_child(panel.into_node());

    if let (Some(text), Some(sid)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-date-picker__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-date-picker")
            .attr("class", "sm-date-picker-host")
            .attr("data-sm-picker-mode", "range")
            .attr("data-sm-first-day", options.first_day_of_week.to_string())
            .child(root.into_node())
            .into_node(),
    )
}

#[allow(clippy::too_many_arguments)]
fn build_single_date_picker<H: Host>(
    id: &str,
    name: &str,
    label: &str,
    value: Option<CalendarDate>,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    display_month: Option<(i32, u8)>,
    first_day_of_week: u8,
    open: bool,
    supporting_text: Option<&str>,
    error: Option<&str>,
    disabled: bool,
    required: bool,
    density: Option<Density>,
    on_change: Option<H::Handler>,
    data_attrs: Vec<(Cow<'static, str>, Cow<'static, str>)>,
    is_modal: bool,
) -> Option<Node<H>> {
    if !is_valid_id(id)
        || name.trim().is_empty()
        || label.trim().is_empty()
        || first_day_of_week > 6
    {
        return None;
    }
    if let (Some(lo), Some(hi)) = (min, max) {
        if lo > hi {
            return None;
        }
    }

    let (year, month) = resolve_display_month(display_month, value)?;
    let active_error = if disabled {
        None
    } else {
        error.filter(|s| !s.trim().is_empty())
    };
    let has_error = active_error.is_some();
    let support_text = active_error.or_else(|| supporting_text.filter(|s| !s.is_empty()));
    let support_id = support_text.map(|_| format!("{id}-support"));
    let input_id = format!("{id}-input");
    let panel_id = format!("{id}-panel");

    let input = build_date_input(
        &input_id,
        name,
        value,
        min,
        max,
        disabled,
        required,
        has_error,
        support_id.as_deref(),
        on_change,
        "data-sm-date-input",
    );

    let mut toggle = Element::new("button")
        .attr("type", "button")
        .attr("class", "sm-date-picker__toggle")
        .attr("aria-label", format!("Open {label} calendar"))
        .attr("aria-haspopup", "dialog")
        .flag("aria-expanded", open)
        .attr("aria-controls", panel_id.clone())
        .flag("data-sm-date-toggle", true)
        .child(icon_node(
            &IconSource::Symbol(MaterialSymbol::CalendarToday),
            Some("sm-date-picker__toggle-icon"),
        ));
    if disabled {
        toggle.push_flag("disabled", true);
    }

    let field = Element::new("div")
        .attr("class", "sm-date-picker__field")
        .child(
            Element::new("label")
                .attr("class", "sm-date-picker__label")
                .attr("for", input_id)
                .text(label.to_owned())
                .into_node(),
        )
        .child(
            Element::new("div")
                .attr("class", "sm-date-picker__control")
                .child(input.into_node())
                .child(toggle.into_node())
                .into_node(),
        );

    let panel = build_calendar_panel(
        &panel_id,
        label,
        year,
        month,
        first_day_of_week,
        value,
        None,
        min,
        max,
        open,
        is_modal,
    );

    let mode_class = if is_modal {
        "sm-date-picker--modal"
    } else {
        "sm-date-picker--docked"
    };
    let mut classes = vec!["sm-date-picker", mode_class];
    if open {
        classes.push("sm-date-picker--open");
    }
    if has_error {
        classes.push("sm-date-picker--error");
    }
    if disabled {
        classes.push("sm-date-picker--disabled");
    }

    let mut root = Element::new("div")
        .attr("id", id.to_owned())
        .attr("class", classes.join(" "))
        .attr("data-sm-placement", "bottom-start");
    root.push_density(density);
    root.push_data_attrs(data_attrs)?;
    root.push_child(field.into_node());
    root.push_child(panel.into_node());

    if let (Some(text), Some(sid)) = (support_text, support_id) {
        root.push_child(
            Element::new("p")
                .attr("id", sid)
                .attr("class", "sm-date-picker__support")
                .text(text.to_owned())
                .into_node(),
        );
    }

    Some(
        Element::new("surface-date-picker")
            .attr("class", "sm-date-picker-host")
            .attr(
                "data-sm-picker-mode",
                if is_modal { "modal" } else { "docked" },
            )
            .attr("data-sm-first-day", first_day_of_week.to_string())
            .child(root.into_node())
            .into_node(),
    )
}

fn resolve_display_month(
    explicit: Option<(i32, u8)>,
    fallback: Option<CalendarDate>,
) -> Option<(i32, u8)> {
    match explicit {
        Some((y, m)) => {
            if (1..=12).contains(&m) {
                Some((y, m))
            } else {
                None
            }
        }
        None => Some(match fallback {
            Some(d) => (d.year, d.month),
            None => (2026, 12),
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn build_date_input<H: Host>(
    id: &str,
    name: &str,
    value: Option<CalendarDate>,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    disabled: bool,
    required: bool,
    has_error: bool,
    support_id: Option<&str>,
    on_change: Option<H::Handler>,
    marker_attr: &'static str,
) -> Element<H> {
    let mut input = Element::new("input")
        .attr("id", id.to_owned())
        .attr("class", "sm-date-picker__input")
        .attr("type", "date")
        .attr("name", name.to_owned())
        .flag(marker_attr, true);
    if let Some(d) = value {
        input.push_attr("value", d.format_iso());
    }
    if let Some(lo) = min {
        input.push_attr("min", lo.format_iso());
    }
    if let Some(hi) = max {
        input.push_attr("max", hi.format_iso());
    }
    if required {
        input.push_flag("required", true);
    }
    if disabled {
        input.push_flag("disabled", true);
    }
    if has_error {
        input.push_flag("aria-invalid", true);
    }
    if let Some(sid) = support_id {
        input.push_attr("aria-describedby", sid.to_owned());
    }
    if let Some(handler) = on_change {
        input.push_event(Event::Change, handler);
    }
    input
}

#[allow(clippy::too_many_arguments)]
fn build_calendar_panel<H: Host>(
    panel_id: &str,
    label: &str,
    year: i32,
    month: u8,
    first_day_of_week: u8,
    selected_start: Option<CalendarDate>,
    selected_end: Option<CalendarDate>,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
    open: bool,
    is_modal: bool,
) -> Element<H> {
    let month_title = format!("{} {year}", MONTH_NAMES[(month - 1) as usize]);

    let header = Element::new("div")
        .attr("class", "sm-date-picker__header")
        .child(
            Element::new("button")
                .attr("type", "button")
                .attr("class", "sm-date-picker__nav")
                .attr("aria-label", "Previous month")
                .flag("data-sm-date-prev", true)
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::ChevronLeft),
                    Some("sm-date-picker__nav-icon"),
                ))
                .into_node(),
        )
        .child(
            Element::new("span")
                .attr("class", "sm-date-picker__month-label")
                .attr("aria-live", "polite")
                .attr("data-sm-year", year.to_string())
                .attr("data-sm-month", month.to_string())
                .text(month_title.clone())
                .into_node(),
        )
        .child(
            Element::new("button")
                .attr("type", "button")
                .attr("class", "sm-date-picker__nav")
                .attr("aria-label", "Next month")
                .flag("data-sm-date-next", true)
                .child(icon_node(
                    &IconSource::Symbol(MaterialSymbol::ChevronRight),
                    Some("sm-date-picker__nav-icon"),
                ))
                .into_node(),
        );

    let mut head_row = Element::new("tr");
    for offset in 0..7u8 {
        let idx = ((first_day_of_week + offset) % 7) as usize;
        let (short, full) = WEEKDAY_ABBRS[idx];
        head_row.push_child(
            Element::new("th")
                .attr("scope", "col")
                .attr("abbr", full)
                .attr("class", "sm-date-picker__weekday")
                .text(short)
                .into_node(),
        );
    }
    let thead = Element::new("thead").child(head_row.into_node());

    let total_days = days_in_month(year, month);
    let first_wd = CalendarDate::new(year, month, 1)
        .map(CalendarDate::weekday)
        .unwrap_or(0);
    let leading_blanks = (first_wd + 7 - first_day_of_week) % 7;

    let mut focus_day: Option<u8> = None;
    if let Some(sel) = selected_start {
        if sel.year == year && sel.month == month && !is_out_of_bounds(sel, min, max) {
            focus_day = Some(sel.day);
        }
    }
    if focus_day.is_none() {
        for d in 1..=total_days {
            if let Some(cd) = CalendarDate::new(year, month, d) {
                if !is_out_of_bounds(cd, min, max) {
                    focus_day = Some(d);
                    break;
                }
            }
        }
    }

    let mut tbody = Element::new("tbody");
    let mut day_num: u8 = 1;
    let total_cells = leading_blanks as usize + total_days as usize;
    let rows = total_cells.div_ceil(7);

    for r in 0..rows {
        let mut tr = Element::new("tr");
        for c in 0..7usize {
            let cell_idx = r * 7 + c;
            if cell_idx < leading_blanks as usize || day_num > total_days {
                tr.push_child(
                    Element::new("td")
                        .attr("class", "sm-date-picker__cell sm-date-picker__cell--empty")
                        .into_node(),
                );
            } else {
                let d = day_num;
                day_num += 1;
                let date = CalendarDate {
                    year,
                    month,
                    day: d,
                };
                let disabled_day = is_out_of_bounds(date, min, max);
                let is_selected = selected_start == Some(date) || selected_end == Some(date);
                let in_range = match (selected_start, selected_end) {
                    (Some(s), Some(e)) => date > s && date < e,
                    _ => false,
                };

                let mut btn_classes = vec!["sm-date-picker__day"];
                if is_selected {
                    btn_classes.push("sm-date-picker__day--selected");
                } else if in_range {
                    btn_classes.push("sm-date-picker__day--in-range");
                }

                // The button names the full date. `aria-selected` belongs to
                // the gridcell (WAI-ARIA grid pattern), not the button.
                let full_name = format!(
                    "{}, {} {d}, {year}",
                    WEEKDAY_ABBRS[date.weekday() as usize % 7].1,
                    MONTH_NAMES[(month - 1) as usize]
                );
                let mut btn = Element::new("button")
                    .attr("type", "button")
                    .attr("class", btn_classes.join(" "))
                    .attr("data-sm-date", date.format_iso())
                    .attr("aria-label", full_name)
                    .attr("tabindex", if focus_day == Some(d) { "0" } else { "-1" })
                    .text(d.to_string());
                if disabled_day {
                    btn.push_flag("disabled", true);
                }

                tr.push_child(
                    Element::new("td")
                        .attr("class", "sm-date-picker__cell")
                        .attr("role", "gridcell")
                        .attr("aria-selected", if is_selected { "true" } else { "false" })
                        .child(btn.into_node())
                        .into_node(),
                );
            }
        }
        tbody.push_child(tr.into_node());
    }

    let grid = Element::new("table")
        .attr("class", "sm-date-picker__grid")
        .attr("role", "grid")
        .attr("aria-label", month_title)
        .child(thead.into_node())
        .child(tbody.into_node());

    let footer = Element::new("div")
        .attr("class", "sm-date-picker__actions")
        .child(
            Element::new("button")
                .attr("type", "button")
                .attr("class", "sm-date-picker__action-btn")
                .flag("data-sm-date-close", true)
                .text("Close")
                .into_node(),
        );

    let surface = Element::new("div")
        .attr("class", "sm-date-picker__surface")
        .child(header.into_node())
        .child(grid.into_node())
        .child(footer.into_node());

    if is_modal {
        let mut dlg = Element::new("dialog")
            .attr("id", panel_id.to_owned())
            .attr("class", "sm-date-picker__dialog")
            .attr("aria-label", format!("Choose {label}"))
            .child(surface.into_node());
        if open {
            dlg.push_flag("open", true);
        }
        dlg
    } else {
        let mut panel = Element::new("div")
            .attr("id", panel_id.to_owned())
            .attr("class", "sm-date-picker__panel")
            .attr("role", "dialog")
            .attr("aria-label", format!("Choose {label}"))
            .child(surface.into_node());
        if !open {
            panel.push_flag("hidden", true);
        }
        panel
    }
}

fn is_out_of_bounds(
    date: CalendarDate,
    min: Option<CalendarDate>,
    max: Option<CalendarDate>,
) -> bool {
    min.is_some_and(|lo| date < lo) || max.is_some_and(|hi| date > hi)
}

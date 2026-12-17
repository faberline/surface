# HTML Pickers (Date Picker, Date Range Picker, Docked Date Picker, Time Picker)

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md), [HTML Dialog](dialog.md), and
[Web Components](web-components.md) first.

This specification covers the two MD3 Picker families for
`surface-material-html`, completing all 40/40 MD3 families:

- `date_picker`, `date_range_picker`, `docked_date_picker` (`crates/surface-material-html/src/date_picker.rs`, `<surface-date-picker>`)
- `time_picker` (`crates/surface-material-html/src/time_picker.rs`, `<surface-time-picker>`)

---

## Date Pickers (`<surface-date-picker>`)

Three builders share a calendar date model (`CalendarDate { year: i32, month: u8, day: u8 }`, validated for real Gregorian dates):

- `date_picker<H: Host>(options: DatePickerOptions<'_, H>) -> Option<Node<H>>` — Modal single-date calendar + input mode toggle
- `date_range_picker<H: Host>(options: DateRangePickerOptions<'_, H>) -> Option<Node<H>>` — Modal start/end date range picker
- `docked_date_picker<H: Host>(options: DockedDatePickerOptions<'_, H>) -> Option<Node<H>>` — Inline `<input type="date">` field + calendar button opening an anchored popup panel

Host wrapper: `<surface-date-picker class="sm-date-picker-host">`

### Common options

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank form `name` and accessible `label` |
| `value` / `range` | `None` | Selected `CalendarDate` (or `(Option<CalendarDate>, Option<CalendarDate>)` for range) |
| `min`, `max` | `None` | Optional inclusive `CalendarDate` bounds; out-of-range days are disabled |
| `display_month` | Selected or current month | `(year, month)` shown in the SSR calendar grid |
| `first_day_of_week` | `0` (Sunday) | `0..=6` (`0 = Sun`, `1 = Mon`, …) |
| `open` | `false` | SSR open state for modal `<dialog>` or docked popup |
| `supporting_text`, `error` | `None` | Linked via `aria-describedby` and `aria-invalid="true"` |
| `disabled`, `required` | `false` | Native `<input>` flags |
| `density` | `None` | Optional `data-sm-density` (day cells scale 40→32dp; coarse pointers keep 48×48dp hit targets) |
| `on_change` | `None` | `Event::Change` attached to the underlying native `<input>` |
| `data_attrs` | `[]` | Validated `data-*` on root container |

### HTML structure (Docked Date Picker)

```html
<surface-date-picker class="sm-date-picker-host" data-sm-picker-mode="docked">
  <div id="due-date" class="sm-date-picker sm-date-picker--docked">
    <div class="sm-date-picker__field">
      <label class="sm-date-picker__label" for="due-date-input">Due date</label>
      <input id="due-date-input" class="sm-date-picker__input" type="date" name="due_date" value="2026-12-16">
      <button type="button" class="sm-date-picker__toggle"
              aria-label="Open calendar" aria-haspopup="dialog" aria-expanded="false"
              aria-controls="due-date-panel" data-sm-date-toggle>
        <!-- calendar icon svg -->
      </button>
    </div>
    <div id="due-date-panel" class="sm-date-picker__panel" role="dialog" aria-label="Choose date" hidden>
      <div class="sm-date-picker__header">
        <button type="button" class="sm-date-picker__nav" data-sm-date-prev aria-label="Previous month"><!-- chevron --></button>
        <span class="sm-date-picker__month-label" aria-live="polite">December 2026</span>
        <button type="button" class="sm-date-picker__nav" data-sm-date-next aria-label="Next month"><!-- chevron --></button>
      </div>
      <table class="sm-date-picker__grid" role="grid" aria-label="December 2026">
        <thead><tr><th scope="col" abbr="Sunday">S</th><!-- ... --></tr></thead>
        <tbody>
          <tr>
            <td role="gridcell"><button type="button" class="sm-date-picker__day" tabindex="-1" data-sm-date="2026-12-16" aria-selected="true">16</button></td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</surface-date-picker>
```

### Behavior (`<surface-date-picker>`)

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<input type="date">` (or two date inputs for range) provides browser date entry, min/max validation, and form submission without JS. |
| JavaScript on (`<surface-date-picker>`) | Implements **2D calendar grid roving `tabindex`** per Pillar 4 of [MD3 UX Contract](../md3-ux-contract.md): `ArrowLeft`/`ArrowRight` (`±1 day`, RTL-aware), `ArrowUp`/`ArrowDown` (`±7 days`), `Home`/`End` (week start/end), `PageUp`/`PageDown` (`±1 month`), `Shift+PageUp`/`Shift+PageDown` (`±1 year`), `Enter`/`Space` selects day (or start then end date in range mode) and syncs `<input>` value + dispatches `change`. Docked panels flip automatically at viewport boundaries (`data-sm-placement`); modal pickers trap focus via `<dialog>.showModal()`. Pressing `Escape` closes the panel/dialog (respecting Escape layer isolation) and **restores focus to the invoking toggle button**. |

---

## Time Picker (`<surface-time-picker>`)

- Builder: `time_picker<H: Host>(options: TimePickerOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-time-picker class="sm-time-picker-host">`
- `TimePickerMode`: `Input` (two spinbutton fields, default), `Dial` (clock face + toggle to Input), `Scroll` (hour/minute scroll wheels)
- `TimeClockFormat`: `Hour24` (default) or `Hour12` (adds AM/PM segmented period selector)

### `TimePickerOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank form `name` and accessible `label` |
| `mode` | `Input` | `.sm-time-picker--input`, `--dial`, or `--scroll` |
| `format` | `Hour24` | `Hour24` (`00..23`) or `Hour12` (`01..12` + AM/PM) |
| `hour`, `minute` | `None` | Valid `0..=23` and `0..=59`; out-of-range returns `None` |
| `open` | `false` | SSR open state when rendered as a modal picker |
| `supporting_text`, `error` | `None` | Linked via `aria-describedby` and `aria-invalid="true"` |
| `disabled`, `required` | `false` | Native `<input>` flags |
| `density` | `None` | Optional `data-sm-density` (input fields scale 56→40dp; dial diameter 256→224dp) |
| `on_change` | `None` | `Event::Change` attached to native `<input type="time">` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-time-picker` |

### HTML structure & behavior (`<surface-time-picker>`)

The Light-DOM fallback is a native `<input type="time" name="{name}" value="HH:MM">`
paired with structured hour/minute spinbutton fields (`.sm-time-picker__hour`,
`.sm-time-picker__minute`), optional AM/PM toggle buttons
(`.sm-time-picker__period`), and an optional `.sm-time-picker__dial` clock face.

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<input type="time">` handles time entry, validation, and form submission natively. |
| JavaScript on (`<surface-time-picker>`) | Supports `ArrowUp`/`ArrowDown` increment/decrement on hour/minute fields (wrapping 0..23 / 0..59), `ArrowLeft`/`ArrowRight` switching Hour ↔ Minute ↔ AM/PM, direct two-digit numeric entry advancing automatically from Hour to Minute, clock-dial pointer/keyboard selection, bidirectional sync with the native `<input type="time">`, and `Escape` dismissal with focus restoration in modal mode. |

### Time input size (parity with Canvas, issue #446)

The Input mode fields are 72 dp high with the Display Medium type role,
matching `time_input.rs` in Canvas (`FIELD_HEIGHT` 72 dp, `DISPLAY_MEDIUM`).
The token is `components::time_picker::FIELD_HEIGHT` and the CSS custom
property is `--sm-time-field-height`. The native fallback input is also 72 dp
high. The older 56 dp `INPUT_HEIGHT` token stays for existing callers.

## CSS & CSP

- CSS files: `date-picker.css`, `time-picker.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero inline styles (clock dial hand rotation uses quantized `data-sm-angle` / `data-sm-hour` / `data-sm-minute` attribute selectors in CSS rather than inline `style="transform: ..."`), zero Shadow DOM, zero HTML string injection.

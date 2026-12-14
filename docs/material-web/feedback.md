# HTML Feedback (Chip, Badge, Snackbar, Banner)

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

This family covers four status and feedback components in
[`feedback.rs`](../../crates/surface-material-html/src/feedback.rs):
`chip` / `chip_group`, `badge`, `snackbar`, and `banner`.

---

## Chip and Chip Group

- Builders:
  - `chip<H: Host>(options: ChipOptions<'_, H>) -> Option<Node<H>>`
  - `chip_group<H: Host>(options: ChipGroupOptions<'_, H>) -> Option<Node<H>>`
- `ChipKind`: `Assist` (default), `Filter`, `Input`, `Suggestion`
- `ChipAction<H>`: `None` (`<span>`), `Link(Href)` (`<a>`), `Submit(SubmitAction)` (`<button type="submit">`), `Command(H::Handler)` (`<button type="button">`)
- `ChipRemoveAction<H>`: `Submit(SubmitAction)` or `Command(H::Handler)`

### `ChipOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank label |
| `kind` | `Assist` | `.sm-chip--assist` / `--filter` / `--input` / `--suggestion` |
| `selected` | `false` | Adds `.sm-chip--selected`; for `Filter` chips, renders `MaterialSymbol::Check` (`.sm-chip__check`) and sets `aria-pressed` on button actions |
| `disabled` | `false` | Adds `.sm-chip--disabled`, `disabled` on buttons, or `role="link" aria-disabled="true"` (without `href`) on links |
| `icon` | `None` | Leading `.sm-chip__icon` (replaced by check icon when `Filter` + `selected`) |
| `action` | `ChipAction::None` | Primary chip element |
| `remove` | `None` | Adds sibling `<button class="sm-chip__remove">` inside a `<span class="sm-chip sm-chip--removable">` wrapper so controls are never nested |
| `remove_label` | `None` | `aria-label` for remove button; defaults to `"Remove {label}"` |
| `data_attrs` | `[]` | Validated `data-*` on root chip element |

### `ChipGroupOptions<'a, H>`

- Required: valid `id`, non-blank `label`. Optional: `chips` (`Vec<H::Slot>`), `data_attrs`.
- Emits `<div id class="sm-chip-group" role="group" aria-label="{label}">`.

---

## Badge

- Builder: `badge<H: Host>(options: BadgeOptions<'_>) -> Option<Node<H>>`
- `BadgeKind<'a>`: `Dot` (`.sm-badge--dot`) or `Label(&'a str)` (`.sm-badge--label`; returns `None` if blank)
- `BadgeOptions<'a>`: `BadgeOptions::dot()` or `BadgeOptions::label(text)`, optional `.accessible_name(name)`, `data_attrs`.
- Emits `<span class="sm-badge ...">`. A dot badge without `accessible_name` sets `aria-hidden="true"`; when `accessible_name` is non-blank, both dot and label badges emit `aria-label`.

---

## Snackbar (`<surface-snackbar>`)

- Builder: `snackbar<H: Host>(options: SnackbarOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-snackbar class="sm-snackbar-host">`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `message` | Required | Valid ID; non-blank message |
| `open` | `true` | Adds `.sm-snackbar--open`; when `false`, sets `hidden` |
| `action` | `None` | Optional slot in `.sm-snackbar__action` |
| `dismissible` | `false` | Adds `<button type="button" class="sm-snackbar__dismiss" data-sm-snackbar-dismiss>` with `MaterialSymbol::Close` |
| `dismiss_label` | `"Dismiss"` | `aria-label` on dismiss button |
| `timeout_ms` | `None` | When `> 0`, emits `data-sm-timeout-ms="{ms}"` |
| `on_close` | `None` | Attaches `Event::Close` handler to `.sm-snackbar` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-snackbar` |

- Emits `<div id class="sm-snackbar ..." role="status" aria-live="polite" aria-atomic="true">` with `<span class="sm-snackbar__message">`, optional `.sm-snackbar__action`, and optional `.sm-snackbar__dismiss`.

---

## Banner

- Builder: `banner<H: Host>(options: BannerOptions<'_, H>) -> Option<Node<H>>`
- `BannerSeverity`: `Info` (default), `Success`, `Warning`, `Error`

| Severity | Class | Default `role` | Default icon |
| --- | --- | --- | --- |
| `Info` | `sm-banner--info` | `status` | `MaterialSymbol::Info` |
| `Success` | `sm-banner--success` | `status` | `MaterialSymbol::CheckCircle` |
| `Warning` | `sm-banner--warning` | `alert` | `MaterialSymbol::Warning` |
| `Error` | `sm-banner--error` | `alert` | `MaterialSymbol::Error` |

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `message` | Required | Valid ID; non-blank message |
| `title` | `None` | Optional `<p class="sm-banner__title">` inside `.sm-banner__content` |
| `severity` | `Info` | Sets color modifier, default role, and default icon |
| `role` | `None` | Optional override; only `"alert"` or `"status"` is accepted (others return `None`) |
| `icon`, `show_icon` | `None`, `true` | Custom icon or disable icon with `.show_icon(false)` |
| `actions` | `[]` | Optional slots in `.sm-banner__actions` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-banner` |

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | Chips (link/submit/remove-submit), badges, open snackbars, and banners render and submit natively with full ARIA live-region semantics. |
| JavaScript on (`<surface-snackbar>`) | Clicking `[data-sm-snackbar-dismiss]` or letting `data-sm-timeout-ms` elapse sets `hidden`, removes `.sm-snackbar--open`, and dispatches `close` on `.sm-snackbar`. The auto-dismiss timer pauses on `pointerenter`/`focusin` and restarts on `pointerleave`/`focusout`. |

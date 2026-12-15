# HTML Selection (Switch, Radio, Select)

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

This family covers three native Light-DOM selection controls in
[`selection.rs`](../../crates/surface-material-html/src/selection.rs):
`switch`, `radio` / `radio_group`, and `select`. All three work with zero
JavaScript using native HTML form elements and CSS.

---

## Switch

- Builder: `switch<H: Host>(options: SwitchOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-switch class="sm-switch-host">`

### Options (`SwitchOptions<'a, H>`)

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank `name` and `label` |
| `value` | `"on"` | Form value when checked |
| `checked`, `disabled`, `required` | `false` | Mapped to native `<input>` flags |
| `checked_icon`, `unchecked_icon` | `None` | `.icons(true)` sets `MaterialSymbol::Check` / `Close` |
| `supporting_text` | `None` | Rendered in `<p id="{id}-support">` |
| `on_change` | `None` | `Event::Change` on `<input>` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-switch` |

### HTML, classes, and ARIA

- Emits `<input id class="sm-switch__input" type="checkbox" role="switch" name value>` inside `.sm-switch__control`, paired with `.sm-switch__track` (`aria-hidden="true"`) -> `.sm-switch__thumb` (with optional `.sm-switch__icon--on` / `.sm-switch__icon--off`) and `<label class="sm-switch__label" for="{id}">`.
- Root `.sm-switch` adds `.sm-switch--disabled` and `.sm-switch--with-icons` as applicable.
- Supporting text links via `aria-describedby="{id}-support"`.

---

## Radio and Radio Group

- Builders:
  - `radio<H: Host>(options: RadioOptions<'_, H>) -> Option<Node<H>>`
  - `radio_group<H: Host>(options: RadioGroupOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper per radio: `<surface-radio class="sm-radio-host">`
- `RadioOrientation`: `Vertical` (default), `Horizontal`
- `RadioOption<'a>`: `id`, `value`, `label`, `disabled` (`false`), `supporting_text` (`None`)

### Standalone `RadioOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `value`, `label` | Required | Valid ID; non-blank `name`/`label`; non-empty `value` |
| `checked`, `disabled`, `required` | `false` | Native `<input type="radio">` flags |
| `supporting_text` | `None` | `<p id="{id}-support">` linked by `aria-describedby` |
| `on_change` | `None` | `Event::Change` on `<input>` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-radio` |

### Group `RadioGroupOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `legend` | Required | Valid ID; non-blank `name` and `legend` |
| `options` | `[]` | Must be non-empty; every child option must be valid |
| `selected_value` | `None` | Marks the matching option `checked` |
| `orientation` | `Vertical` | `Horizontal` adds `.sm-radio-group--horizontal` |
| `disabled` | `false` | Disables `<fieldset>` and all child radios; suppresses error |
| `required` | `false` | Sets `required` on the first radio in the group |
| `supporting_text`, `error` | `None` | Active error overrides supporting text |
| `on_change` | `None` | `Event::Change` on `<fieldset>` |
| `data_attrs` | `[]` | Validated `data-*` on `<fieldset>` |

### HTML, classes, and ARIA

- Each radio emits `<surface-radio class="sm-radio-host">` -> `.sm-radio` (`.sm-radio--disabled`) -> `.sm-radio__row` with `.sm-radio__control` (`<input type="radio" class="sm-radio__input">` + `.sm-radio__circle` / `.sm-radio__dot`, `aria-hidden="true"`) and `<label class="sm-radio__label" for="{id}">`, plus optional `.sm-radio__support`.
- `radio_group` emits `<fieldset id class="sm-radio-group">` with `<legend class="sm-radio-group__legend">`, `<div class="sm-radio-group__items">`, and optional `<p id="{id}-support" class="sm-radio-group__support">`.
- Active error adds `.sm-radio-group--error` and `aria-invalid="true"` on `<fieldset>`, with `aria-describedby="{id}-support"`.

---

## Select

- Builder: `select<H: Host>(options: SelectOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-select class="sm-select-host">`
- `SelectAppearance`: `Outlined` (default, `.sm-select--outlined`), `Filled` (`.sm-select--filled`)
- `SelectOption<'a>`: `value`, `label` (non-blank), `disabled` (`false`)
- `SelectItem<'a>`: `Option(SelectOption<'a>)` or `Group { label, disabled, options }`

### Options (`SelectOptions<'a, H>`)

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank `name` and `label` |
| `appearance` | `Outlined` | `Outlined` renders `.sm-select__outline` / `.sm-select__notch` |
| `items` | `[]` | Builders: `.option(v, l)`, `.select_option(opt)`, `.group(l, opts)`, `.item()`, `.items()` |
| `selected_value` | `None` | Marks matching `<option>` as `selected` |
| `placeholder` | `None` | Prepends disabled `<option value="">` (selected when `selected_value` is `None`) |
| `required`, `disabled` | `false` | `disabled` suppresses error styling and `aria-invalid` |
| `leading_icon` | `None` | Rendered in `.sm-select__icon` before `<select>` |
| `supporting_text`, `error` | `None` | Rendered in `.sm-select__below` -> `<p id="{id}-support" class="sm-select__support">` |
| `on_change` | `None` | `Event::Change` on `<select>` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-select` |

Returns `None` for an invalid `id`, blank `name`/`label`, blank `<optgroup>`
label, blank option label, or invalid `data-*` attributes.

### HTML, classes, and ARIA

- Emits `<surface-select class="sm-select-host">` -> `.sm-select` (`.sm-select--outlined` / `--filled`, `--error`, `--disabled`) -> `.sm-select__face` containing optional `.sm-select__icon`, `<select id class="sm-select__control" name>`, `<label class="sm-select__label" for="{id}">`, `.sm-select__arrow` (`MaterialSymbol::ArrowDropDown`, `aria-hidden="true"`), and optional `.sm-select__outline` / `.sm-select__notch` (`aria-hidden="true"`).
- Active error sets `aria-invalid="true"` on `<select>`; supporting or error text sets `aria-describedby="{id}-support"`.

## Behavior (all three controls)

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native browser keyboard navigation (Space, Arrow keys, typeahead), form validation (`required`), and form submission work out of the box. |
| JavaScript on | No custom JS controller is needed; host `Event::Change` handlers attach directly to the native `<input>`, `<fieldset>`, or `<select>` element. |

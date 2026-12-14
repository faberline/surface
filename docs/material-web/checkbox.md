# HTML Checkbox

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

A checkbox lets a user select one or more independent options or represent a
mixed (indeterminate) parent state. Source:
[`checkbox.rs`](../../crates/surface-material-html/src/checkbox.rs).

## Types and builder

- Builder: `checkbox<H: Host>(options: CheckboxOptions<'_, H>) -> Option<Node<H>>`
- `CheckboxState`: `Unchecked` (default), `Checked`, `Indeterminate`
- `CheckboxOptions<'a, H>` (`#[non_exhaustive]`):

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Must be a valid HTML ID (non-blank, no whitespace) |
| `name` | Required | Form field name; must be non-blank |
| `label` | Required | Visible `<label>` text; must be non-blank |
| `value` | `"on"` | Submitted form value when checked |
| `state` | `CheckboxState::Unchecked` | Helpers: `.checked(bool)`, `.indeterminate(bool)` |
| `disabled` | `false` | Suppresses error styling and `aria-invalid` |
| `required` | `false` | Sets native `required` attribute |
| `supporting_text` | `None` | Shown in `<p id="{id}-support">` when no active error |
| `error` | `None` | Replaces supporting text and sets error state when enabled |
| `on_change` | `None` | Attaches `Event::Change` handler to `<input>` |
| `data_attrs` | `[]` | Validated `data-*` attributes on `.sm-checkbox` |

`checkbox` returns `None` for an invalid `id`, blank `name` or `label`, or
invalid `data-*` attributes.

## HTML structure

```html
<surface-checkbox class="sm-checkbox-host">
  <div class="sm-checkbox">
    <div class="sm-checkbox__row">
      <span class="sm-checkbox__control">
        <input id="agree" class="sm-checkbox__input" type="checkbox" name="agree" value="yes">
        <span class="sm-checkbox__box" aria-hidden="true">
          <svg class="sm-checkbox__icon sm-checkbox__icon--check" ...></svg>
          <svg class="sm-checkbox__icon sm-checkbox__icon--indeterminate" ...></svg>
        </span>
      </span>
      <label class="sm-checkbox__label" for="agree">Accept terms</label>
    </div>
    <!-- optional when supporting_text or active error is set -->
    <p id="agree-support" class="sm-checkbox__support">Required to continue</p>
  </div>
</surface-checkbox>
```

## Classes

| Class | Use |
| --- | --- |
| `sm-checkbox-host` | `<surface-checkbox>` custom element host |
| `sm-checkbox` | Root container |
| `sm-checkbox--indeterminate`, `--error`, `--disabled` | Root state modifiers |
| `sm-checkbox__row`, `__control`, `__input`, `__box`, `__label`, `__support` | Structural parts |
| `sm-checkbox__icon`, `--check`, `--indeterminate` | Checkmark (`MaterialSymbol::Check`) and dash (`MaterialSymbol::Remove`) SVGs |

## ARIA and semantics

- Native `<input type="checkbox">` paired with `<label for="{id}">`.
- Indeterminate state emits `aria-checked="mixed"` and `data-sm-indeterminate` on `<input>`.
- Active error (when not disabled) emits `aria-invalid="true"` on `<input>` and links `<p id="{id}-support">` via `aria-describedby`.
- Supporting text also links `<p id="{id}-support">` via `aria-describedby`.
- The visual box `.sm-checkbox__box` is marked `aria-hidden="true"`.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native checkbox toggles on click and `Space`, submits `name=value` when checked, respects `required` and `disabled`, and renders indeterminate visuals via `.sm-checkbox--indeterminate`. |
| JavaScript on (`<surface-checkbox>`) | Sets the IDL `input.indeterminate = true` property when `data-sm-indeterminate="true"` is present. On the first user `change`, clears `input.indeterminate`, removes `data-sm-indeterminate` and `aria-checked="mixed"`, and removes `.sm-checkbox--indeterminate`. |

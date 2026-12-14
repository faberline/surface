# HTML Dialog

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

A dialog presents a modal decision or focused content using the native HTML
`<dialog>` element. Source:
[`dialog.rs`](../../crates/surface-material-html/src/dialog.rs).

## Types and builder

- Builder: `dialog<H: Host>(options: DialogOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-dialog class="sm-dialog-host" data-sm-dialog-id="{id}">`
- `DialogOptions<'a, H>` (`#[non_exhaustive]`):

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid HTML ID; referenced by trigger `data-sm-dialog-open="{id}"` |
| `headline` | Required | Non-blank `<h2>` title (`id="{id}-headline"`) |
| `open` | `false` | Renders native `open` attribute for SSR-open dialogs |
| `icon` | `None` | Optional hero icon; centers header with `.sm-dialog__header--centered` |
| `supporting_text` | `None` | Optional `<p id="{id}-supporting">` linked by `aria-describedby` |
| `body` | `None` | Optional `H::Slot` rendered in `.sm-dialog__body` |
| `actions` | `[]` | Action slots rendered in `.sm-dialog__actions` |
| `close_on_backdrop` | `true` | When `false`, sets `data-sm-close-on-backdrop="false"` |
| `on_close` | `None` | Attaches `Event::Close` handler to `<dialog>` |
| `data_attrs` | `[]` | Validated `data-*` attributes on `<dialog>` |

Returns `None` for an invalid `id`, blank `headline`, or invalid `data-*`
attributes.

## HTML structure

```html
<surface-dialog class="sm-dialog-host" data-sm-dialog-id="confirm-delete">
  <dialog id="confirm-delete" class="sm-dialog"
          aria-labelledby="confirm-delete-headline"
          aria-describedby="confirm-delete-supporting">
    <div class="sm-dialog__surface">
      <div class="sm-dialog__header">
        <h2 id="confirm-delete-headline" class="sm-dialog__headline">Delete item?</h2>
      </div>
      <p id="confirm-delete-supporting" class="sm-dialog__supporting">This cannot be undone.</p>
      <div class="sm-dialog__body"><!-- optional body slot --></div>
      <div class="sm-dialog__actions"><!-- optional action slots --></div>
    </div>
  </dialog>
</surface-dialog>
```

## Declarative hooks

- **Open trigger:** any enabled control on the page with `data-sm-dialog-open="{id}"`.
- **Close trigger:** any element inside `<surface-dialog>` with `data-sm-dialog-close` (optional attribute value becomes the dialog `returnValue`, defaulting to `"dismiss"`).
- **Disable backdrop close:** `close_on_backdrop(false)` writes `data-sm-close-on-backdrop="false"`.

## Classes

| Class | Use |
| --- | --- |
| `sm-dialog-host` | `<surface-dialog>` custom element host |
| `sm-dialog` | Native `<dialog>` element |
| `sm-dialog__surface` | Elevated Material container |
| `sm-dialog__header`, `--centered` | Header wrapper (centered when `icon` is present) |
| `sm-dialog__icon`, `__headline`, `__supporting`, `__body`, `__actions` | Dialog parts |

## ARIA and semantics

- Uses native `<dialog>` with `aria-labelledby="{id}-headline"`.
- When `supporting_text` is non-blank, adds `aria-describedby="{id}-supporting"`.
- Modal top-layer and focus trapping come from native `dialog.showModal()`.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | A server-rendered `open(true)` dialog displays in place. Forms inside the dialog with `method="dialog"` or normal `action` submit natively. |
| JavaScript on (`<surface-dialog>`) | Clicking `[data-sm-dialog-open="{id}"]` calls `dialog.showModal()` and records the trigger element. Clicking `[data-sm-dialog-close]`, clicking outside `.sm-dialog__surface` (unless `data-sm-close-on-backdrop="false"`), or pressing `Escape` calls `dialog.close(...)`. On the `close` event, focus returns to the opening trigger if still connected. |

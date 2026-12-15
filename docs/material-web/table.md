# HTML Table

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

A data table renders structured tabular data in a keyboard-scrollable region
with optional row selection, sort annotations, density presets, and empty
states. Source: [`table.rs`](../../crates/surface-material-html/src/table.rs).

## Types and builder

- Builder: `table<H: Host>(options: TableOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-table class="sm-table-host">`
- `TableDensity`: `Comfortable` (default, `.sm-table--comfortable`), `Dense` (`.sm-table--dense`)
- `TableAlign`: `Start` (default, `.sm-table__cell--start`), `Center` (`.sm-table__cell--center`), `End` (`.sm-table__cell--end`)
- `TableSort`: `None` (`"none"`), `Ascending` (`"ascending"`), `Descending` (`"descending"`)

### `TableColumn<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid ID; header cell gets `id="{table.id}-col-{col.id}"` |
| `label` | Required | Non-blank column label |
| `align` | `Start` | Applied to both `<th>` and matching `<td>` cells |
| `sort` | `None` | Sets `aria-sort="none|ascending|descending"` on `<th>` |
| `header_slot` | `None` | Optional custom header content (such as a sort button) |

### `TableRow<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid HTML ID on `<tr>` |
| `cells` | Required | Must match `columns.len()` exactly |
| `selection` | `None` | Optional selection slot rendered in `<td data-sm-row-select>` when `selectable` is `true` |
| `selected` | `false` | Adds `.sm-table__row--selected` and `aria-selected="true"` (when `selectable`) |
| `data_attrs` | `[]` | Validated `data-*` attributes on `<tr>` |

### `TableOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid HTML ID on `.sm-table` scroll wrapper |
| `caption` | Required | Non-blank `<caption>` and scroll region `aria-label` |
| `show_caption` | `false` | When `false`, `<caption>` uses `.sm-visually-hidden` |
| `density` | `Comfortable` | `Comfortable` or `Dense` |
| `selectable` | `false` | Prepends a selection column; `.select_all(slot)` sets this to `true` |
| `select_all_label` | `"Select all rows"` | `aria-label` on default select-all `<input type="checkbox">` |
| `select_all` | `None` | Custom select-all slot wrapped in `<span data-sm-select-all>` |
| `columns` | `[]` | Must be non-empty |
| `rows` | `[]` | When empty, renders `empty_state` slot or `empty_text` spanning all columns |
| `empty_state`, `empty_text` | `None` | `empty_state` takes precedence over `empty_text` |
| `data_attrs` | `[]` | Validated `data-*` attributes on `.sm-table` |

Returns `None` for an invalid `id`, blank `caption`, empty `columns`, any
invalid column or row ID, blank column label, mismatched row cell count, or
invalid `data-*` attributes.

## HTML structure

```html
<surface-table class="sm-table-host">
  <div id="orders" class="sm-table sm-table--comfortable" role="region" aria-label="Recent orders" tabindex="0">
    <table class="sm-table__table">
      <caption class="sm-table__caption sm-visually-hidden">Recent orders</caption>
      <thead class="sm-table__head">
        <tr class="sm-table__header-row">
          <th scope="col" class="sm-table__header-cell sm-table__header-cell--select">
            <input id="orders-select-all" class="sm-table__select-all" type="checkbox"
                   aria-label="Select all rows" data-sm-select-all>
          </th>
          <th id="orders-col-id" scope="col" class="sm-table__header-cell sm-table__cell--start" aria-sort="ascending">Order</th>
        </tr>
      </thead>
      <tbody class="sm-table__body">
        <tr id="order-1" class="sm-table__row" aria-selected="false">
          <td class="sm-table__cell sm-table__cell--select" data-sm-row-select><!-- row selection slot --></td>
          <td class="sm-table__cell sm-table__cell--start">#1001</td>
        </tr>
      </tbody>
    </table>
  </div>
</surface-table>
```

## Classes

| Class | Use |
| --- | --- |
| `sm-table-host` | `<surface-table>` custom element host |
| `sm-table`, `--comfortable`, `--dense` | Scroll region wrapper and density |
| `sm-table__table`, `__caption`, `__head`, `__body` | Native table elements |
| `sm-table__header-row`, `__header-cell`, `--select` | Header row and cells |
| `sm-table__select-all`, `__select-all-slot` | Select-all control or slot wrapper |
| `sm-table__row`, `--selected` | Data row and selected state |
| `sm-table__cell`, `--select`, `--start`, `--center`, `--end` | Cells and logical alignment |
| `sm-table__empty-row`, `__empty-cell` | Empty-state row spanning all columns |

## ARIA and semantics

- Scrollable wrapper has `role="region"`, `aria-label="{caption}"`, and `tabindex="0"` for keyboard scrolling.
- `<table>` includes a `<caption>` (visually hidden unless `show_caption(true)`).
- Column headers use `<th scope="col">` and optional `aria-sort`.
- Selectable rows set `aria-selected="true"|"false"` on `<tr>`.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native table semantics, keyboard scrolling, sort links/submit headers, and row checkbox form submission all work without JS. |
| JavaScript on (`<surface-table>`) | Toggling `[data-sm-select-all]` checks or unchecks all enabled `tbody [data-sm-row-select] input[type="checkbox"]` inputs, syncs `.sm-table__row--selected` and `aria-selected`, and dispatches bubbling `change` events. Toggling individual row checkboxes updates row visuals and sets `selectAll.checked` / `selectAll.indeterminate`. |

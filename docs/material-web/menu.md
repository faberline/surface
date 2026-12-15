# HTML Menu

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

A menu displays a temporary list of actions anchored to a trigger control.
Source: [`menu.rs`](../../crates/surface-material-html/src/menu.rs).

## Types and builder

- Builder: `menu<H: Host>(options: MenuOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-menu class="sm-menu-host">`
- `MenuPlacement`: `BottomStart` (default), `BottomEnd`, `TopStart`, `TopEnd`
- `MenuItemAction<H>`:
  - `Link(Href)` — renders `<a role="menuitem">`
  - `Submit(SubmitAction)` — renders `<button type="submit" role="menuitem">`
  - `Command(H::Handler)` — renders `<button type="button" role="menuitem">` with `Event::Click`
- `MenuEntry<'a, H>`: `Item(MenuItem<'a, H>)` or `Divider`

### `MenuItem<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `label` | Required | Non-blank visible label |
| `action` | Required | `Link`, `Submit`, or `Command` |
| `leading_icon`, `trailing_icon` | `None` | Inline SVG icons |
| `trailing_text` | `None` | Shortcut hint or metadata text |
| `disabled` | `false` | `disabled` on `<button>`; omits `href` and sets `aria-disabled="true"` on `<a>` |
| `data_attrs` | `[]` | Validated `data-*` on the item element |

### `MenuOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid HTML ID; list gets `id="{id}-list"` |
| `trigger` | Required | `H::Slot` wrapped in `.sm-menu__trigger` |
| `label` | `None` | `aria-label` on `[role="menu"]`; defaults to `"Menu"` |
| `entries` | `[]` | Must contain at least one `MenuEntry::Item` |
| `open` | `false` | When `false`, sets `hidden` on `.sm-menu__list` |
| `placement` | `BottomStart` | Controls `.sm-menu--bottom-start` / `--bottom-end` / `--top-start` / `--top-end` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-menu` |

Returns `None` for an invalid `id`, no item entries, a blank item label, an
invalid `SubmitAction::form` ID, or invalid `data-*` attributes.

## HTML structure

```html
<surface-menu class="sm-menu-host">
  <div id="row-menu" class="sm-menu sm-menu--bottom-start">
    <div class="sm-menu__trigger" data-sm-menu-trigger>
      <!-- caller trigger slot -->
    </div>
    <div id="row-menu-list" class="sm-menu__list" role="menu" aria-label="Row actions" hidden>
      <a class="sm-menu__item" role="menuitem" tabindex="-1" href="/edit">
        <span class="sm-menu__item-label">Edit</span>
      </a>
      <hr class="sm-menu__divider" role="separator">
      <button class="sm-menu__item" role="menuitem" tabindex="-1" type="submit" name="op" value="delete">
        <span class="sm-menu__item-label">Delete</span>
      </button>
    </div>
  </div>
</surface-menu>
```

## Classes

| Class | Use |
| --- | --- |
| `sm-menu-host` | `<surface-menu>` custom element host |
| `sm-menu`, `--open` | Root container and open state |
| `sm-menu--bottom-start`, `--bottom-end`, `--top-start`, `--top-end` | Placement modifiers |
| `sm-menu__trigger`, `__list`, `__divider` | Structure |
| `sm-menu__item`, `__item-label`, `__item-trailing-text` | Item parts |
| `sm-menu__item-icon`, `--leading`, `--trailing` | Item icon parts |

## ARIA and semantics

- List uses `role="menu"` and `aria-label` (default `"Menu"`).
- Items use `role="menuitem"` and `tabindex="-1"`.
- Dividers use `<hr role="separator">`.
- When upgraded by `<surface-menu>`, the trigger control receives `aria-haspopup="menu"`, `aria-controls="{id}-list"`, and synced `aria-expanded="true"|"false"`.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | A server-rendered `open(true)` menu displays its links and submit buttons directly; all `Link` and `Submit` items work natively. |
| JavaScript on (`<surface-menu>`) | Trigger click toggles open/close and focuses the first enabled item. `ArrowDown` on trigger opens and focuses the first item; `ArrowUp` opens and focuses the last. Inside the menu: `ArrowDown`/`ArrowUp` wrap across enabled items, `Home`/`End` jump to first/last, `Escape` closes and returns focus to the trigger, `Tab` closes, clicking an enabled item closes, and clicking outside closes. |

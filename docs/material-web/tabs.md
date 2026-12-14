# HTML Tabs

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

Tabs organize related views into switchable panels following the WAI-ARIA Tabs
pattern. Source: [`tabs.rs`](../../crates/surface-material-html/src/tabs.rs).

## Types and builder

- Builder: `tabs<H: Host>(options: TabsOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-tabs class="sm-tabs-host">`
- `TabsAppearance`: `Primary` (default, `.sm-tabs--primary`), `Secondary` (`.sm-tabs--secondary`)

### `TabItem<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid ID; must be unique within the tab set |
| `label` | Required | Non-blank tab label |
| `panel` | Required | `H::Slot` rendered in the corresponding tabpanel |
| `icon` | `None` | Optional icon; adds `.sm-tabs__tab--with-icon` |
| `badge` | `None` | Optional non-empty badge text in `.sm-tabs__badge` |
| `disabled` | `false` | Sets native `disabled` on `<button role="tab">` |

### `TabsOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id` | Required | Valid HTML ID; tab/panel IDs derive from `{id}-tab-{item.id}` and `{id}-panel-{item.id}` |
| `label` | Required | Non-blank `aria-label` for `[role="tablist"]` |
| `appearance` | `Primary` | `Primary` or `Secondary` |
| `tabs` | `[]` | Must be non-empty |
| `active_index` | `0` | Must be `< tabs.len()` |
| `on_change` | `None` | Attaches `Event::Change` handler to `.sm-tabs` |
| `data_attrs` | `[]` | Validated `data-*` attributes on `.sm-tabs` |

Returns `None` for an invalid `id`, blank `label`, empty `tabs`,
`active_index >= tabs.len()`, duplicate or invalid tab IDs, blank tab labels,
or invalid `data-*` attributes.

## HTML structure

```html
<surface-tabs class="sm-tabs-host">
  <div id="settings-tabs" class="sm-tabs sm-tabs--primary">
    <div class="sm-tabs__list" role="tablist" aria-label="Settings sections">
      <button id="settings-tabs-tab-general" type="button"
              class="sm-tabs__tab sm-tabs__tab--active" role="tab"
              aria-selected="true" aria-controls="settings-tabs-panel-general" tabindex="0">
        <span class="sm-tabs__label">General</span>
        <span class="sm-tabs__indicator" aria-hidden="true"></span>
      </button>
      <button id="settings-tabs-tab-billing" type="button"
              class="sm-tabs__tab" role="tab"
              aria-selected="false" aria-controls="settings-tabs-panel-billing" tabindex="-1">
        <span class="sm-tabs__label">Billing</span>
        <span class="sm-tabs__indicator" aria-hidden="true"></span>
      </button>
    </div>
    <div class="sm-tabs__panels">
      <div id="settings-tabs-panel-general" class="sm-tabs__panel" role="tabpanel"
           aria-labelledby="settings-tabs-tab-general" tabindex="0">...</div>
      <div id="settings-tabs-panel-billing" class="sm-tabs__panel" role="tabpanel"
           aria-labelledby="settings-tabs-tab-billing" tabindex="0" hidden>...</div>
    </div>
  </div>
</surface-tabs>
```

## Classes

| Class | Use |
| --- | --- |
| `sm-tabs-host` | `<surface-tabs>` custom element host |
| `sm-tabs`, `--primary`, `--secondary` | Root container and appearance |
| `sm-tabs__list`, `__panels`, `__panel` | Tablist and panel containers |
| `sm-tabs__tab`, `--active`, `--with-icon` | Tab button and modifiers |
| `sm-tabs__icon`, `__label`, `__badge`, `__indicator` | Tab parts |

## ARIA and semantics

- Tab bar uses `role="tablist"` with `aria-label`.
- Each tab uses `role="tab"`, `aria-selected="true"|"false"`, `aria-controls="{id}-panel-{item.id}"`, and roving `tabindex="0"|"-1"`.
- Each panel uses `role="tabpanel"`, `aria-labelledby="{id}-tab-{item.id}"`, `tabindex="0"`, and `hidden` when inactive.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | Server-rendered active tab and panel display cleanly; inactive panels stay `hidden`. For full server-driven tab switching without JS, use navigation links. |
| JavaScript on (`<surface-tabs>`) | Clicking an enabled tab or pressing `ArrowLeft`/`ArrowRight` (RTL-aware), `Home`, or `End` activates the target tab, updates `aria-selected`, `tabindex`, `.sm-tabs__tab--active`, and panel `hidden` state, and dispatches a bubbling `change` event on `.sm-tabs` without requiring WASM. |

# Light-DOM Web Components (`surface-elements.js`)

Status: implemented. Read the [shared design](../material-web.md) first.

`surface-material-html` wraps interactive components in Light-DOM custom
elements (`<surface-*>`) and ships a zero-dependency ES module,
[`surface-elements.js`](../../crates/surface-material-html/assets/js/surface-elements.js),
exported via `ELEMENTS_JS` and `ELEMENTS_JS_HASH` in
[`elements.rs`](../../crates/surface-material-html/src/elements.rs).

## Architecture

- **Zero Shadow DOM.** Every `<surface-*>` host keeps its native semantic HTML
  (`<button>`, `<input>`, `<select>`, `<dialog>`, `<nav>`, `<table>`) in the
  Light DOM.
- **Native form and CSS participation.** Labels, `for`/`id` links, form
  submission, and `@layer surface-material` rules work without crossing a
  shadow boundary.
- **Zero WASM required.** Pages built with SSR and `surface-elements.js` run
  full Material 3 interactions without loading a WebAssembly bundle.
- **Strict CSP-safe.** The module uses no `eval`, no `new Function`, no
  `innerHTML`, and no inline `style` attributes. State changes use classes,
  attributes, and standard DOM APIs.
- **Idempotent registration and cleanup.** `SurfaceElement` creates an
  `AbortController` in `connectedCallback()` and aborts all listeners in
  `disconnectedCallback()`. `registerSurfaceElement(tagName, ElementClass)` is
  safe in non-DOM environments and across duplicate imports.

## Progressive enhancement

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native links, submit buttons, checkboxes, switches, radios, selects, tables, and server-rendered open dialogs/drawers/tabs render and submit normally. |
| JavaScript on | `defineSurfaceElements()` auto-runs on module load and upgrades all 10 custom elements in place. |

## Rust exports

| Export | Type | Purpose |
| --- | --- | --- |
| `ELEMENTS_JS` | `&'static str` | Embedded `surface-elements.js` ES module source |
| `ELEMENTS_JS_HASH` | `&'static str` | 16-character lowercase FNV-1a hex content hash for cache-busted asset URLs |

## Module exports (`surface-elements.js`)

- `SURFACE_ELEMENT_REGISTRY`: `Map<string, CustomElementConstructor>` of all registered tags.
- `SurfaceElement`: base `HTMLElement` subclass with `mount(signal)` and `unmount()` hooks.
- `registerSurfaceElement(tagName, ElementClass)`: registers a tag in `SURFACE_ELEMENT_REGISTRY` and `customElements` if not yet defined.
- `defineSurfaceElements()`: registers all 10 built-in custom elements (called automatically on import).

## Custom element registry

| Tag | Class | Host class | Progressive behavior (JS on) |
| --- | --- | --- | --- |
| `<surface-button>` | `SurfaceButtonElement` | `sm-button-host` | Toggles `.sm-button--pressing` on pointer press and `Enter`/`Space` keys for enabled controls. |
| `<surface-text-field>` | `SurfaceTextFieldElement` | `sm-text-field-host` | Live extended-grapheme counter sync on `[data-sm-counter]` (`.sm-text-field__count--error`, `.sm-text-field--over-limit`), `<textarea>` row auto-grow fallback when `field-sizing: content` is unsupported, and face click delegation to focus the input. |
| `<surface-card>` | `SurfaceCardElement` | `sm-card-host` | Toggles `.sm-card--pressing` on pointer press and `Enter`/`Space` for `.sm-card--press` and `.sm-card--link` without interfering with nested interactive controls. |
| `<surface-checkbox>` | `SurfaceCheckboxElement` | `sm-checkbox-host` | Syncs IDL `input.indeterminate = true` from `data-sm-indeterminate="true"` and clears mixed state (`indeterminate`, `data-sm-indeterminate`, `aria-checked="mixed"`, `.sm-checkbox--indeterminate`) on `change`. |
| `<surface-dialog>` | `SurfaceDialogElement` | `sm-dialog-host` | Opens `<dialog>` via `showModal()` on `[data-sm-dialog-open="<id>"]` clicks, closes on `[data-sm-dialog-close]`, backdrop clicks (unless `data-sm-close-on-backdrop="false"`), and `Escape`, and restores focus to the trigger on `close`. |
| `<surface-menu>` | `SurfaceMenuElement` | `sm-menu-host` | Wires `aria-controls`, `aria-haspopup="menu"`, and `aria-expanded` on the trigger; handles click toggle, `ArrowDown`/`ArrowUp`/`Home`/`End`/`Escape`/`Tab` navigation across enabled `[role="menuitem"]`, item click close, and outside-click dismissal. |
| `<surface-tabs>` | `SurfaceTabsElement` | `sm-tabs-host` | Switches tabs on click and RTL-aware `ArrowLeft`/`ArrowRight`/`Home`/`End`; updates `aria-selected`, `tabindex`, `.sm-tabs__tab--active`, panel `hidden`, and dispatches bubbling `change` on `.sm-tabs`. |
| `<surface-table>` | `SurfaceTableElement` | `sm-table-host` | Syncs `[data-sm-select-all]` checkbox (`checked` / `indeterminate`) with enabled `tbody [data-sm-row-select]` checkboxes and keeps row `.sm-table__row--selected` and `aria-selected` in sync. |
| `<surface-drawer>` | `SurfaceDrawerElement` | `sm-drawer-host` | Handles `[data-sm-drawer-toggle="<id>"]` (`aria-expanded`, `aria-controls`), `[data-sm-drawer-close]` (including modal scrim), `Escape` on modal drawers, `.sm-drawer--open` / `data-sm-open`, and focus move/restore. |
| `<surface-snackbar>` | `SurfaceSnackbarElement` | `sm-snackbar-host` | Dismisses on `[data-sm-snackbar-dismiss]` click or `data-sm-timeout-ms` timer (pausing on `pointerenter`/`focusin` and resuming on `pointerleave`/`focusout`), sets `hidden`, removes `.sm-snackbar--open`, and dispatches `close`. |

Selection controls `<surface-switch>` (`sm-switch-host`), `<surface-radio>`
(`sm-radio-host`), and `<surface-select>` (`sm-select-host`) render Light-DOM
host wrappers for consistent layout and styling. They rely purely on native
HTML form controls and CSS and need no JS class in `surface-elements.js`.

# Light-DOM Web Components (`surface-elements.js`)

Status: 10 core elements implemented; 15 extended elements specified for 40-family parity (Phase 1 Docs). Read the [shared design](../material-web.md) and [MD3 UX Contract](../md3-ux-contract.md) first.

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

## Progressive enhancement & shared UX attributes

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native links, submit buttons, checkboxes, switches, radios, selects, sliders, date/time/search inputs, tables, `<details>`, and server-rendered open dialogs/drawers/sheets/tabs/menus render and submit normally. |
| JavaScript on | `defineSurfaceElements()` auto-runs on module load and upgrades all registered `<surface-*>` custom elements in place. |

### Shared data attributes

| Attribute | Values | Scope & effect |
| --- | --- | --- |
| `data-sm-density` | `"0"`, `"-1"`, `"-2"`, `"-3"` | Sets `--sm-density-step` (`0px`, `-4px`, `-8px`, `-12px`) on any container or individual control; clamped per family per [MD3 UX Contract](../md3-ux-contract.md#pillar-2-two-tier-md3-density-scale--targetmodeauto). |
| `data-sm-motion` | `"expressive"` (default), `"standard"` | Switches `--sm-motion-spatial-*` tokens between M3 Expressive and Standard curves; overridden by `@media (prefers-reduced-motion: reduce)`. |
| `data-sm-target` | `"auto"` (default), `"pointer"`, `"touch"` | Overrides automatic `@media (pointer: fine\|coarse)` hit-target routing when needed. |
| `data-sm-placement` | `"bottom-start"`, `"bottom-end"`, `"top-start"`, `"top-end"`, `"top"`, `"bottom"`, `"start"`, `"end"` | Written by anchored overlay elements (`<surface-menu>`, `<surface-split-button>`, `<surface-fab-menu>`, `<surface-tooltip>`, `<surface-date-picker>`) after viewport collision detection without writing inline `style` attributes. |

### Cross-element UX invariants

- **Roving `tabindex`**: Composite elements (`<surface-tabs>`, `<surface-segmented-button>`, `<surface-button-group>`, `<surface-menu>`, `<surface-toolbar>`, `<surface-carousel>`, `<surface-list>`, `<surface-date-picker>`) maintain one `tabindex="0"` active item and `tabindex="-1"` siblings, skip disabled items, and mirror horizontal arrows under `dir="rtl"`.
- **Escape layer isolation**: When an inner `<surface-tooltip>`, `<surface-menu>`, `<surface-split-button>`, `<surface-search>` listbox, or docked `<surface-date-picker>` is open inside a `<surface-dialog>`, `<surface-drawer>`, or `<surface-sheet>`, pressing `Escape` closes **only** the innermost open layer (`stopPropagation()` + `preventDefault()`) and restores focus to its trigger. Only an inner overlay that holds focus blocks the outer layer; `<surface-search>` and the docked `<surface-date-picker>` close when focus leaves them, so a stale open class never makes a modal uncloseable. A visible tooltip takes the first `Escape` (capture phase). A `cancel` close request without a key closes the focused inner overlay first.
- **500ms Typeahead**: `<surface-menu>`, `<surface-split-button>`, and `<surface-fab-menu>` maintain a 500ms character buffer for prefix jumping across enabled menu items. A single character searches from the item after the focused one (WAI-ARIA APG, same as Canvas); a longer prefix keeps the focused item when it still matches.

## Rust exports

| Export | Type | Purpose |
| --- | --- | --- |
| `ELEMENTS_JS` | `&'static str` | Embedded `surface-elements.js` ES module source |
| `ELEMENTS_JS_HASH` | `&'static str` | 16-character lowercase FNV-1a hex content hash for cache-busted asset URLs |

## Module exports (`surface-elements.js`)

- `SURFACE_ELEMENT_REGISTRY`: `Map<string, CustomElementConstructor>` of all registered tags.
- `SurfaceElement`: base `HTMLElement` subclass with `mount(signal)` and `unmount()` hooks.
- `registerSurfaceElement(tagName, ElementClass)`: registers a tag in `SURFACE_ELEMENT_REGISTRY` and `customElements` if not yet defined.
- `defineSurfaceElements()`: registers all built-in custom elements (called automatically on import).

## Custom element registry

### Core elements (implemented)

| Tag | Class | Host class | Progressive behavior (JS on) |
| --- | --- | --- | --- |
| `<surface-button>` | `SurfaceButtonElement` | `sm-button-host` | Toggles `.sm-button--pressing` on pointer press and `Enter`/`Space` keys for Expressive corner morph on enabled controls. |
| `<surface-text-field>` | `SurfaceTextFieldElement` | `sm-text-field-host` | Live extended-grapheme counter sync on `[data-sm-counter]` (`.sm-text-field__count--error`, `.sm-text-field--over-limit`), `<textarea>` row auto-grow fallback when `field-sizing: content` is unsupported, and face click delegation to focus the input. |
| `<surface-card>` | `SurfaceCardElement` | `sm-card-host` | Toggles `.sm-card--pressing` on pointer press and `Enter`/`Space` for `.sm-card--press` and `.sm-card--link` without interfering with nested interactive controls. |
| `<surface-checkbox>` | `SurfaceCheckboxElement` | `sm-checkbox-host` | Syncs IDL `input.indeterminate = true` from `data-sm-indeterminate="true"` and clears mixed state (`indeterminate`, `data-sm-indeterminate`, `aria-checked="mixed"`, `.sm-checkbox--indeterminate`) on `change`. |
| `<surface-dialog>` | `SurfaceDialogElement` | `sm-dialog-host` | Opens `<dialog>` via `showModal()` on `[data-sm-dialog-open="<id>"]` clicks, closes on `[data-sm-dialog-close]`, backdrop clicks (unless `data-sm-close-on-backdrop="false"`), and `Escape` (yielding to open inner overlays via Escape layer isolation), and restores focus to the trigger on `close`. |
| `<surface-menu>` | `SurfaceMenuElement` | `sm-menu-host` | Wires `aria-controls`, `aria-haspopup="menu"`, and `aria-expanded`; roving `tabindex` (`ArrowDown`/`ArrowUp`/`Home`/`End`), **500ms typeahead**, **viewport collision flip** (`data-sm-placement`), Escape layer isolation, outside-click dismissal, and mandatory focus restoration to trigger. |
| `<surface-tabs>` | `SurfaceTabsElement` | `sm-tabs-host` | Roving `tabindex` tab switching on click and RTL-aware `ArrowLeft`/`ArrowRight`/`Home`/`End`; updates `aria-selected`, `tabindex`, `.sm-tabs__tab--active`, panel `hidden`, and dispatches bubbling `change` on `.sm-tabs`. |
| `<surface-table>` | `SurfaceTableElement` | `sm-table-host` | Syncs `[data-sm-select-all]` checkbox (`checked` / `indeterminate`) with enabled `tbody [data-sm-row-select]` checkboxes, keeps row `.sm-table__row--selected` and `aria-selected` in sync, and supports keyboard row navigation. |
| `<surface-drawer>` | `SurfaceDrawerElement` | `sm-drawer-host` | Handles `[data-sm-drawer-toggle="<id>"]` (`aria-expanded`, `aria-controls`), `[data-sm-drawer-close]` (including modal scrim), `Escape` on modal drawers (yielding to inner overlays), `.sm-drawer--open` / `data-sm-open`, modal focus trap, and focus restore. |
| `<surface-snackbar>` | `SurfaceSnackbarElement` | `sm-snackbar-host` | Dismisses on `[data-sm-snackbar-dismiss]` click or `data-sm-timeout-ms` timer (pausing on `pointerenter`/`focusin` and resuming on `pointerleave`/`focusout`), sets `hidden`, removes `.sm-snackbar--open`, and dispatches `close`. |

### Extended elements (Phase 3C — 40-family parity)

| Tag | Class | Host class | Progressive behavior (JS on) |
| --- | --- | --- | --- |
| `<surface-icon-button>` | `SurfaceIconButtonElement` | `sm-icon-button-host` | Press corner morph (`.sm-icon-button--pressing`) and client-managed `aria-pressed` / selected-icon toggle. |
| `<surface-segmented-button>` | `SurfaceSegmentedButtonElement` | `sm-segmented-button-host` | Roving `tabindex`, RTL-aware `ArrowLeft`/`ArrowRight`/`Home`/`End`, single (`aria-checked`) or multi (`aria-pressed`) selection + checkmark sync + `change` event. |
| `<surface-button-group>` | `SurfaceButtonGroupElement` | `sm-button-group-host` | Roving `tabindex`, `ArrowLeft`/`ArrowRight`/`Home`/`End`, connected Expressive press/selection corner morph. Single-select also clears a disabled item that was selected on the server. |
| `<surface-split-button>` | `SurfaceSplitButtonElement` | `sm-split-button-host` | Trailing disclosure toggle with full `<surface-menu>` UX (roving `tabindex`, 500ms typeahead, viewport collision flip, Escape isolation, focus restore). |
| `<surface-fab-menu>` | `SurfaceFabMenuElement` | `sm-fab-menu-host` | Expands floating action list, swaps toggle icon/`aria-label`, `ArrowUp`/`ArrowDown`/`Home`/`End` + typeahead, viewport flip, `Escape` focus restore. |
| `<surface-slider>` | `SurfaceSliderElement` | `sm-slider-host` | Syncs floating `<output>` value bubble on `input`, manages active/dragging classes and discrete stop states without inline styles. |
| `<surface-scroll-field>` | `SurfaceScrollFieldElement` | `sm-scroll-field-host` | Scroll-snap wheel selection, step buttons with optional `looping` (a value of `0` steps normally, no `min` or `max` means unbounded, and decimal steps do not drift), keyboard arrows/PageUp/PageDown, bidirectional sync with native `<input>` / `<select>`. |
| `<surface-search>` | `SurfaceSearchElement` | `sm-search-host` | WAI-ARIA combobox: client suggestion filtering, clear button visibility, `ArrowDown`/`ArrowUp` `aria-activedescendant`, `Enter` select, two-stage `Escape` (close listbox first), listbox closes on focus out. Clicking a link or button inside a suggestion runs its native activation once (no second `.click()`). |
| `<surface-sheet>` | `SurfaceSheetElement` | `sm-sheet-host` | Bottom & Side sheet controller: `showModal()` focus trap for modal sheets, standard sheet toggle, backdrop/Escape close with layer isolation, trigger focus restore. |
| `<surface-carousel>` | `SurfaceCarouselElement` | `sm-carousel-host` | Roving `tabindex` across slides, RTL-aware `ArrowLeft`/`ArrowRight`/`Home`/`End`/`PageUp`/`PageDown` and prev/next scroll-snap alignment (`prefers-reduced-motion` aware); a manual scroll or swipe updates the active slide. |
| `<surface-list>` | `SurfaceListElement` | `sm-list-host` | Roving `tabindex` for interactive/selectable lists (`ArrowDown`/`ArrowUp`/`Home`/`End`), selection toggle (a click on an inner action control does not toggle the row), and `ArrowRight`/`ArrowLeft` inline disclosure expansion. |
| `<surface-tooltip>` | `SurfaceTooltipElement` | `sm-tooltip-host` | `@media (hover: hover)` hover delay (`500ms`) + immediate display on keyboard (`:focus-visible`) focus only, WCAG 1.4.13 hoverable Rich popup, RTL-aware viewport flip (`data-sm-placement`; `start`/`end` are logical), isolated `Escape` dismiss. Before the element is defined, a plain tooltip shows on `:focus-visible` through CSS alone. |
| `<surface-toolbar>` | `SurfaceToolbarElement` | `sm-toolbar-host` | WAI-ARIA toolbar roving `tabindex` (`ArrowLeft`/`ArrowRight` horizontal or `ArrowUp`/`ArrowDown` vertical, `Home`/`End`, skipping disabled and hidden controls). Text inputs keep their caret keys, a key a nested control already handled (`defaultPrevented`) is ignored, and a nested segmented button, button group, radio group, tab list or listbox counts as one stop. |
| `<surface-date-picker>` | `SurfaceDatePickerElement` | `sm-date-picker-host` | 2D calendar grid roving `tabindex` (`±1 day`, `±1 week`, `Home`/`End`, `PageUp`/`PageDown` month/year), single & range selection, docked viewport flip, modal focus trap & restore. The tab stop is always an enabled day (the SSR fallback); `aria-selected` is on the gridcell and each day button names its full date. Month titles and day names follow an explicit `lang` on the picker or an ancestor (`Intl.DateTimeFormat`), else English like the server render. The docked picker closes when focus leaves it. |
| `<surface-time-picker>` | `SurfaceTimePickerElement` | `sm-time-picker-host` | Hour/minute spinbutton stepping (`ArrowUp`/`ArrowDown`), unit switching (`ArrowLeft`/`ArrowRight`), auto-advance numeric input, every keystroke kept in the named `<input type="time">` and committed (`change`) on field `change`/`blur`, dial selection via data attributes, `Escape` focus restore. |

Selection controls `<surface-switch>` (`sm-switch-host`), `<surface-radio>`
(`sm-radio-host`), and `<surface-select>` (`sm-select-host`) render Light-DOM
host wrappers for consistent layout and styling. They rely purely on native
HTML form controls and CSS and need no JS class in `surface-elements.js`.
Pure structural or passive components (`divider`, `badge`, `banner`, `fab`,
`extended_fab`, `top_app_bar`, `nav_bar`, `nav_rail`, `app_scaffold`,
`progress_indicator`, `loading_indicator`) likewise require no custom element
controller.

## Browser tests for `surface-elements.js` in CI (issue #446)

`scripts/elements-js-probe.mjs` drives Chrome over CDP with trusted key and
mouse input. It loads `surface-elements.js` and `surface-material.css` and fails
(exit 1) when an element check fails. It also compares the computed style of
the HTML slider, the wavy progress and the time picker with the Canvas sizes,
in light and dark.

- CI runs it in the `browser-e2e` job, after `setup-chrome`, with `CHROME` set
  to that Chrome binary.
- `scripts/check.sh` runs it when `CHROME` is set or the macOS Chrome app
  exists. Otherwise it prints `did not run`. A skipped probe is not evidence.

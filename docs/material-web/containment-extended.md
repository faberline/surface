# HTML Containment Extended (Bottom Sheet, Side Sheet, Carousel, Divider, List, Tooltip)

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md), [HTML Dialog](dialog.md), and
[Web Components](web-components.md) first.

This specification covers the six remaining MD3 Containment & Overlay families
for `surface-material-html`:

- `bottom_sheet` & `side_sheet` (`crates/surface-material-html/src/sheet.rs`, `<surface-sheet>`)
- `carousel` (`crates/surface-material-html/src/carousel.rs`, `<surface-carousel>`)
- `divider` (`crates/surface-material-html/src/divider.rs`)
- `list` (`crates/surface-material-html/src/list.rs`, `<surface-list>`)
- `tooltip` (`crates/surface-material-html/src/tooltip.rs`, `<surface-tooltip>`)

---

## Bottom Sheet & Side Sheet (`<surface-sheet>`)

- Builders:
  - `bottom_sheet<H: Host>(options: BottomSheetOptions<'_, H>) -> Option<Node<H>>`
  - `side_sheet<H: Host>(options: SideSheetOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-sheet class="sm-sheet-host" data-sm-sheet-id="{id}">`
- `SheetKind`: `Modal` (default) or `Standard` (coplanar/docked)
- `SideSheetEdge`: `End` (default, logical trailing) or `Start` (logical leading)

### Options summary

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `headline` | Required | Valid ID; non-blank accessible heading (`id="{id}-headline"`) |
| `kind` | `Modal` | Modal uses `<dialog class="sm-sheet ...">` with scrim & focus trap; Standard uses `<aside class="sm-sheet ...">` |
| `open` | `false` (`Modal`), `true` (`Standard`) | Renders `open` / `.sm-sheet--open` |
| `show_drag_handle` | `true` (`BottomSheet`) | Decorative drag pill (`.sm-sheet__handle`); 48dp strip on coarse pointer, 32dp on fine pointer |
| `edge` | `End` (`SideSheet`) | `.sm-sheet--edge-end` or `.sm-sheet--edge-start` (RTL-mirrored via logical properties) |
| `body` | `None` | Optional `H::Slot` in `.sm-sheet__body` |
| `actions` | `[]` | Optional action slots in `.sm-sheet__actions` |
| `close_label` | `"Close"` | `aria-label` on close icon button (`data-sm-sheet-close`) |
| `close_on_backdrop` | `true` | When `false`, sets `data-sm-close-on-backdrop="false"` |
| `density` | `None` | Optional `data-sm-density` (padding scales 24→16dp; side sheet header 64→48dp) |
| `on_close` | `None` | `Event::Close` on sheet root |
| `data_attrs` | `[]` | Validated `data-*` on sheet root |

### Behavior (`<surface-sheet>`)

| Mode | Behavior |
| --- | --- |
| JavaScript off | Server-rendered `open(true)` modal `<dialog>` or standard `<aside>` displays in place; forms inside submit natively. |
| JavaScript on (`<surface-sheet>`) | External `[data-sm-sheet-open="{id}"]` triggers open modal sheets via `showModal()` (or toggle `.sm-sheet--open` on standard sheets). Modal sheets trap focus, close on `[data-sm-sheet-close]`, backdrop click (unless disabled), or `Escape` (respecting **Escape layer isolation** when an inner menu/tooltip/select is open), and **restore focus to the invoking trigger** on close. |

---

## Carousel (`<surface-carousel>`)

- Builder: `carousel<H: Host>(options: CarouselOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-carousel class="sm-carousel-host">`
- `CarouselLayout`: `MultiBrowse` (default), `Uncontained`, `Hero`, `FullScreen`

### `CarouselOptions<'a, H>` & `CarouselItem<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` on `role="region"` |
| `layout` | `MultiBrowse` | `.sm-carousel--multi-browse`, `--uncontained`, `--hero`, `--full-screen` |
| `items` | `[]` | Non-empty `Vec<CarouselItem>` (`id`, `label`, `content: H::Slot`) |
| `show_controls` | `true` | Renders previous/next navigation icon buttons (`data-sm-carousel-prev` / `-next`) |
| `density` | `None` | Optional `data-sm-density` (inter-item gap scales 8→4dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-carousel` |

### Behavior (`<surface-carousel>`)

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native CSS scroll-snap (`scroll-snap-type: x mandatory`) supports touch swipe, trackpad scroll, and horizontal keyboard scroll inside `.sm-carousel__track`. |
| JavaScript on (`<surface-carousel>`) | Enforces roving `tabindex` across slide items; `ArrowLeft`/`ArrowRight` (RTL-aware), `Home`, `End`, `PageUp`, `PageDown`, and prev/next buttons smoothly scroll and align items (`behavior: "auto"` under `prefers-reduced-motion: reduce`), updating prev/next `disabled` states at track boundaries. |

---

## Divider

- Builder: `divider<H: Host>(options: DividerOptions<'_>) -> Option<Node<H>>`
- `DividerInset`: `Full` (default), `Leading`, `Middle`
- `DividerOrientation`: `Horizontal` (default) or `Vertical`
- `DividerWeight`: `Regular` (1dp, default) or `Heavy` (8dp)

Emits `<hr class="sm-divider ...">` for horizontal dividers or
`<div class="sm-divider sm-divider--vertical" role="separator" aria-orientation="vertical">`
for vertical dividers. Decorative dividers set `aria-hidden="true"` when
`decorative(true)` is set. Thickness is density-invariant (`1dp` or `8dp`).
Requires no JavaScript.

---

## List (`<surface-list>`)

- Builder: `list<H: Host>(options: ListOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-list class="sm-list-host">`
- `ListStyle`: `Standard` (default), `Expressive`, `Segmented` (separated rounded row cards)
- `ListSelection`: `None` (default), `Single`, `Multiple`
- `ListItemAction<H>`: `None`, `Link(Href)`, `Submit(SubmitAction)`, `Command(H::Handler)`

### `ListItem<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `headline` | Required | Valid ID; non-blank primary line |
| `overline`, `supporting_text` | `None` | Optional overline and 1–2 line supporting copy |
| `leading`, `trailing` | `None` | Optional `H::Slot` (icon, avatar, thumbnail, badge, trailing text, or checkbox/switch) |
| `action` | `None` | Interactive primary row action |
| `selected`, `disabled` | `false` | Adds `.sm-list__item--selected` / `--disabled` and `aria-selected` / `aria-disabled` |
| `expanded`, `children` | `None`, `[]` | Optional inline disclosure subtree (`<details>` fallback or `aria-expanded` button) |
| `data_attrs` | `[]` | Validated `data-*` on `<li>` |

### `ListOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` |
| `style` | `Standard` | `.sm-list--standard`, `--expressive`, `--segmented` |
| `selection` | `None` | Uses `role="listbox"` + `role="option"` when selectable; `<ul>` / `<li>` otherwise |
| `items` | `[]` | Non-empty `Vec<ListItem>` |
| `dividers` | `false` | Inserts inset dividers between rows |
| `density` | `None` | Optional `data-sm-density` (1-line 56→36dp, 2-line 72→52dp, 3-line 88→64dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-list` |

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native links, submit rows, embedded checkboxes/switches, and `<details>` expandable rows work without JS. |
| JavaScript on (`<surface-list>`) | Roving `tabindex` for selectable/interactive lists (`ArrowDown`/`ArrowUp`/`Home`/`End`, skipping disabled rows); `Enter`/`Space` activates or toggles selection; `ArrowRight`/`ArrowLeft` expand/collapse disclosure rows; Expressive selected rows morph corners per Pillar 1. |

---

## Tooltip (`<surface-tooltip>`)

- Builder: `tooltip<H: Host>(options: TooltipOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-tooltip class="sm-tooltip-host">`
- `TooltipKind`: `Plain` (short non-interactive label, default) or `Rich` (title + supporting text + optional action slot)
- `TooltipPlacement`: `Top` (default), `Bottom`, `Start`, `End`

### `TooltipOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `trigger`, `text` | Required | Valid ID (`id="{id}-tip"` on popup); trigger `H::Slot`; non-blank tooltip text |
| `kind` | `Plain` | `.sm-tooltip--plain` (24dp min height) or `.sm-tooltip--rich` |
| `subhead` | `None` | Optional heading for `Rich` tooltip |
| `action` | `None` | Optional action button/link slot (only allowed on `Rich`; returns `None` on `Plain`) |
| `placement` | `Top` | Preferred edge; flips automatically at viewport boundary (`data-sm-placement`) |
| `open` | `false` | SSR open state |
| `density` | `None` | Optional `data-sm-density` (Plain stays 24dp; Rich padding scales 16→12dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-tooltip` |

### HTML & behavior (`<surface-tooltip>`)

```html
<surface-tooltip class="sm-tooltip-host">
  <span id="copy-tip" class="sm-tooltip sm-tooltip--plain" data-sm-placement="top">
    <span class="sm-tooltip__trigger" data-sm-tooltip-trigger><!-- trigger slot --></span>
    <span id="copy-tip-tip" class="sm-tooltip__popup" role="tooltip" hidden>Copy link</span>
  </span>
</surface-tooltip>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Trigger links its `aria-describedby="{id}-tip"` to the tooltip text so screen readers still announce it; CSS `:focus-visible` can show plain tooltips without JS. |
| JavaScript on (`<surface-tooltip>`) | Shows after hover delay (`500ms`, gated by `@media (hover: hover)`) or immediately on `:focus-visible`, stays open while pointer moves onto a `Rich` tooltip popup (WCAG 1.4.13 Hoverable), flips `data-sm-placement` (`top <-> bottom`, `start <-> end`) to stay inside viewport bounds, and closes on `Escape` **without closing any enclosing Dialog or Sheet** (Escape layer isolation). |

## CSS & CSP

- CSS files: `sheet.css`, `carousel.css`, `divider.css`, `list.css`, `tooltip.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero inline styles, zero Shadow DOM, zero HTML string injection.

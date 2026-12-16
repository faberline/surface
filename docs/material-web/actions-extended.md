# HTML Actions Extended (Icon Button, Segmented Button, Button Group, Split Button, FAB, Extended FAB, FAB Menu)

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md), [HTML Button](button.md), and
[Web Components](web-components.md) first.

This specification covers the seven remaining MD3 Action families for
`surface-material-html`, bringing Actions to full 8/8 parity with
`surface-material`:

- `icon_button` (`crates/surface-material-html/src/icon_button.rs`, `<surface-icon-button>`)
- `segmented_button` (`crates/surface-material-html/src/segmented_button.rs`, `<surface-segmented-button>`)
- `button_group` (`crates/surface-material-html/src/button_group.rs`, `<surface-button-group>`)
- `split_button` (`crates/surface-material-html/src/split_button.rs`, `<surface-split-button>`)
- `fab`, `extended_fab`, `fab_menu` (`crates/surface-material-html/src/fab.rs`, `<surface-fab-menu>`)

All builders accept `.density(Density)` (overriding inherited `data-sm-density`)
and honor Expressive press/selection corner morphing, `@media (hover: hover)`
state layers, `:focus-visible` 3px rings, and `TargetMode::Auto` hit targets.

---

## Icon Button (`<surface-icon-button>`)

- Builder: `icon_button<H: Host>(options: IconButtonOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-icon-button class="sm-icon-button-host">`
- `IconButtonAppearance`: `Standard` (default), `Filled`, `Tonal`, `Outlined`
- `IconButtonSize`: `ExtraSmall` (32dp), `Small` (40dp, default), `Medium` (56dp), `Large` (96dp), `ExtraLarge` (136dp)
- `IconButtonWidth`: `Default`, `Narrow`, `Wide`
- `IconButtonShape`: `Round` (default), `Square`

### `IconButtonOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `accessible_name`, `icon` | Required | Valid ID; non-blank `aria-label` (icon-only control must be named); `IconSource` |
| `selected_icon` | `None` | Replaces `icon` when `selected == Some(true)` |
| `appearance`, `size`, `width`, `shape` | `Standard`, `Small`, `Default`, `Round` | Emits `.sm-icon-button--*` modifiers |
| `action` | Required | `ButtonAction<H>` (`Submit`, `Link`, or `Command`) |
| `selected` | `None` | `Some(bool)` enables toggle semantics (`aria-pressed="true"|"false"`) and Expressive Round↔Square morph; rejected for `Link` |
| `disabled` | `false` | Native `disabled` on `<button>`, or `role="link" aria-disabled="true"` (no `href`) on `<a>` |
| `density` | `None` | Optional per-component `data-sm-density="0|-1|-2|-3"` (clamps Small to 28dp) |
| `data_attrs` | `[]` | Validated `data-*` on root control |

### HTML, classes, and behavior

```html
<surface-icon-button class="sm-icon-button-host">
  <button id="pin-btn" type="button"
          class="sm-icon-button sm-icon-button--tonal sm-icon-button--small sm-icon-button--round"
          aria-label="Pin workspace" aria-pressed="false">
    <svg class="sm-icon-button__icon" viewBox="0 -960 960 960" fill="currentColor" aria-hidden="true" focusable="false"><path d="..."/></svg>
  </button>
</surface-icon-button>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<button>` / `<a>` submit and navigation; `aria-pressed` reflects SSR toggle state. |
| JavaScript on (`<surface-icon-button>`) | Toggles `.sm-icon-button--pressing` on pointer press and `Enter`/`Space` for Expressive corner morph; for client-managed toggles (`data-sm-toggle="client"`), flips `aria-pressed`, swaps selected/unselected icon visibility, and dispatches `change`. |

---

## Segmented Button (`<surface-segmented-button>`)

- Builder: `segmented_button<H: Host>(options: SegmentedButtonOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-segmented-button class="sm-segmented-button-host">`
- `SegmentedSelection`: `Single` (default) or `Multiple`
- `SegmentAction<H>`: `Submit(SubmitAction)` or `Command(H::Handler)`

### `SegmentedButtonOptions<'a, H>` & `SegmentItem<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank group `aria-label` |
| `selection` | `Single` | `Single` emits `role="radiogroup"` + `role="radio"` (`aria-checked`); `Multiple` emits `role="group"` + `aria-pressed` |
| `segments` | `[]` | Must contain 2 to 5 valid `SegmentItem` entries; each needs `id`, `label` or `accessible_name`+`icon`, `selected`, `disabled`, `action` |
| `show_check` | `true` | Displays `MaterialSymbol::Check` (`.sm-segmented__check`) on selected segments |
| `density` | `None` | Optional `data-sm-density` (base 40dp, min clamp 28dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-segmented` |

### HTML, classes, and behavior

```html
<surface-segmented-button class="sm-segmented-button-host" data-sm-selection="single">
  <div id="auto-ask" class="sm-segmented" role="radiogroup" aria-label="Auto-Ask mode">
    <button id="auto-ask-inherit" type="button" role="radio" aria-checked="true" tabindex="0"
            class="sm-segmented__item sm-segmented__item--selected">
      <svg class="sm-segmented__check" aria-hidden="true" focusable="false"><path d="..."/></svg>
      <span class="sm-segmented__label">Inherit</span>
    </button>
    <button id="auto-ask-on" type="button" role="radio" aria-checked="false" tabindex="-1"
            class="sm-segmented__item">
      <span class="sm-segmented__label">On</span>
    </button>
    <button id="auto-ask-off" type="button" role="radio" aria-checked="false" tabindex="-1"
            class="sm-segmented__item">
      <span class="sm-segmented__label">Off</span>
    </button>
  </div>
</surface-segmented-button>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Submit segments post their `name`/`value` directly; visual selection reflects SSR attributes. |
| JavaScript on (`<surface-segmented-button>`) | Enforces **roving `tabindex`** (active segment `tabindex="0"`, siblings `"-1"`). `ArrowLeft`/`ArrowRight` (RTL-aware), `Home`, and `End` move focus across enabled segments. `Enter`/`Space` or click updates `aria-checked`/`aria-pressed`, `.sm-segmented__item--selected`, checkmark visibility, and dispatches bubbling `change`. |

---

## Button Group (`<surface-button-group>`)

- Builder: `button_group<H: Host>(options: ButtonGroupOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-button-group class="sm-button-group-host">`
- `ButtonGroupKind`: `Standard` (spaced expressive row, default) or `Connected` (shared inner corners that morph on selection)
- `ButtonGroupSelection`: `None` (commands), `Single`, or `Multiple`

### `ButtonGroupOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` on `role="group"` |
| `kind` | `Standard` | `.sm-button-group--standard` or `.sm-button-group--connected` |
| `size` | `Small` | Matches `ButtonSize` (`ExtraSmall`..`ExtraLarge`) |
| `selection` | `None` | Controls toggle/radio management when upgraded |
| `items` | `[]` | 2+ button items (label/icon, `action`, `selected`, `disabled`) |
| `density` | `None` | Optional `data-sm-density` (Small base 40dp, min 28dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-button-group` |

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native buttons/links work directly with full visual grouping. |
| JavaScript on (`<surface-button-group>`) | Enforces roving `tabindex` (`ArrowLeft`/`ArrowRight` RTL-aware, `Home`/`End`, skipping disabled buttons), applies `.sm-button-group__item--pressing` for Expressive connected width/corner morph, and updates `aria-pressed` when `selection` is `Single` or `Multiple`. |

---

## Split Button (`<surface-split-button>`)

- Builder: `split_button<H: Host>(options: SplitButtonOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-split-button class="sm-split-button-host">`
- Pairs a primary action button (`.sm-split-button__leading`) with a trailing
  disclosure button (`.sm-split-button__trailing`) that opens an anchored menu
  (`MenuEntry<'a, H>` list).

### `SplitButtonOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label`, `action` | Required | Valid ID; primary button label and `ButtonAction<H>` |
| `menu_label` | `"More options"` | Non-blank `aria-label` on trailing disclosure button and `[role="menu"]` |
| `entries` | `[]` | At least one `MenuEntry::Item` for the trailing popup menu |
| `appearance`, `size` | `Filled`, `Small` | `Elevated`, `Filled`, `Tonal`, `Outlined`; `ExtraSmall`..`ExtraLarge` |
| `icon` | `None` | Optional leading icon on primary button |
| `open`, `disabled` | `false` | SSR open menu state; disabled disables both halves |
| `placement` | `BottomEnd` | Preferred menu placement; flips automatically at viewport edges |
| `density` | `None` | Optional `data-sm-density` (min clamp 28dp) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-split-button` |

| Mode | Behavior |
| --- | --- |
| JavaScript off | Primary button submits/navigates normally; `open(true)` menu exposes links/submit items directly. |
| JavaScript on (`<surface-split-button>`) | Trailing button toggles `[role="menu"]` (`aria-expanded`, `aria-controls`), flips chevron rotation (respecting `prefers-reduced-motion`), applies full [Menu](menu.md) UX (roving `tabindex`, `ArrowDown`/`ArrowUp`/`Home`/`End`, 500ms typeahead, viewport collision flip), and restores focus to the trailing button on `Escape` or item activation. |

---

## FAB, Extended FAB & FAB Menu (`<surface-fab-menu>`)

All three live in `crates/surface-material-html/src/fab.rs`:

- `fab<H: Host>(options: FabOptions<'_, H>) -> Option<Node<H>>`
- `extended_fab<H: Host>(options: ExtendedFabOptions<'_, H>) -> Option<Node<H>>`
- `fab_menu<H: Host>(options: FabMenuOptions<'_, H>) -> Option<Node<H>>`
- `FabPalette`: `PrimaryContainer` (default), `Primary`, `SecondaryContainer`, `Secondary`, `TertiaryContainer`, `Tertiary`, `Surface`
- `FabSize`: `Small` (40dp), `Standard` (56dp, default), `Medium` (80dp), `Large` (96dp)

### Options summary

| Builder | Required | Key Optional Fields | Density Clamp |
| --- | --- | --- | --- |
| `FabOptions` | `id`, `accessible_name`, `icon`, `action` | `size` (`Standard`), `palette` (`PrimaryContainer`), `lowered` (`false`), `disabled`, `density`, `data_attrs` | Std 56→48dp (Small 40→36dp) |
| `ExtendedFabOptions` | `id`, `label`, `action` | `icon` (`Option<IconSource>`), `size` (`Standard`), `palette`, `expanded` (`true`), `lowered`, `disabled`, `density`, `data_attrs` | 56→44dp |
| `FabMenuOptions` | `id`, `accessible_name`, `icon`, `entries` (1–6 items) | `close_icon` (`MaterialSymbol::Close`), `close_label` (`"Close menu"`), `palette`, `open` (`false`), `density`, `data_attrs` | Items 56→44dp |

### `<surface-fab-menu>` HTML and behavior

```html
<surface-fab-menu class="sm-fab-menu-host">
  <div id="create-fab" class="sm-fab-menu">
    <ul id="create-fab-list" class="sm-fab-menu__list" role="menu" aria-label="Create" hidden>
      <li class="sm-fab-menu__item" role="none">
        <a class="sm-fab-menu__action" role="menuitem" tabindex="-1" href="/new/doc">
          <svg class="sm-fab-menu__action-icon" aria-hidden="true" focusable="false"><path d="..."/></svg>
          <span class="sm-fab-menu__action-label">New document</span>
        </a>
      </li>
    </ul>
    <button type="button" class="sm-fab sm-fab--standard sm-fab--primary-container sm-fab-menu__toggle"
            aria-label="Create" aria-haspopup="menu" aria-expanded="false" aria-controls="create-fab-list"
            data-sm-fab-toggle>
      <svg class="sm-fab__icon" aria-hidden="true" focusable="false"><path d="..."/></svg>
    </button>
  </div>
</surface-fab-menu>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Standalone `fab` and `extended_fab` are native `<button>`/`<a>`. An `open(true)` `fab_menu` displays its action pills directly for native link/submit use. |
| JavaScript on (`<surface-fab-menu>`) | Toggle button opens/closes `.sm-fab-menu__list`, swaps icon and `aria-label` to `close_label`, moves focus into the list (`ArrowUp`/`ArrowDown`/`Home`/`End` + 500ms typeahead), checks viewport bounds (`data-sm-placement`), and closes on `Escape`, item activation, or outside click while restoring focus to the toggle FAB. |

## CSS & CSP

- CSS files: `icon-button.css`, `segmented-button.css`, `button-group.css`, `split-button.css`, `fab.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero inline styles, zero Shadow DOM, zero HTML string injection.

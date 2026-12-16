# HTML Navigation Extended (Navigation Bar, Toolbar)

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md),
[HTML Navigation](navigation.md), and [Web Components](web-components.md) first.

This specification covers the two remaining MD3 Navigation & Bar families for
`surface-material-html`, completing all 6/6 Navigation families:

- `nav_bar` (`crates/surface-material-html/src/nav_bar.rs`)
- `toolbar` (`crates/surface-material-html/src/toolbar.rs`, `<surface-toolbar>`)

Both reuse `NavDestination` (from `navigation.rs`) or standard button/icon
slots and obey container and per-component `data-sm-density` cascading.

---

## Navigation Bar (`nav_bar`)

- Builder: `nav_bar<H: Host>(options: NavBarOptions<'_, H>) -> Option<Node<H>>`
- `NavBarLayout`:
  - `Vertical` (default, `.sm-nav-bar--vertical`): compact bottom bar with stacked icon pill + label (base 80dp, clamps to 56dp at `-3`).
  - `Horizontal` (`.sm-nav-bar--horizontal`): medium expressive flexible bar with leading icon beside label inside the active indicator pill (base 64dp, clamps to 48dp at `-3`).

### `NavBarOptions<'a>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` on `<nav>` |
| `layout` | `Vertical` | `Vertical` or `Horizontal` |
| `destinations` | `[]` | Must contain 2 to 6 valid `NavDestination` items (recommended 3–5) |
| `density` | `None` | Optional `data-sm-density="0|-1|-2|-3"` |
| `data_attrs` | `[]` | Validated `data-*` on `<nav>` |

Returns `None` for an invalid `id`, blank `label`, fewer than 2 or more than 6
destinations, any invalid `NavDestination`, or invalid `data-*` attributes.

### HTML structure

```html
<nav id="main-nav-bar" class="sm-nav-bar sm-nav-bar--vertical" aria-label="Primary navigation">
  <ul class="sm-nav-bar__list">
    <li class="sm-nav-bar__item">
      <a id="nav-home" class="sm-nav-bar__link sm-nav-bar__link--active" href="/" aria-current="page">
        <span class="sm-nav-bar__indicator">
          <svg class="sm-nav-bar__icon" aria-hidden="true" focusable="false"><path d="..."/></svg>
        </span>
        <span class="sm-nav-bar__label">Home</span>
      </a>
    </li>
  </ul>
</nav>
```

### Classes & behavior

| Class | Use |
| --- | --- |
| `sm-nav-bar`, `--vertical`, `--horizontal` | Root `<nav>` and layout modifier |
| `sm-nav-bar__list`, `__item` | Flex list and equal-width cells |
| `sm-nav-bar__link`, `--active`, `--disabled` | Destination anchor |
| `sm-nav-bar__indicator`, `__icon`, `__label` | Active pill, icon, and text |
| `sm-nav-bar__badge`, `--dot`, `--label` | Optional dot or count badge on icon |

Navigation Bar relies purely on native `<nav>` and `<a>` semantics with
`aria-current="page"` and requires no JavaScript.

---

## Toolbar (`<surface-toolbar>`)

- Builder: `toolbar<H: Host>(options: ToolbarOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-toolbar class="sm-toolbar-host">`
- `ToolbarKind`: `Docked` (full-width bottom/top bar, default) or `Floating` (elevated rounded pill)
- `ToolbarPalette`: `Standard` (surface container, default) or `Vibrant` (primary/tertiary expressive container)
- `ToolbarOrientation`: `Horizontal` (default) or `Vertical` (only for `Floating`)

### `ToolbarOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` on `role="toolbar"` |
| `kind` | `Docked` | `.sm-toolbar--docked` or `.sm-toolbar--floating` |
| `palette` | `Standard` | `.sm-toolbar--standard` or `.sm-toolbar--vibrant` |
| `orientation` | `Horizontal` | Sets `aria-orientation="horizontal"|"vertical"` and modifier class |
| `items` | `[]` | Non-empty `Vec<H::Slot>` of icon buttons, buttons, toggles, or split/menu triggers |
| `fab` | `None` | Optional adjacent FAB slot (`.sm-toolbar__fab`) rendered beside a `Floating` toolbar |
| `density` | `None` | Optional `data-sm-density` (base 64dp, min clamp 40dp; embedded controls inherit density) |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-toolbar` |

### HTML structure

```html
<surface-toolbar class="sm-toolbar-host">
  <div class="sm-toolbar-wrap">
    <div id="editor-tools" class="sm-toolbar sm-toolbar--floating sm-toolbar--vibrant sm-toolbar--horizontal"
         role="toolbar" aria-label="Formatting tools" aria-orientation="horizontal">
      <!-- button / icon_button / menu trigger slots -->
    </div>
    <!-- optional .sm-toolbar__fab -->
  </div>
</surface-toolbar>
```

### ARIA & behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | All buttons, links, toggles, and submit controls inside the toolbar work natively with standard `Tab` navigation. |
| JavaScript on (`<surface-toolbar>`) | Implements WAI-ARIA APG **Toolbar** roving `tabindex`: exposes one `Tab` stop for the toolbar, moves focus across enabled direct controls with `ArrowLeft`/`ArrowRight` (horizontal, RTL-aware) or `ArrowUp`/`ArrowDown` (vertical), plus `Home`/`End`. Embedded `<surface-menu>` or `<surface-split-button>` popups retain their own vertical navigation and Escape isolation. |

## CSS & CSP

- CSS files: `nav-bar.css`, `toolbar.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero inline styles, zero Shadow DOM, zero HTML string injection.

# HTML Navigation (Top App Bar, Rail, Drawer, App Scaffold)

Status: implemented. Read the [shared design](../material-web.md) and
[Web Components](web-components.md) first.

This family provides four layout and navigation components in
[`navigation.rs`](../../crates/surface-material-html/src/navigation.rs):
`top_app_bar`, `nav_rail`, `nav_drawer`, and `app_scaffold`, sharing
`NavDestination`.

---

## Shared type: `NavDestination<'a>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label`, `href`, `icon` | Required | Valid ID; non-blank label; validated `Href` |
| `active_icon` | `None` | Replaces `icon` when `active` is `true` |
| `active` | `false` | Adds `--active` class and `aria-current="page"` |
| `badge` | `None` | `Some("")` (via `.badge_dot()`) renders a dot in `nav_rail`; `Some("3")` renders a label badge |
| `disabled` | `false` | Omits `href`, sets `role="link"` and `aria-disabled="true"` |
| `data_attrs` | `[]` | Validated `data-*` on `<a>` |

---

## Top App Bar

- Builder: `top_app_bar<H: Host>(options: TopAppBarOptions<'_, H>) -> Option<Node<H>>`
- `TopAppBarAppearance`: `Small` (default), `CenterAligned`, `Medium`, `Large`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `title` | Required | Valid ID; non-blank title |
| `heading_level` | `1` | Must be in `1..=6` (`<h1>`..`<h6>`) |
| `appearance` | `Small` | `.sm-app-bar--small` / `--center-aligned` / `--medium` / `--large` |
| `elevated` | `false` | Adds `.sm-app-bar--elevated` |
| `leading` | `None` | Optional slot in `.sm-app-bar__leading` (for example a drawer toggle button) |
| `actions` | `[]` | Optional slots in `.sm-app-bar__actions` |
| `data_attrs` | `[]` | Validated `data-*` on `<header>` |

Emits `<header id class="sm-app-bar ...">` with optional `.sm-app-bar__leading`,
`<hN class="sm-app-bar__title">`, and optional `.sm-app-bar__actions`.

---

## Navigation Rail

- Builder: `nav_rail<H: Host>(options: NavRailOptions<'_, H>) -> Option<Node<H>>`
- Options: `id`, `label` (`aria-label`), `header` (optional slot), `destinations` (must be non-empty), `footer` (optional slot), `data_attrs`.
- Emits `<nav id class="sm-nav-rail" aria-label>` containing optional `.sm-nav-rail__header`, `<ul class="sm-nav-rail__list">` -> `<li class="sm-nav-rail__item">` -> `<a class="sm-nav-rail__link">` (with `.sm-nav-rail__indicator`, `.sm-nav-rail__icon`, optional `.sm-nav-rail__badge--dot` or `--label`, and `.sm-nav-rail__label`), and optional `.sm-nav-rail__footer`.

---

## Navigation Drawer (`<surface-drawer>`)

- Builder: `nav_drawer<H: Host>(options: NavDrawerOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-drawer class="sm-drawer-host" data-sm-drawer-id="{id}">`
- `NavDrawerKind`: `Standard` (default, `.sm-drawer--standard`), `Modal` (`.sm-drawer--modal`)
- `NavDrawerSection<'a>`: optional `heading` (`.sm-drawer__section-heading`) and non-empty `destinations` (`Vec<NavDestination<'a>>`).

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` on `<nav>` |
| `kind` | `Standard` | `NavDrawerOptions::modal(id, label)` creates a closed `Modal` drawer |
| `open` | `true` (`Standard`), `false` (`modal`) | Adds `.sm-drawer--open` and `data-sm-open="true"|"false"` |
| `header`, `footer` | `None` | Optional slots in `.sm-drawer__header` / `.sm-drawer__footer` |
| `sections` | `[]` | Must be non-empty; sections are separated by `<hr class="sm-drawer__divider">` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-drawer` |

- Modal drawers render `<div class="sm-drawer__scrim" data-sm-drawer-close aria-hidden="true">` and set `aria-modal="true"` on `<nav class="sm-drawer__panel">`.
- External toggle buttons use `data-sm-drawer-toggle="{id}"`; close controls inside the drawer use `data-sm-drawer-close`.
- Drawer links use `.sm-drawer__link` (`--active`, `--disabled`), `.sm-drawer__icon`, `.sm-drawer__label`, and optional non-empty `.sm-drawer__badge`.

---

## App Scaffold

- Builder: `app_scaffold<H: Host>(options: AppScaffoldOptions<'_, H>) -> Option<Node<H>>`
- Options: `id`, `main` (required slot), `main_id` (defaults to `"{id}-main"`), `skip_link_label` (defaults to `Some("Skip to main content")`), `top_bar` (optional slot), `navigation` (optional slot), `data_attrs`.
- Emits `<div id class="sm-scaffold">` with:
  1. Optional skip link `<a class="sm-scaffold__skip" href="#{main_id}">`
  2. Optional `<div class="sm-scaffold__top-bar">`
  3. `<div class="sm-scaffold__body">` containing optional `<div class="sm-scaffold__nav">` and `<main id="{main_id}" class="sm-scaffold__main" tabindex="-1">`.

## Behavior

| Mode | Behavior |
| --- | --- |
| JavaScript off | Top app bar, rail, standard drawer, skip link, and all navigation `<a>` links work natively. |
| JavaScript on (`<surface-drawer>`) | Syncs `aria-expanded` and `aria-controls="{id}"` on `[data-sm-drawer-toggle="{id}"]`. Toggling opens/closes `.sm-drawer--open` and `data-sm-open`. For modal drawers, opening focuses the first focusable element inside `.sm-drawer__panel`, clicking `[data-sm-drawer-close]` (including the scrim) or pressing `Escape` closes it, and closing restores focus to the trigger. |

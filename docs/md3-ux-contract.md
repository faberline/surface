# Material Design 3 (M3 Expressive) UI & UX Contract

Status: accepted specification for Phase 1 Docs (Canvas `surface-material` + HTML `surface-material-html`).
Date: 2026-12-16

This document defines the six shared Material Design 3 UI and UX behavior
pillars enforced across both Surface rendering tracks:

- **Canvas track (`surface-material`)**: Desktop native GPU and browser WebGPU.
- **HTML track (`surface-material-html` + `surface-elements.js`)**: Semantic
  Light-DOM HTML, `@layer surface-material` CSS, and zero-dependency Light-DOM
  Custom Elements.

Both tracks read their numeric tokens, spring presets, density step rules, and
component sizing limits from a single source of truth: `surface-material-tokens`.
For component-level APIs and markup, see [material.md](material.md) (Canvas) and
[material-web.md](material-web.md) (HTML).

---

## Pillar 1: M3 Expressive Motion & Reduced-Motion Fallback

Surface defaults to **`MotionScheme::Expressive`** on both tracks while keeping
**`MotionScheme::Standard`** available as an explicit opt-in.

- **Canvas API**: `Theme::default()` / `Theme::light()` / `Theme::dark()` /
  `Theme::from_seed(...)` default to `MotionScheme::Expressive`. Override with
  `Theme::with_motion_scheme(MotionScheme::Standard)`.
- **HTML / CSS API**: `:root` defaults to Expressive motion custom properties.
  Any root or subtree can switch schemes via `data-sm-motion="expressive"` or
  `data-sm-motion="standard"`.

### Spring physics table (`surface-material-tokens::motion`)

All springs use unit mass (`m = 1.0`). Spatial springs animate geometry
(position, size, expand/collapse, press/selection corner morphing). Effects
springs animate non-geometric properties (color, opacity, state layers) and are
critically damped (`damping_ratio = 1.0`, zero overshoot) in both schemes.

| Scheme | Track | Speed | Stiffness (`k`) | Damping Ratio (`ζ`) | Typical Use |
| --- | --- | --- | ---: | ---: | --- |
| **Expressive** (default) | Spatial | Fast | `800.0` | `0.6` | Button/IconButton/Segment press corner morph, chip/switch thumb bounce |
| **Expressive** (default) | Spatial | Default | `380.0` | `0.8` | Menu/Select/Tooltip expand, Search view open, Tab indicator glide |
| **Expressive** (default) | Spatial | Slow | `200.0` | `0.8` | Bottom/Side sheet slide, Navigation drawer, Dialog/Carousel settle |
| **Standard** (opt-in) | Spatial | Fast | `1400.0` | `0.9` | Utilitarian compact press/selection transitions |
| **Standard** (opt-in) | Spatial | Default | `700.0` | `0.9` | Standard menu, tab indicator, and sheet expansion |
| **Standard** (opt-in) | Spatial | Slow | `300.0` | `0.9` | Large surface transitions without expressive bounce |
| **Expressive & Standard** | Effects | Fast | `3800.0` | `1.0` | State layers (hover/focus/press), badge fade, tooltip opacity |
| **Expressive & Standard** | Effects | Default | `1600.0` | `1.0` | Container fill/border color transitions, banner/snackbar opacity |
| **Expressive & Standard** | Effects | Slow | `800.0` | `1.0` | Scrim fade, theme/surface cross-fade |

### Press & selection corner shape morphing

Interactive Expressive controls morph their border radius when pressed or
selected using the Spatial Fast spring (`800 / 0.6`):

- **Buttons & Icon Buttons**: Resting `Round` (`FULL`) or `Square` morphs to
  the size's pressed corner radius (`8dp` for XS/S, `12dp` for M, `16dp` for
  L/XL) on pointer press or keyboard `Enter`/`Space` hold, then rebounds on
  release. Toggle buttons switch between `Round` (unselected) and `Square`
  (selected).
- **Segmented Buttons, Button Groups & Split Buttons**: Connected inner corners
  morph toward `FULL` on selection and tighten to the pressed corner on press.
- **Expressive List Rows & Menu Choice Rows**: Selected rows morph from default
  corners (`4dp`/`8dp`) toward rounded pill or `LARGE` (`16dp`) containers.

### CSS equivalents (`tokens.css` / `surface-material-tokens`)

`MotionScheme::to_css_spatial_transition(speed)` and
`MotionScheme::to_css_effects_transition(speed)` generate the CSS custom
properties emitted in `tokens.css` from the same token definitions:

| Custom Property | Default (`expressive`) | Opt-in (`[data-sm-motion="standard"]`) |
| --- | --- | --- |
| `--sm-motion-spatial-fast` | `150ms cubic-bezier(0.38, 1.21, 0.22, 1.00)` | `150ms cubic-bezier(0.27, 1.06, 0.18, 1.00)` |
| `--sm-motion-spatial-default` | `300ms cubic-bezier(0.38, 1.12, 0.22, 1.00)` | `250ms cubic-bezier(0.27, 1.04, 0.18, 1.00)` |
| `--sm-motion-spatial-slow` | `450ms cubic-bezier(0.38, 1.08, 0.22, 1.00)` | `350ms cubic-bezier(0.27, 1.02, 0.18, 1.00)` |
| `--sm-motion-effects-fast` | `100ms cubic-bezier(0.31, 0.94, 0.34, 1.00)` | `100ms cubic-bezier(0.31, 0.94, 0.34, 1.00)` |
| `--sm-motion-effects-default` | `200ms cubic-bezier(0.34, 0.80, 0.34, 1.00)` | `200ms cubic-bezier(0.34, 0.80, 0.34, 1.00)` |
| `--sm-motion-effects-slow` | `300ms cubic-bezier(0.34, 0.88, 0.34, 1.00)` | `300ms cubic-bezier(0.34, 0.88, 0.34, 1.00)` |

### Reduced-Motion accessibility fallback

- **Web**: `@media (prefers-reduced-motion: reduce)` overrides all
  `--sm-motion-spatial-*` tokens to `0ms linear`, disables corner-morph overshoot,
  scale transforms, and slide translations, and clamps `--sm-motion-effects-*`
  to `0ms` or opacity-only cross-fades (`<= 100ms linear`): component
  transitions keep only `opacity` at `100ms linear`. Expressive loading
  indicators stop morph-spinning and present a calm opacity pulse or static
  indicator.
- **Canvas**: When OS Reduce Motion (macOS AppKit Reduce Motion, browser
  `prefers-reduced-motion`, or `SURFACE_REDUCED_MOTION=1`) is active, spring
  integrators settle directly to target endpoints with zero overshoot and zero
  press-ripple growth; geometric transitions resolve immediately.

---

## Pillar 2: Two-Tier MD3 Density Scale & `TargetMode::Auto`

Material Design 3 scales vertical and control density in **`-4dp` increments**
per step so high-density desktop tools (settings dialogs, data tables, context
menus, toolbars) fit comfortably without breaking touch ergonomics.

### Density enum (`surface-material-tokens::density::Density`)

| Variant | Step | Offset (`offset_px()`) | HTML Attribute | Primary Use Case |
| --- | ---: | ---: | --- | --- |
| `Density::Standard` (default) | `0` | `0.0 dp` | `data-sm-density="0"` (or unset) | Default Material 3 layout, touch-first & balanced web pages |
| `Density::Comfortable` | `-1` | `-4.0 dp` | `data-sm-density="-1"` | Content-rich web dashboards and moderate desktop panels |
| `Density::Compact` | `-2` | `-8.0 dp` | `data-sm-density="-2"` | Desktop apps, developer tools (e.g. Hangar settings & menus) |
| `Density::Dense` | `-3` | `-12.0 dp` | `data-sm-density="-3"` | High-density data grids, inspector toolbars, dense tables |

### Clamping formula

For any component with base visual height `H_base` and minimum safe visual
height `H_min`:

```text
H_visual = max(H_base + density.offset_px(), H_min)
```

In CSS (`tokens.css` / `base.css`):

```css
:root { --sm-density-step: 0px; }
[data-sm-density="0"]  { --sm-density-step: 0px; }
[data-sm-density="-1"] { --sm-density-step: -4px; }
[data-sm-density="-2"] { --sm-density-step: -8px; }
[data-sm-density="-3"] { --sm-density-step: -12px; }
/* Per-component formula: min-height: max(calc(var(--sm-<comp>-base-height) + var(--sm-density-step)), var(--sm-<comp>-min-height)); */
```

Text line heights and icon glyph sizes are never squashed below legibility
thresholds; vertical padding absorbs the density reduction down to `H_min`.

Families whose row in the table below is not linear (`table` row and header,
`toolbars`, `banner`, small `app-bars`, `navigation-rail` and
`navigation-drawer` items) define their curve once as a `DensityCurve` in
`surface-material-tokens`. Canvas reads it with `Density::resolve`, and
`tokens.css` emits it as `--sm-<family>-density-height` on `:root` and on each
`[data-sm-density]` selector.

### Two-tier cascade (container + per-component override)

1. **Container / Theme tier**:
   - **Canvas**: `Theme::with_density(Density)` sets the default density for all
     components built from that theme.
   - **HTML**: Setting `data-sm-density="0|-1|-2|-3"` on `<html>`, `<body>`, a
     `<dialog>`, a `<section>`, or any wrapper sets `--sm-density-step` for all
     descendants via standard CSS inheritance.
2. **Per-component tier**:
   - **Canvas**: `BannerOptions`, `SelectOptions`, `DataTableOptions` and
     `MenuAtOptions` expose `density: Option<Density>`. `None` inherits
     `theme.density`; `Some(d)` overrides only that control. Any other
     component takes a per-control density from the (`Copy`) theme it is built
     with: `theme.with_density(d).button(..)`.
   - **HTML**: Component option structs expose `.density(Density)` which emits
     `data-sm-density="0|-1|-2|-3"` on that component's root element, overriding
     any ancestor container density.

### Hit-target routing (`TargetMode::Auto`)

| Mode | Canvas (`Theme::with_target_mode`) | HTML / CSS Media Query | Hit Box Rule |
| --- | --- | --- | --- |
| **`TargetMode::Auto`** (default) | Follows `Theme::with_coarse_pointer(bool)` (`hit_target_size_for` takes it directly); without it, `Density::Standard` counts as touch-first and denser scales as fine pointer | `@media (pointer: fine)` vs `@media (pointer: coarse)` | **Fine pointer**: hit box matches compact `H_visual` (`28–36dp`) so adjacent toolbar/table/settings controls never overlap or mis-hit. **Coarse pointer**: transparent hit-target expansion (`::before` / invisible padding layer) enforces a minimum `48 × 48 dp` accessible touch target while preserving `H_visual`. |
| **`TargetMode::Pointer`** | Always uses compact `H_visual` hit box | `[data-sm-target="pointer"]` | Compact hit box matching visual bounds regardless of input pointer. |
| **`TargetMode::Touch`** | Always expands hit box to `>= 48 × 48 dp` | `[data-sm-target="touch"]`; `@media (pointer: none)` also keeps `48 dp` | Enforces `48 × 48 dp` hit target even on desktop fine pointers. |

### 40-family visual height & minimum clamp table

All heights are in logical `dp` (`px` in CSS). Families marked "Layout/Overlay"
scale internal padding, header, or row metrics rather than a single outer height.

| # | Category | Family ID | Base (`0`) | `-1` | `-2` | `-3` | Min Clamp (`H_min`) | Notes |
| ---: | --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | Actions | `buttons` | 40 (S) | 36 | 32 | 28 | 28 | XS base 32→28 clamp; M/L/XL subtract step (min 44/84/124) |
| 2 | Actions | `icon-buttons` | 40 (S) | 36 | 32 | 28 | 28 | Visual container square/round; coarse pointer expands hit box to 48 |
| 3 | Actions | `segmented-buttons` | 40 | 36 | 32 | 28 | 28 | Shared height across all segments; 18dp check/icon preserved |
| 4 | Actions | `button-groups` | 40 (S) | 36 | 32 | 28 | 28 | Matches `buttons` scale for each size tier |
| 5 | Actions | `split-button` | 40 (S) | 36 | 32 | 28 | 28 | Leading action and trailing menu button share clamped height |
| 6 | Actions | `floating-action-button` | 56 (Std) | 52 | 48 | 48 | 48 | Small FAB base 40→min 36; Large FAB base 96→min 84 |
| 7 | Actions | `extended-fab` | 56 | 52 | 48 | 44 | 44 | Horizontal padding shrinks 2dp per step (min 12dp) |
| 8 | Actions | `fab-menu` | 56 (item) | 52 | 48 | 44 | 44 | Applies to menu action pills; toggle FAB follows FAB clamp |
| 9 | Selection | `text-fields` | 56 | 52 | 48 | 40 | 40 | Single-line face height; multiline min row height scales to 40 |
| 10 | Selection | `checkbox` | 40 (row) | 36 | 32 | 28 | 28 | 18×18dp box fixed; visual row/state halo clamps at 28 (48 touch) |
| 11 | Selection | `radio-button` | 40 (row) | 36 | 32 | 28 | 28 | 20×20dp ring fixed; visual row/state halo clamps at 28 (48 touch) |
| 12 | Selection | `switch` | 40 (row) | 36 | 32 | 28 | 28 | 52×32dp track fixed; row height clamps at 32 (48 touch) |
| 13 | Selection | `select` | 56 | 52 | 48 | 40 | 40 | Exposed dropdown face matches `text-fields`; popup items follow `menus` |
| 14 | Selection | `sliders` | 44 | 40 | 36 | 32 | 32 | Handle height scales down to 32; track thickness stays token-defined |
| 15 | Selection | `chips` | 32 | 32 | 28 | 28 | 28 | Compact pill; 18dp icon preserved; coarse pointer expands target to 48 |
| 16 | Selection | `scroll-fields` | 56 (row) | 52 | 48 | 40 | 40 | Center snap row height; wheel viewport scales proportionally |
| 17 | Menus/Search | `menus` | 48 (item) | 44 | 40 | 32 | 32 | Menu item row height; container vertical padding shrinks 8→4dp |
| 18 | Menus/Search | `search` | 56 (bar) | 52 | 48 | 40 | 40 | Search bar pill height; suggestion rows follow `lists` (`56→36`) |
| 19 | Containment | `cards` | 16 (pad) | 14 | 12 | 10 | 10 (pad) | Layout container: scales content padding (`16→10dp`) and gap (`8→4dp`) |
| 20 | Containment | `dialogs` | 24 (pad) | 20 | 18 | 16 | 16 (pad) | Layout overlay: scales surface padding (`24→16dp`) and action gap |
| 21 | Containment | `bottom-sheets` | 24 (pad) | 20 | 16 | 16 | 16 (pad) | Handle bar stays 48dp drag strip on touch, 32dp on fine pointer |
| 22 | Containment | `side-sheets` | 24 (pad) | 20 | 16 | 16 | 16 (pad) | Header height scales `64→48dp` (min 48) |
| 23 | Containment | `carousel` | 8 (gap) | 8 | 6 | 4 | 4 (gap) | Container layout: item aspect preserved; inter-item gap scales |
| 24 | Containment | `divider` | 1 (line) | 1 | 1 | 1 | 1 (line) | Hairline (1dp) and Heavy (8dp) thicknesses are density-invariant |
| 25 | Containment | `lists` | 56 (1-line) | 52 | 44 | 36 | 36 | 2-line base 72→min 52; 3-line base 88→min 64 |
| 26 | Containment | `tooltips` | 24 (plain) | 24 | 24 | 24 | 24 | Plain tooltip 24dp min height; Rich tooltip padding `16→12dp` |
| 27 | Navigation | `app-bars` | 64 (small) | 60 | 56 | 48 | 48 | Medium 112→96 min; Large 152→128 min |
| 28 | Navigation | `navigation-bar` | 80 | 72 | 64 | 56 | 56 | Horizontal flexible bar base 64→min 48 |
| 29 | Navigation | `navigation-rail` | 56 (item) | 52 | 48 | 40 | 40 | Rail width 80dp (collapsed) stays constant; item vertical pitch clamps |
| 30 | Navigation | `navigation-drawer` | 56 (item) | 52 | 44 | 36 | 36 | Active pill height follows item height (`56→36dp`) |
| 31 | Navigation | `tabs` | 48 | 44 | 40 | 36 | 36 | Tab with icon+label base 64→min 52 |
| 32 | Navigation | `toolbars` | 64 (docked) | 56 | 48 | 40 | 40 | Floating toolbar base 64→min 40; embedded buttons follow `icon-buttons` |
| 33 | Comm/Data | `badges` | 16 (label) | 16 | 16 | 16 | 16 | Dot (6dp) and label badge (16dp) are density-invariant |
| 34 | Comm/Data | `banner` | 52 | 48 | 44 | 36 | 36 | Compact single-line banner clamps to 36dp; multiline grows naturally |
| 35 | Comm/Data | `snackbar` | 48 | 44 | 40 | 36 | 36 | Two-line snackbar base 68→min 56 |
| 36 | Comm/Data | `progress-indicators` | 4 (track) | 4 | 4 | 4 | 4 | Linear track 4dp, Circular diameter 48→32dp at `-3` |
| 37 | Comm/Data | `loading-indicator` | 48 | 44 | 40 | 32 | 32 | Contained indicator scales 48→32dp while preserving 7-shape silhouette |
| 38 | Comm/Data | `table` | 52 (row) | 48 | 40 | 36 | 36 | Header row `56 / 52 / 44 / 36dp`; horizontal cell padding `16→10dp` |
| 39 | Pickers | `date-pickers` | 40 (cell) | 36 | 32 | 32 | 32 | Calendar day cell clamps at 32×32dp (48×48dp touch target on coarse) |
| 40 | Pickers | `time-pickers` | 56 (input) | 52 | 48 | 40 | 40 | Input hour/minute fields clamp at 40dp; clock dial diameter 256→224dp |

---

## Pillar 3: Interaction State Layers & Strict `:focus-visible`

All interactive controls share the exact state-layer opacities defined in
`surface-material-tokens::components::state`:

| State | Opacity | Canvas Alpha (`0..255`) | CSS Formula / Media Guard | Notes |
| --- | ---: | ---: | --- | --- |
| **Hover** | `8%` (`0.08`) | `20` | `@media (hover: hover)` + `:hover` | Gated by `@media (hover: hover)` on Web so touch taps never leave sticky hover paint |
| **Focus** | `10%` (`0.10`) | `26` | `:focus-visible` only | Paired with the 3px focus ring; never triggered by mouse click alone |
| **Pressed** | `10%` (`0.10`) | `26` | `:active` / `.sm-*--pressing` | Paired with Expressive corner shape morph (Pillar 1) and Canvas ripple |
| **Dragged** | `16%` (`0.16`) | `41` | `.sm-*--dragging` / Canvas drag state | Elevated cards, reorderable list rows, slider thumbs, sheet drag handles |
| **Disabled (content)** | `38%` (`0.38`) | `97` | `color-mix(in srgb, var(--md-sys-color-on-surface) 38%, transparent)` | Text, icons, borders of disabled controls |
| **Disabled (container)** | `12%` (`0.12`) | `31` | `color-mix(in srgb, var(--md-sys-color-on-surface) 12%, transparent)` | Filled disabled surfaces (Expressive buttons use `10%` / alpha `26` per MD3 Expressive) |

### Strict `:focus-visible` separation

- **Geometry & color**: `3px` width (`FOCUS_RING_WIDTH`), `2px` outward gap
  (`FOCUS_RING_GAP`), colored with `--md-sys-color-secondary` (or `primary` on
  legacy Canvas buttons where explicitly documented; Forced Colors uses
  `Highlight` / `CanvasText`).
- **Keyboard-only visibility**:
  - **Web**: Focus rings are bound exclusively to `:focus-visible` (never plain
    `:focus` for pointer-clickable buttons, segments, tabs, chips, or menu
    items). Clicking a button with a mouse triggers only Pressed (`10%`) +
    corner morph and leaves **no sticky focus ring** after pointer release.
  - **Canvas**: Focus-ring painting checks one flag on the live DOM,
    `keyboard_focus_visible` (`Dom::set_keyboard_focus_visible` in
    `crates/surface/src/microdom.rs`; `surface-app` sets it). There is no
    `FocusModality` type. A pointer press clears the flag, so non-text controls
    paint no persistent focus ring after release. `Tab`, arrow keys and
    assistive focus set it again and the ring shows at once. Text inputs (`TextField`, `Search`, `ScrollField` edit
    mode) always show their active focus indicator on pointer click because
    keyboard typing immediately follows.

---

## Pillar 4: WAI-ARIA APG Keyboard Navigation & Roving `tabindex`

Composite widgets expose **one `Tab` stop** for the entire group using **Roving
`tabindex`**: the active/focused item has `tabindex="0"` and all other items
have `tabindex="-1"`. `Tab` and `Shift+Tab` enter and leave the group in one
step. Directional keys move within the group, skip disabled items (except where
WAI-ARIA APG specifies discoverable disabled menu items), and mirror horizontal
arrows under `dir="rtl"`.

| Widget | ARIA Role Structure | `Tab` Entry Target | Directional Keys | `Home` / `End` | Activation & Selection | Special Keys |
| --- | --- | --- | --- | --- | --- | --- |
| **Tabs** | `tablist` > `tab` + `tabpanel` | Active selected tab (`aria-selected="true"`) | `ArrowLeft` / `ArrowRight` (wrap, RTL-aware) | First / last enabled tab | Click or `Enter`/`Space` activates (manual or auto) | `Tab` moves from active tab into `tabpanel` |
| **SegmentedButton** | `group` or `radiogroup` > `button` (`aria-pressed`) or `radio` (`aria-checked`) | Selected segment (or first enabled) | `ArrowLeft` / `ArrowRight` (wrap, RTL-aware) | First / last enabled segment | `Enter` / `Space` selects (single-select radios may select on arrow move) | Skips `disabled` segments |
| **ButtonGroup** | `group` > `button` | First enabled or last active button | `ArrowLeft` / `ArrowRight` (wrap, RTL-aware) | First / last enabled button | `Enter` / `Space` invokes or toggles `aria-pressed` | Skips `disabled` buttons |
| **ChipGroup** | `group` / `grid` > chip actions | First enabled or last focused chip | `ArrowLeft` / `ArrowRight` (and `Up`/`Down` in grid) | First / last chip | `Enter` / `Space` activates or toggles filter chip | `Backspace` / `Delete` triggers remove action on removable Input chips |
| **RadioGroup** | `radiogroup` > `radio` (`<input type="radio">`) | Checked radio (or first enabled) | `ArrowUp`/`ArrowDown` & `ArrowLeft`/`ArrowRight` (wrap) | — (native radio behavior) | Arrow keys move focus **and** check the radio | Skips `disabled` radios |
| **Menu** | `menu` > `menuitem` / `menuitemradio` / `menuitemcheckbox` | First enabled item (`ArrowDown` from trigger) or last (`ArrowUp`) | `ArrowDown` / `ArrowUp` (wrap); `ArrowRight` opens submenu, `ArrowLeft` closes submenu (RTL mirrored) | First / last item | `Enter` / `Space` activates; single/command closes menu, multi-checkbox keeps open | **500ms Typeahead**, `Escape` closes & restores focus, `Tab` closes menu |
| **Toolbar** | `toolbar` > controls | Last focused control (or first enabled) | `ArrowLeft`/`ArrowRight` (horizontal) or `ArrowUp`/`ArrowDown` (vertical) | First / last enabled control | `Enter` / `Space` activates control | Embedded menu/split triggers follow Menu rules |
| **Carousel** | `region` (`aria-roledescription="carousel"`) > slides | Active/first focusable slide or nav control | `ArrowLeft` / `ArrowRight` scrolls & aligns next/prev item (RTL-aware) | First / last slide | `Enter` / `Space` activates interactive slide | `PageUp` / `PageDown` jumps one visible viewport |
| **List** | `list` / `listbox` > interactive rows or `option` | Active/selected row (or first enabled) | `ArrowDown` / `ArrowUp` (wrap optional; stays in list) | First / last enabled row | `Enter` / `Space` activates primary action or toggles selection | Expandable rows: `ArrowRight` expands, `ArrowLeft` collapses |
| **DataTable** | `table` / `grid` > `row` > `columnheader` / `gridcell` | Scroll region or active row/header control | `ArrowDown` / `ArrowUp` moves across selectable rows; `ArrowLeft` / `ArrowRight` across interactive cells in grid mode | `Home` / `End` (first/last cell or row) | `Space` toggles row selection; `Enter` activates sort header or cell link | Select-all checkbox syncs `checked` / `indeterminate` (`Mixed`) |
| **DatePicker** (2D grid) | `grid` > `row` > `gridcell` (day buttons) | Selected date (or today, or 1st of month) | `ArrowLeft`/`Right` (`±1 day`), `ArrowUp`/`Down` (`±1 week`, 7 days) | `Home`/`End` (start/end of week) | `Enter` / `Space` selects date (or start/end of range) | `PageUp`/`PageDown` (`±1 month`), `Shift+PageUp`/`Down` (`±1 year`), `Escape` closes modal/docked panel & restores focus |
| **TimePicker** | `dialog` / `group` > hour/minute spinbuttons or dial | Active hour input/segment | `ArrowUp`/`ArrowDown` increments/decrements unit; `ArrowLeft`/`ArrowRight` switches Hour ↔ Minute ↔ AM/PM | `Home`/`End` min/max value | `Enter` confirms time; `Tab` moves between period & action buttons | Direct numeric typing advances Hour → Minute; `Escape` cancels & restores focus |

---

## Pillar 5: Overlays, Viewport Collision Flip, Typeahead & Focus Lifecycle

### Viewport collision flip & safe clamping

Anchored overlays (**Canvas**: `Theme::menu_at`, `Theme::command_menu`,
`Theme::select`, `Theme::plain_tooltip`, `Theme::rich_tooltip`,
`Theme::docked_date_picker`; **HTML**: `<surface-menu>`, `<surface-select>`,
`<surface-tooltip>`, `<surface-split-button>`, `<surface-fab-menu>`,
`<surface-date-picker>` docked) must never clip off-screen when opened near a
viewport edge:

1. **Anchor geometry**:
   - Trigger-anchored overlays use the trigger bounding `Rect`.
   - Point-anchored context menus (`Theme::menu_at(.., (x, y), ..)`) place the
     popup at the click point `(x, y)` with `place_menu_at_point`, inside the
     viewport the runtime reports to the view (`surface_app::view_viewport`)
     unless `MenuAtOptions::with_viewport` names a smaller region. The runtime
     rebuilds a view that read the viewport when the window is resized.
2. **Primary vertical flip (`Below ↔ Above`)**:
   - Preferred placement is below the anchor (`BottomStart` / `BottomEnd`).
   - If the popup overflows the bottom safe inset (`viewport.bottom - safe_inset`)
     and there is strictly more room above the anchor, flip to `Above`
     (`TopStart` / `TopEnd`).
3. **Secondary horizontal flip (`Trailing ↔ Leading` / `Start ↔ End`)**:
   - Preferred alignment follows the logical start edge (`Start` in LTR,
     mirrored in RTL).
   - If the popup overflows the trailing viewport edge and fits better on the
     leading side, flip `Start ↔ End` (`data-sm-placement` updated on Web).
4. **Safe viewport inset clamp & internal scroll**:
   - After flipping, clamp `x` and `y` within `[safe_inset, viewport - safe_inset]`
     (default `safe_inset = 8dp`).
   - If content height still exceeds available viewport height, constrain
     `max-height` to the available band and enable vertical scrolling inside the
     popup panel.

### 500ms Menu & Select typeahead buffer

When a `Menu` or exposed `Select` popup is open:

- Typing any printable character (without `Ctrl` / `Meta` / `Alt`) appends the
  lowercased character to an ephemeral typeahead buffer and resets a **500 ms**
  inactivity timer.
- Focus immediately moves to the first enabled item whose visible label starts
  with the buffer. A single character searches forward cyclically from the item
  after the focused one (WAI-ARIA APG); a longer prefix keeps the focused item
  when it still matches. Repeating the same single letter cycles through items
  starting with that letter.
- After 500 ms without keystrokes the buffer clears. Web clears it when the
  menu closes. Canvas keeps the buffer per menu ID (or in a caller-owned
  `SharedMenuTypeahead`), so it survives the rebuild that each typeahead focus
  message causes, and times it with the host clock (`Runtime::set_time`), never
  `std::time::Instant::now`, which panics on `wasm32-unknown-unknown`.
- Canvas builders with typeahead: `command_menu_with_typeahead`,
  `command_menu_at_with_typeahead`, `select_with_typeahead` (each with a
  `*_state` variant), and `menu_at` / `menu_at_with_options` for item views
  whose root is a `MenuItem` with a stable ID.
- Pressing `Space` while the buffer is active continues matching multi-word
  labels instead of immediately activating the item; pressing `Space` with an
  empty buffer activates the focused item.

### Modal focus trap & mandatory focus restoration

- **Modal overlays** (`Dialog`, Modal `NavigationDrawer`, Modal `BottomSheet`,
  Modal `SideSheet`, Full-Screen `SearchView`, Modal `DatePicker` / `TimePicker`):
  - Opening traps keyboard focus inside the modal surface (`<dialog>.showModal()`
    on Web; modal focus scope in Canvas) so background controls cannot receive
    focus or pointer activation.
  - Initial focus moves to the designated primary focus target (e.g. first
    interactive input, active date cell, or close button).
- **Focus restoration**:
  - Closing **any** overlay (modal or anchored popup) via `Escape`, scrim /
    outside click, dismiss button, or selecting a command **must restore focus
    to the invoking trigger element** (or explicit `restore_focus_to` fallback ID
    when the trigger was removed from the tree).
  - Exception: pressing `Tab` inside a non-modal anchored menu closes the menu
    and lets focus advance naturally to the next/previous control in document
    order.

### Escape layer isolation

Overlays maintain an active-layer discipline so inner popups never accidentally
dismiss their parent modal:

- When a `Tooltip`, `Menu`, `Select`, or `Combobox` suggestion list is open
  inside a `Dialog`, `BottomSheet`, `SideSheet`, or Modal `NavigationDrawer`:
  - Pressing `Escape` **once** closes **only the innermost open overlay**, calls
    `event.stopPropagation()` / `event.preventDefault()` (Web) or consumes the
    key event in the inner layer (Canvas), and restores focus to the inner
    trigger inside the parent modal.
  - Pressing `Escape` a **second time** (when no inner overlay is open) closes
    the parent `Dialog` / `Sheet` / `Drawer` and restores focus to its opener.
- On Web only an open inner overlay that contains the focused element blocks
  the outer layer, and the outer layer also skips an Escape whose
  `defaultPrevented` is set. `<surface-search>` and the docked
  `<surface-date-picker>` close when focus leaves them, so no stale open state
  is left behind. A visible tooltip takes the first Escape in the capture
  phase. A `cancel` close request (no key) on a modal sends Escape to the
  focused inner overlay first.

---

## Pillar 6: Progressive Enhancement & Strict CSP Safety (HTML Track)

All 40 HTML families in `surface-material-html` follow strict progressive
enhancement and Content Security Policy rules:

1. **Zero-JS semantic HTML fallback**:
   - Every control emits standard semantic Light-DOM elements (`<button>`, `<a>`,
     `<input>`, `<select>`, `<dialog>`, `<details>`, `<nav>`, `<table>`,
     `<progress>`, `<hr>`).
   - Without JavaScript, links navigate, submit buttons and forms validate and
     submit, radios/checkboxes/switches/selects/ranges work natively, and
     server-rendered `open(true)` dialogs, drawers, sheets, menus, and tabs
     display and remain usable.
   - Custom element wrappers (`<surface-*>`) live in the Light DOM with **zero
     Shadow DOM** so native `<label for>`, form participation, and
     `@layer surface-material` CSS always work.
2. **Strict CSP compliance (`surface-elements.js` & HTML builders)**:
   - Zero `eval()`, zero `new Function()`, zero `setTimeout(string)`.
   - Zero dynamic HTML string injection (`innerHTML`, `outerHTML`,
     `insertAdjacentHTML`, `document.write`).
   - Zero inline `<script>`, zero inline `<style>`, and zero `style="..."`
     attributes emitted by components or written by `surface-elements.js`.
   - All runtime visual and placement updates happen strictly through CSS
     classes (`.sm-*`), semantic ARIA attributes, and `data-sm-*` attributes
     (e.g., `data-sm-placement`, `data-sm-density`, `data-sm-motion`,
     `data-sm-open`).
   - All event listeners attach through an `AbortController` created in
     `connectedCallback()` and aborted in `disconnectedCallback()` to guarantee
     leak-free lifecycle cleanup.

---

## Cross-references

- [Material components (Canvas)](material.md)
- [Material components for HTML pages](material-web.md)
- [Light-DOM Web Components (`surface-elements.js`)](material-web/web-components.md)
- [Context menu (Canvas)](context-menu.md)
- [Expressive UX & Density Stitch boards](stitch-md3/expressive-ux-density.md)
- [Roadmap](roadmap.md)

# HTML Progress & Loading Indicators

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md), and [HTML Feedback](feedback.md) first.

This specification covers the two progress/loading families for
`surface-material-html` (`crates/surface-material-html/src/progress.rs`),
completing all 6/6 Communication & Data families:

- `progress_indicator` (Linear and Circular, determinate and indeterminate, Flat and Wavy)
- `loading_indicator` (M3 Expressive morphing shape loader, Default and Contained)

Both components are pure semantic HTML + `@layer surface-material` CSS and
require no JavaScript.

---

## Progress Indicator (`progress_indicator`)

- Builder: `progress_indicator<H: Host>(options: ProgressIndicatorOptions<'_>) -> Option<Node<H>>`
- `ProgressKind`: `Linear` (default) or `Circular`
- `ProgressShape`: `Flat` (default) or `Wavy` (M3 Expressive wavy track)

### `ProgressIndicatorOptions<'a>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` describing the operation |
| `kind` | `Linear` | `.sm-progress--linear` or `.sm-progress--circular` |
| `shape` | `Flat` | `.sm-progress--flat` or `.sm-progress--wavy` |
| `value` | `None` | `None` = indeterminate; `Some(v)` in `0.0..=1.0` = determinate (non-finite or out-of-range returns `None`) |
| `value_text` | `None` | Optional `aria-valuetext` (e.g. `"3 of 5 files"`) |
| `density` | `None` | Optional `data-sm-density` (Linear track stays 4dp; Circular scales 48→32dp at `-3`) |
| `data_attrs` | `[]` | Validated `data-*` on root element |

### HTML structure

Linear progress uses native `<progress>` (or `role="progressbar"` with
`aria-valuemin="0"`, `aria-valuemax="100"`, and `aria-valuenow` when
determinate; `aria-valuenow` is omitted when indeterminate):

```html
<!-- Linear determinate -->
<div id="upload-progress" class="sm-progress sm-progress--linear sm-progress--flat"
     role="progressbar" aria-label="Uploading archive"
     aria-valuemin="0" aria-valuemax="100" aria-valuenow="65">
  <progress class="sm-progress__native" max="100" value="65">65%</progress>
  <span class="sm-progress__track" aria-hidden="true"></span>
</div>

<!-- Circular indeterminate -->
<div id="sync-progress" class="sm-progress sm-progress--circular sm-progress--indeterminate"
     role="progressbar" aria-label="Syncing workspace">
  <svg class="sm-progress__svg" viewBox="0 0 48 48" aria-hidden="true" focusable="false">
    <circle class="sm-progress__track-circle" cx="24" cy="24" r="20"/>
    <circle class="sm-progress__indicator-circle" cx="24" cy="24" r="20"/>
  </svg>
</div>
```

### Wavy shape (issue #446)

`ProgressShape::Wavy` draws a wave in HTML. It matches the Canvas wavy
indicator: 10 dp high, 4 dp stroke, round caps.

- Linear: `.sm-progress--wavy.sm-progress--linear` is 10 dp high. A CSS mask of
  gradient arcs (no `url()` and no data URI, so it is CSP-safe) cuts the track
  and the fill into a wave. Determinate and indeterminate both show the wave.
- Circular: the builder draws the track and the indicator as `<path>` elements
  with a sampled wave around the 20 dp radius. They keep `pathLength="100"`, so
  the same `stroke-dashoffset` rules apply.
- Motion: the wave scrolls along the bar while the indicator is
  indeterminate. Under `prefers-reduced-motion: reduce` the wave is static.

To stay strict CSP-safe (zero inline `style` attributes), determinate progress
uses native `<progress value="..." max="100">` for Linear indicators and
discrete quantized percentage classes/attributes (`data-sm-progress="0..100"`)
or SVG `stroke-dashoffset` attributes (`pathLength="100"`) for Circular
indicators.

---

## Expressive Loading Indicator (`loading_indicator`)

- Builder: `loading_indicator<H: Host>(options: LoadingIndicatorOptions<'_>) -> Option<Node<H>>`
- `LoadingIndicatorKind`: `Default` (uncontained primary glyph) or `Contained` (primary-container circular surface)

### `LoadingIndicatorOptions<'a>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `label` | Required | Valid ID; non-blank `aria-label` (e.g. `"Loading results"`) |
| `kind` | `Default` | `.sm-loading--default` or `.sm-loading--contained` |
| `density` | `None` | Optional `data-sm-density` (diameter scales 48→32dp at `-3`) |
| `data_attrs` | `[]` | Validated `data-*` on root element |

### HTML structure

```html
<div id="fetch-loader" class="sm-loading sm-loading--contained"
     role="progressbar" aria-label="Loading results" aria-busy="true">
  <svg class="sm-loading__svg" viewBox="0 0 48 48" aria-hidden="true" focusable="false">
    <path class="sm-loading__shape" d="..."/>
  </svg>
</div>
```

### Motion & reduced-motion fallback

- Default Expressive motion animates the M3 Expressive multi-shape sequence
  (7-shape CSS `@keyframes` morph + clockwise rotation) using
  `--sm-motion-spatial-default`.
- Under `@media (prefers-reduced-motion: reduce)` or
  `[data-sm-motion="standard"]` reduced mode, rotation and shape morphing halt
  immediately and fall back to a calm low-frequency opacity pulse (or static
  shape with `aria-busy="true"`), complying with Pillar 1 of the
  [MD3 UX Contract](../md3-ux-contract.md).
- Under `@media (forced-colors: active)`, tracks use `CanvasText` / `GrayText`
  and active indicators use `Highlight`.

## CSS & CSP

- CSS file: `progress.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero JavaScript required, zero inline styles, zero Shadow DOM.

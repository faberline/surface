# Material components for HTML pages

Status: HTML builders exist for all 40 Material 3 (M3 Expressive default) families. The per-track status of each family is in [`material-coverage.json`](material-coverage.json) (`tracks.html`). That track is `partial` for every family: structural tests are in the repo, and Chromium end-to-end runs are in the `weave` repo and are not pinned here. Safari, Firefox, a real screen reader and live system contrast did not run.
Date: 2026-12-16

Surface has Material components that paint on a canvas. This document
designs the same components as normal HTML. It covers the shared design.
Shared interactive UX rules (M3 Expressive motion, Density `0..-3`,
`TargetMode::Auto`, state layers, roving `tabindex`, viewport collision flip,
typeahead, Escape isolation, and CSP safety) are defined in the
[MD3 UX Contract](md3-ux-contract.md).

Each component group has its own spec (40 MD3 families total):

- [MD3 UI & UX Contract (Canvas + HTML)](md3-ux-contract.md)
- [Light-DOM Web Components (`surface-elements.js`)](material-web/web-components.md)
- [Button](material-web/button.md)
- [Actions Extended (Icon Button, Segmented Button, Button Group, Split Button, FAB, Extended FAB, FAB Menu)](material-web/actions-extended.md)
- [Text field](material-web/text-field.md)
- [Inputs Extended (Slider, Scroll Field, Search)](material-web/inputs-extended.md)
- [Card](material-web/card.md)
- [Checkbox](material-web/checkbox.md)
- [Selection (Switch, Radio, Select)](material-web/selection.md)
- [Dialog](material-web/dialog.md)
- [Menu](material-web/menu.md)
- [Containment Extended (Bottom Sheet, Side Sheet, Carousel, Divider, List, Tooltip)](material-web/containment-extended.md)
- [Tabs](material-web/tabs.md)
- [Table](material-web/table.md)
- [Navigation (Top App Bar, Rail, Drawer, App Scaffold)](material-web/navigation.md)
- [Navigation Extended (Navigation Bar, Toolbar)](material-web/navigation-extended.md)
- [Feedback (Chip, Badge, Snackbar, Banner)](material-web/feedback.md)
- [Progress & Loading Indicators](material-web/progress.md)
- [Pickers (Date Picker, Date Range Picker, Docked Date Picker, Time Picker)](material-web/pickers.md)
- [Acceptance page for the first batch](material-web/acceptance-page.md)
- [Stitch visual boards (Material Web Kit)](stitch-md3/material-web-kit.md)

Facts about Surface come from `main` at `bcf0b1fc`. Facts about Weave come
from its `feat/forms` branch at `194670d`.

## Summary

| Question | Proposal |
| --- | --- |
| Where does the code live? | A new crate, `surface-material-html` |
| How are Material values shared? | A new plain-data crate, `surface-material-tokens` |
| What does a component return? | A tree of nodes, not an HTML string |
| How is it styled? | Static CSS files in one cascade layer, themed by custom properties |
| Does it need JavaScript? | No. Links, submit buttons and fields are native elements |
| How does Weave use it? | Through `weave-surface`, a crate in the Weave repository |

## Goals

- The same Material look and the same names as the canvas components.
- Pages that work from server HTML alone, with JavaScript off.
- Use without Weave. A Rust program can write a page with Surface only.
- Use with Weave, with no Weave dependency in Surface.
- One source for each Material number and color.

## Non-goals

- Sharing component code with the canvas components. They share values,
  names and rules.
- Pixel equality with the canvas. Browsers shape text with other fonts.
- A CSS parser in Surface. The rule in
  [decision 0001](decisions/0001-positioning.md) stays. This crate only
  writes CSS.
- A framework. State, routing and reactivity belong to the caller.
- Custom elements, dialogs and menus in the first batch.

Decision 0001, D-B, limits new features in the web host until D1 reports.
This work does not touch the web host or the canvas, so D-B does not cover
it. See [decisions](#decisions).

## Crates

```text
material-colors
      |
surface-material-tokens        plain numbers and colors
      |              |
surface-material     surface-material-html      nodes, HTML writer, CSS
(canvas)                   |
                     weave-surface              in the Weave repository
                           |
                         weave-view
```

`surface-material-html` depends on `surface-material-tokens` and nothing
else in this repository. Both crates must build for native targets and for
`wasm32-unknown-unknown`.

### What can be shared

The token modules of `surface-material` do not use `surface-app`. They do
use types from `surface`, which brings in Taffy and serde.

| Module | Types it uses | Can be shared as |
| --- | --- | --- |
| `tokens.rs` | `surface::Color` | RGBA bytes for each role |
| `typography.rs` | `TextStyle`, `FontFamily` | Size, line height, spacing, weight |
| `shape.rs` | `Corners` | Corner radius numbers |
| `elevation.rs` | `BoxShadow`, `Color` | Offset, blur, spread and alpha |
| `motion.rs` | `Transition`, `Easing`, `Node` | Durations, curves and spring numbers |
| `button.rs`, `card.rs`, text field files | `surface_app::View` | Only the private constants and color choices |
| `material_symbols/data.rs` | None for the path text | SVG path text for each symbol |

### Options

| Option | Good | Bad |
| --- | --- | --- |
| A. New token crate with plain data | No canvas code in a server build. One source. | One more crate. Some values exist twice until the canvas side reads them. |
| B. HTML crate depends on `surface-material` | No split | A server build compiles the canvas components, `surface-app` and Taffy. |
| C. Copy the values | Fast | The two sets will drift. |

Recommendation: A.

### Cost, and how the public API stays intact

`ColorScheme` is a public struct with public `surface::Color` fields and
its own methods. `typography::BODY_LARGE` and its siblings are public
`TextStyle` constants. `MaterialSymbol` has methods that return
`VectorIcon`. Rust does not allow such methods on a type from another
crate. So these types stay where they are.

Do the split in two steps:

1. Add the token crate. `surface-material` gets it as a dev-dependency.
   A test compares every shared value on both sides. No canvas code
   changes, apart from making private constants visible to that test.
2. Later, let `surface-material` read its values from the token crate and
   convert them. Public names and types do not change. This step is
   optional and can go one family at a time.

The symbol table moves as raw path text. The `MaterialSymbol` enum stays in
`surface-material`. The import script and `docs/provenance.json` then need
a new output path, so this is a change of its own.

## The node type

A component returns a tree. The caller decides how to write it.

```rust
/// The program that receives the tree.
pub trait Host {
    /// Content from the caller, for example the body of a card.
    type Slot;
    /// What runs on an event.
    type Handler;
}

pub enum Node<H: Host> {
    Element(Element<H>),
    Text(Cow<'static, str>),
    Slot(H::Slot),
}

pub struct Element<H: Host> {
    pub tag: &'static str,
    pub attributes: Vec<(Cow<'static, str>, Value)>,
    pub events: Vec<(Event, H::Handler)>,
    pub children: Vec<Node<H>>,
}

#[non_exhaustive]
pub enum Value {
    Text(Cow<'static, str>),
    Flag(bool),
}

#[non_exhaustive]
pub enum Event { Click, Input, Change }
```

This is a sketch. The issue for the crate fixes the final names.

- A tree is `Send` when the slot and handler types are `Send`. Weave needs
  this on the server.
- `Value` can grow. Weave will want an attribute that follows a signal.
- Text inside the tree is never escaped.

| Host | `Slot` | `Handler` |
| --- | --- | --- |
| `Plain`, in `surface-material-html` | `Vec<Node<Plain>>` | `Infallible`, which has no value |
| `WeaveHost`, in `weave-surface` | `weave_view::View` | A boxed closure that takes a Weave event |

With `Plain`, a caller cannot build a button whose only action is a
handler. That button would do nothing.

### Alternatives

| Option | Why not |
| --- | --- |
| Return an HTML string | Weave cannot attach events or place a `View` inside it. Escaping happens in two places. |
| Return `weave_view::View` | Surface would depend on Weave. |
| Write into a trait (`open`, `attribute`, `close`) | Saves memory, but tests and custom elements want a tree. The tree can feed such a trait later. |
| A node without type parameters, slots as numbered holes | The caller must match holes to content by hand. Mistakes show up at run time. |

## Events and state

- The browser owns hover, focus and press. CSS reads them.
- The browser owns the text in a field. The server gives the first value.
- The caller owns everything else: selected, error, disabled, checked.
- A component is a function of its options. It stores nothing.

A button gets one action:

| Action | HTML | Works without JavaScript |
| --- | --- | --- |
| `Submit { name, value }` | `<button type="submit">` | Yes |
| `Link(Href)` | `<a href>` | Yes |
| `Command(handler)` | `<button type="button">` | No |

A toggle can also be a submit button. The server changes the state and
sends the page again.

### Limits in Weave today

These were checked in the Weave code.

| Limit | Effect on Surface |
| --- | --- |
| An island empties its element and builds it again at start | Text typed before that is lost. Keep forms outside islands until v0.4. |
| A signal cannot remove an attribute | `disabled`, `required` and `checked` cannot follow a signal. |
| There are no reactive conditions | An error line cannot appear in an island. |
| `Event::target_value` reads only `<input>` | A `<textarea>` gives no value. |
| Islands create elements without the SVG namespace | An inline icon does not draw inside an island. Server HTML is fine. |
| The HTML writer does not add a newline after `<textarea>` | A value that starts with a line break loses it. |

`weave:console` confirmed the last three on 2026-12-12. It proposes one small
change in Weave for them and for attributes that follow a signal, before
stage 5. The user has not approved that change yet.

## Escaping and safety

| Risk | Who handles it |
| --- | --- |
| `<`, `&` and quotes in text | The writer, once. Components pass raw text. |
| Double escaping | `weave-surface` passes raw text to Weave. It never uses Surface's writer. |
| `javascript:` in a link | The `Href` type, before the component sees it |
| `on...` attributes | Components do not write them. Extra attributes from the caller are limited to `data-*`. |
| Raw HTML | There is no way to insert it in the first batch. |
| A line break at the start of a `<textarea>` | The writer adds one newline after the tag, as the [HTML Standard](https://html.spec.whatwg.org/multipage/syntax.html) requires |

Escaping does not stop a bad URL, and Weave does not check `href` values
in views. So link options take an `Href`, not a string:

- `Href::new(text)` accepts relative URLs and the schemes `http`, `https`,
  `mailto` and `tel`. It returns `None` for anything else.
- It removes tabs, line breaks and leading control characters before it
  reads the scheme, because browsers do so too.
- It does not decide if another site is safe. The caller does.

Components write no inline script, no `<style>` and no `style` attribute.
They work under Weave's policy and under a stricter one that also blocks
style attributes. Weave's policy is off until the app turns it on.

## CSS

### Files

| File | Content |
| --- | --- |
| `tokens.css` | System color (`light-dark()`), typography, shape, elevation, M3 Expressive/Standard motion (`--sm-motion-spatial-*`, `--sm-motion-effects-*`), and density scale (`--sm-density-step`, `[data-sm-density="0\|-1\|-2\|-3"]`) |
| `base.css` | Strict `:focus-visible` 3px ring, `@media (hover: hover)` state-layer guard, `@media (pointer: coarse)` 48px touch expansion vs `@media (pointer: fine)` compact hit box, custom element host layout, visually-hidden, `@media (prefers-reduced-motion: reduce)` zero-overshoot fallback |
| Core families (implemented) | `button.css`, `text-field.css`, `card.css`, `checkbox.css`, `selection.css`, `dialog.css`, `menu.css`, `tabs.css`, `table.css`, `navigation.css`, `feedback.css` |
| Extended families (Phase 3C) | `icon-button.css`, `segmented-button.css`, `button-group.css`, `split-button.css`, `fab.css`, `slider.css`, `scroll-field.css`, `search.css`, `sheet.css`, `carousel.css`, `divider.css`, `list.css`, `tooltip.css`, `nav-bar.css`, `toolbar.css`, `progress.css`, `date-picker.css`, `time-picker.css` |
| `surface-material.css` | All of the above, in order, inside `@layer surface-material` |

A component file needs `tokens.css` and `base.css`. It needs no other
component file. The crate holds each file as a string constant and lists
them in a table with name and content.

`cargo xtask` gets a command that writes `tokens.css` and the size tables
from the token crate. The files are committed. CI runs the command again
and fails if the result differs.

### Names

| Thing | Form | Example |
| --- | --- | --- |
| Class | `sm-` prefix, then block, part and variant | `sm-button`, `sm-button__icon`, `sm-button--filled` |
| System value | Google's token name | `--md-sys-color-primary` |
| Component value | `--sm-` prefix | `--sm-button-height` |
| Cascade layer | One name | `@layer surface-material` |

Google's own web library uses the `--md-sys-*` names. A page can then use
one theme for both. The cost is that two libraries on a page share values.
That is usually wanted.

Class names, `--md-sys-*` names and documented `--sm-*` names are public.
A rename is a breaking change.

### The layer rule

CSS outside a layer beats CSS inside one. So an app can override a
component without `!important`. It also means a general rule in the app,
such as `input { padding: 4px }`, changes Surface fields. The Weave todos
example has such a rule. An app should put its general styles in
a layer that comes first:

```css
@layer app-base, surface-material;
```

### Delivery

| Where | How |
| --- | --- |
| Without Weave | The program writes the constants to files or serves them |
| Weave before v0.5 | One linked file. `weave-surface` can offer a route that returns the constant, and the app adds it with `App::merge` |
| Weave from v0.5 | Only the files of the components on the page |

Weave has no way today for a dependency to supply static files. On
2026-12-12 `weave:console` confirmed that the route needs no change in
Weave, and gave these rules:

- The path is `/_surface/<name>.<hash>.css`, not below `/_weave/`.
- The route returns `text/css; charset=utf-8` and sets its own cache
  headers. Weave adds no `etag` to it.
- `weave-surface` exports the path or a `<link>` component. The app does
  not write the path by hand.
- The server code and the CSS text sit behind an `ssr` feature. The
  browser build does not contain them.

## Themes

`tokens.css` holds the default theme, made from the same seed as
`Theme::light()` and `Theme::dark()`: `#6750A4`.

The default scheme is the HCT tonal-spot scheme that
`material-color-utilities` generates from that seed. It is not the static
baseline table in Compose (`lightColorScheme()`: primary `#6750A4`, surface
`#FEF7FF`). The generated light values are primary `#65558F` and surface
`#FDF7FF`. The dark values are primary `#CFBDFE` and surface `#141218`.
Surface chose the generated scheme because the dynamic and seeded themes use
the same code, so a custom seed and the default agree on how roles derive.
`ColorScheme::light()` and `tokens.css` carry the same values, and a test
compares them. Issue #447.

- **Light and dark.** Each color uses `light-dark()`. `:root` sets
  `color-scheme: light dark`, so the page follows the system. A page or a
  section forces one with `color-scheme: light` or `dark`.
- **Own color.** A function in the HTML crate takes a seed and returns the
  CSS text for that theme. It uses the same HCT code as the canvas. The
  app serves it as a file or writes it in a `<style>` in the page head.
  Weave hashes a `<style>` that the server writes, so its policy allows it.
- **More contrast.** `prefers-contrast: more` selects the high-contrast
  scheme, the same as `from_seed_high_contrast`.
- **Forced colors.** Browsers replace colors and remove shadows in this
  mode. Each component spec names its system colors. Every container gets
  a visible edge, except Text buttons.
- **Reduced motion.** `prefers-reduced-motion: reduce` turns off all
  transitions. The canvas does the same.

Color values with alpha, such as disabled ink at 38%, use `color-mix()`.

### Browser support

Target: features that MDN lists as Baseline "widely available".

| Feature | MDN says | Use |
| --- | --- | --- |
| [`@layer`](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@layer) | March 2022 | Required |
| [`forced-colors`](https://developer.mozilla.org/en-US/docs/Web/CSS/@media/forced-colors) | September 2022 | Required |
| [`color-mix()`](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/color-mix) | May 2023 | Required |
| [`:has()`](https://developer.mozilla.org/en-US/docs/Web/CSS/:has) | December 2023 | Allowed, not needed yet |
| [`light-dark()`](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/light-dark) | May 2024 | Required |
| [`field-sizing`](https://developer.mozilla.org/en-US/docs/Web/CSS/field-sizing) | June 2026, new | Only as an extra |

A browser from before May 2024 loses the theme colors. Some edges and fills
are then missing. Forms and links still work.

## Units, motion, density and direction

- Font sizes and line heights use `rem`: 16 dp is 1 rem. The browser's
  text size setting then works. This replaces `text_scale`.
- Padding, borders and corners use `px`: 1 dp is 1 px.
- Heights are minimum heights clamped by the two-tier MD3 density scale
  (`data-sm-density="0|-1|-2|-3"` on any ancestor or individual component,
  `-4px` per step; see [MD3 UX Contract](md3-ux-contract.md#pillar-2-two-tier-md3-density-scale--targetmodeauto)).
  Text can still wrap and grow the component.
- Layout uses logical properties, so `dir="rtl"` on the page mirrors it.
  This replaces the `direction` option.
- Motion defaults to **M3 Expressive** (`--sm-motion-spatial-*` and
  `--sm-motion-effects-*`, generated from `surface-material-tokens::MotionScheme`),
  with opt-in `data-sm-motion="standard"`. Press and selection corner shape
  morphing runs in CSS; `@media (prefers-reduced-motion: reduce)` removes
  overshoot and geometric displacement.
- There is no JS radial ripple. The pressed state layer (`10%`) and Expressive
  corner morph provide press feedback without inline styles.

## Fonts and icons

- `--md-ref-typeface-plain` and `--md-ref-typeface-brand` hold the font
  lists. The default is `system-ui, sans-serif`. The brand font covers
  Display, Headline and Title Large, as in `TypeFamilies`.
- Surface ships no font for HTML pages. The canvas fonts are 3.6 MB per
  weight, even as subsets. System fonts cover Chinese text.
- The app can set another font. A font from another host needs a source in
  Weave's policy.
- Icons are inline `<svg>` with `fill="currentColor"`,
  `aria-hidden="true"` and `focusable="false"`. They use the path text of
  the 109 built-in symbols, or a path from the caller.
- The Material Symbols font is not used. It is large, and its icon names
  show as text until it loads.

## Accessibility

- Native elements come first. ARIA adds only what HTML lacks.
- Every control has a name. Options with a blank name or ID return `None`,
  as the canvas builders do.
- The focus ring is 3 px in Secondary with a 2 px gap. It shows **only** for
  `:focus-visible` (keyboard navigation, never sticky after pointer clicks)
  and is never removed.
- Hit targets follow `TargetMode::Auto` ([MD3 UX Contract](md3-ux-contract.md)):
  `@media (pointer: coarse)` expands compact controls to a 48×48 px accessible
  touch target via transparent hit areas; `@media (pointer: fine)` matches the
  compact visual height (`>= 28px`, above the
  [WCAG 2.2 minimum](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html)
  of 24 px) to prevent mis-hits in dense desktop bars and tables.
- Composite widgets implement WAI-ARIA APG roving `tabindex`, 500 ms menu
  typeahead, modal focus trapping, Escape layer isolation, and focus restoration.
- Text needs a contrast of 4.5:1. Focus rings and state marks need
  [3:1](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html).
  Tests compute both from the default theme in light and dark.
- Pages must work at 320 px width and 200% text.

## Shared with the canvas, and different

| Topic | Shared | Different in HTML |
| --- | --- | --- |
| Colors, type, shape, elevation | Same numbers from one crate | None |
| Option names | Same where the meaning is the same | `direction`, `text_scale`, `max_width` and `interaction` are gone |
| Sizes | Same minimum sizes | Width comes from the page layout |
| States | Same colors and opacities | CSS finds the state |
| Motion | Same durations and easing | No springs, no ripple |
| Text | Same size and weight | System fonts, so widths differ |
| Forms | Same error and disabled rules | `name`, `value`, `required` and native submit exist |
| Long field labels | Full text stays available | Not moved above the field automatically |

## Tests

| What | How |
| --- | --- |
| Shared values | `surface-material` compares its values with the token crate |
| Generated CSS | CI writes the files again and compares |
| HTML output | Each option set has an expected HTML string in the test |
| HTML rules | A test helper walks the tree. It rejects duplicate IDs, a `for` or `aria-describedby` without a target, and a control inside a button or link |
| Escaping | Text with `<`, `&`, quotes and a leading line break, in every text option |
| Bad URLs | A list of `javascript:` forms with case changes, tabs and control characters |
| Look | Chrome reads computed sizes, colors, corners and shadows and compares them with the tokens. Screenshots are for review, not a pixel gate |
| Canvas parity | The same states in the Gallery and on the HTML page. Compare container size and sampled colors. Skip text pixels |
| No JavaScript | Chrome with scripts turned off fills in the form and submits it |
| Accessibility | Read Chrome's accessibility tree: role, name, description and state |
| Display modes | Dark, more contrast, forced colors, reduced motion, right to left, 320 px, 200% text |

Emulated settings in Chrome do not prove a real system setting or the
speech of a screen reader. Report those as "did not run" until someone
runs them. Safari and Firefox need their own run before a 1.0.

## Custom elements (`surface-elements.js`)

`assets/js/surface-elements.js` ships strict CSP-safe, zero-dependency Light-DOM Custom Elements that progressively enhance the server-rendered semantic HTML without Shadow DOM (see [Web Components](material-web/web-components.md) for the complete registry):

- **Implemented core elements (10):** `<surface-button>`, `<surface-text-field>`, `<surface-card>`, `<surface-checkbox>`, `<surface-dialog>`, `<surface-menu>`, `<surface-tabs>`, `<surface-table>`, `<surface-drawer>`, `<surface-snackbar>`
- **Extended 40-family elements (15, Phase 3C):** `<surface-icon-button>`, `<surface-segmented-button>`, `<surface-button-group>`, `<surface-split-button>`, `<surface-fab-menu>`, `<surface-slider>`, `<surface-scroll-field>`, `<surface-search>`, `<surface-sheet>`, `<surface-carousel>`, `<surface-list>`, `<surface-tooltip>`, `<surface-toolbar>`, `<surface-date-picker>`, `<surface-time-picker>`
- **Pure native/CSS wrappers (no JS class needed):** `<surface-switch>`, `<surface-radio>`, `<surface-select>`, plus pure semantic builders (`divider`, `badge`, `banner`, `fab`, `extended_fab`, `top_app_bar`, `nav_bar`, `nav_rail`, `app_scaffold`, `progress_indicator`, `loading_indicator`)

Each custom element wraps the native semantic markup:

```html
<surface-button class="sm-button-host">
  <button class="sm-button sm-button--filled sm-button--small sm-button--round" type="submit">
    <span class="sm-button__label">Save</span>
  </button>
</surface-button>
```

The native control stays in the Light DOM. Forms, labels, and `@layer surface-material` CSS keep working with JavaScript off. When `surface-elements.js` loads, it upgrades interactive behaviors (roving `tabindex`, 500 ms menu typeahead, viewport boundary flip via `data-sm-placement`, modal focus trap, Escape layer isolation, and trigger focus restoration) with zero `eval`, zero `innerHTML`, and zero inline `style` writes.

A shadow root is not used. It would cut controls off from the page's CSS layer and native form participation.

## Versions

- Both crates use the workspace version. They are not part of
  `consumer_contract.rs`.
- The Rust options can gain fields, so they are `#[non_exhaustive]` and
  built with `new`. This differs from the canvas options.
- HTML structure inside a component can change in a minor version. Root
  classes, documented custom properties and form behavior cannot.
- CSS and HTML must come from the same version. The combined file starts
  with a comment that names it.
- `weave-surface` states which Surface version it supports.

## Stages

| Stage | Result | Status |
| --- | --- | --- |
| 0 | This design | Done on 2026-12-12 |
| 1 | `surface-material-tokens` (color, typography, shape, elevation, motion, 109 symbols, component metrics + canvas parity tests) | Implemented |
| 2 | `surface-material-html` core: `Host`/`Node`/`Element`, HTML renderer, `Href`, `IconSource`, `validate_tree`, `tokens.css`, `base.css`, `cargo xtask material-css` | Implemented |
| 3 | Batch 1: Button (Expressive & Baseline), Text field, Card | Implemented |
| 4 | Core 11-family HTML kit: Checkbox, Selection (`switch`, `radio`/`radio_group`, `select`), Dialog, Menu, Tabs, Table, Navigation (`top_app_bar`, `nav_rail`, `nav_drawer`, `app_scaffold`), Feedback (`chip`/`chip_group`, `badge`, `snackbar`, `banner`) + core Light-DOM Custom Elements (`surface-elements.js`) | Implemented |
| 4B | Full 40-family MD3 Expressive parity: Actions Extended, Inputs Extended, Containment Extended, Navigation Extended, Progress/Loading, Pickers + Density `0..-3`, Expressive motion tokens, `TargetMode::Auto`, and full UX Custom Elements | Builders and structural tests in the repo (`crates/surface-material-html/tests/extended_40_families.rs`); live browser evidence pending, see stage 6 |
| 5 | `weave-surface` (`html` + `desktop` features) and the [acceptance page](material-web/acceptance-page.md) | In Weave repository |
| 6 | Live browser checks (Chrome computed style, a11y tree, keyboard UX, typeahead, viewport flip, focus restoration, strict CSP, no-JS form submit, Safari/Firefox) | Pending browser verification |

### Issues to file after approval

No issue is open yet.

| Repository | Title | Stage |
| --- | --- | --- |
| surface | Add `surface-material-tokens` with parity tests | 1 |
| surface | Share the Material Symbols path text | 1 |
| surface | Add the node tree, HTML writer and `Href` | 2 |
| surface | Generate and check the Material CSS files | 2 |
| surface | HTML Button | 3 |
| surface | HTML Text field | 3 |
| surface | HTML Card | 3 |
| surface | Example page and Chrome checks for HTML components | 4 |
| surface | Specify the HTML Checkbox | 6 |
| weave | Add `weave-surface` with a CSS route | 5 |
| weave | Acceptance page with Surface components | 5 |
| weave | Keep a leading line break in `<textarea>` | 5 |
| weave | Create SVG elements in their namespace in islands | Before icons in islands |
| weave | Read the value of a `<textarea>` in an event | Before text fields in islands |

## Decisions

The owner accepted the recommended default for each question on 2026-12-12.
`weave:console` confirmed question 7 on the same day.

| # | Question | Decision |
| --- | --- | --- |
| 1 | Does D-B in decision 0001 block this work? | No. It covers the canvas web host. Decision 0004 should record that |
| 2 | Are `surface-material-tokens` and `surface-material-html` the right names? | Yes |
| 3 | Use Google's `--md-sys-*` names for system values? | Yes. Use `sm-` for our classes and `--sm-*` for component values |
| 4 | Set May 2024 browsers as the oldest with full styling? | Yes |
| 5 | Build both Baseline and Expressive buttons first? | Yes. The canvas has both, and they differ mostly in CSS |
| 6 | What happens to a field label that is too long? | Cut it with an ellipsis, and let the caller choose a label above the field |
| 7 | Who serves the CSS in a Weave app before v0.5? | A route in `weave-surface`. Confirmed by `weave:console` |

## Not confirmed

- Expressive disabled Outlined and Text buttons have a 10% fill in our
  code. This was not checked against Google's table for this document.
- Full support for `aria-errormessage` in screen readers was not checked.
  The text field uses `aria-describedby` instead.
- `outline` is expected to follow rounded corners in all target browsers.
  Stage 4 checks it.
- Compile time and size savings of the token crate were not measured.
- Nothing here was tried in a browser.

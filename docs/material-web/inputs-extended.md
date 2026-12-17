# HTML Inputs Extended (Slider, Scroll Field, Search)

Status: specified (Phase 1 Docs). Read the [shared design](../material-web.md),
[MD3 UX Contract](../md3-ux-contract.md), [HTML Text Field](text-field.md), and
[Web Components](web-components.md) first.

This specification covers the three remaining MD3 Input & Search families for
`surface-material-html`:

- `slider` (`crates/surface-material-html/src/slider.rs`, `<surface-slider>`)
- `scroll_field` (`crates/surface-material-html/src/scroll_field.rs`, `<surface-scroll-field>`)
- `search` (`crates/surface-material-html/src/search.rs`, `<surface-search>`)

---

## Slider (`<surface-slider>`)

- Builder: `slider<H: Host>(options: SliderOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-slider class="sm-slider-host">`
- `SliderSize`: `ExtraSmall` (16dp track), `Small` (24dp, default), `Medium` (40dp), `Large` (56dp), `ExtraLarge` (96dp)

### `SliderOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank `name` and visible or accessible `label` |
| `min`, `max`, `value` | `0.0`, `100.0`, `0.0` | Returns `None` if `min >= max` or non-finite; `value` clamped to `[min, max]` |
| `step` | `None` | `Some(s)` (`s > 0.0`) enables discrete stops and stop dots (`.sm-slider__stops`) |
| `size` | `Small` | Emits `.sm-slider--extra-small` .. `--extra-large` |
| `show_value_indicator` | `true` | Shows floating value bubble (`.sm-slider__bubble`) while focused or dragging |
| `value_text` | `None` | Optional formatted `aria-valuetext` (e.g. `"50%"`) |
| `leading_icon`, `trailing_icon` | `None` | Optional icons on track ends |
| `disabled` | `false` | Native `disabled` on `<input type="range">` |
| `density` | `None` | Optional `data-sm-density` (handle scales 44→32dp; touch target stays 48dp on coarse pointers) |
| `on_input`, `on_change` | `None` | `Event::Input` / `Event::Change` attached to `<input type="range">` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-slider` |

### Size tokens (parity with the Canvas slider, issue #446)

The CSS track heights match `StandardSliderSize` in
`crates/surface-material/src/standard_slider.rs`. The handle heights and outer
corner radii match too.

| Size | Track | Handle | Outer radius |
| --- | --- | --- | --- |
| `ExtraSmall` | 16 | 44 | 8 |
| `Small` (default) | 24 | 44 | 8 |
| `Medium` | 40 | 52 | 12 |
| `Large` | 56 | 68 | 16 |
| `ExtraLarge` | 96 | 108 | 28 |

The track and handle are drawn with `appearance: none` pseudo-elements. The
active part ends 6 dp before the 4 dp handle. With JavaScript on, the element
sets the CSS custom property `--sm-slider-fill` (a percentage) with
`style.setProperty`. This is a CSSOM call, so a strict `style-src` CSP allows
it. With JavaScript off the fill stays at 0% and the native thumb position
still shows the value.

### Out of scope: range, vertical and centered modes

The HTML slider has only the standard single-value horizontal mode. Range,
vertical and centered modes exist in Canvas (`RangeSliderOptions`,
`VerticalStandardSliderPlacement`, `centered_slider`). They are not in the
HTML slider. A native `<input type="range">` has one thumb, so a range slider
needs a two-input composition and new keyboard and ARIA rules. A vertical and a
centered slider need new layout and fill rules. Issue #446 tracks the
size, wavy and time parity only. These three modes are a separate follow-up.

### HTML, classes, and behavior

```html
<surface-slider class="sm-slider-host">
  <div class="sm-slider sm-slider--small">
    <label class="sm-slider__label" for="vol">Volume</label>
    <div class="sm-slider__control">
      <input id="vol" class="sm-slider__input" type="range" name="volume"
             min="0" max="100" step="5" value="40" aria-valuetext="40%">
      <output class="sm-slider__bubble" for="vol" aria-hidden="true">40</output>
    </div>
  </div>
</surface-slider>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<input type="range">` handles pointer drag, keyboard `ArrowLeft`/`ArrowRight`/`ArrowUp`/`ArrowDown`/`Home`/`End`/`PageUp`/`PageDown`, RTL mirroring, and form submission. |
| JavaScript on (`<surface-slider>`) | Keeps `.sm-slider__bubble` text in sync on `input`, toggles `.sm-slider--active` while dragging or keyboard-focused, and updates discrete active stop markers using CSS classes/data attributes (no inline styles; active fill ratio uses CSS range styling or discrete stop attributes). |

---

## Scroll Field (`<surface-scroll-field>`)

- Builder: `scroll_field<H: Host>(options: ScrollFieldOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-scroll-field class="sm-scroll-field-host">`
- `ScrollFieldKind<'a>`:
  - `Numeric { min: i64, max: i64, step: i64, value: i64, unit: Option<&'a str> }`
  - `Choices { options: Vec<ScrollChoice<'a>>, selected_id: Option<&'a str> }`
- `ScrollFieldSize`: `Small`, `Medium` (default), `Large`

### `ScrollFieldOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label`, `kind` | Required | Valid ID; non-blank `name` and `label`; valid numeric range (`min < max`, `step > 0`) or non-empty choices |
| `size` | `Medium` | `.sm-scroll-field--small` / `--medium` / `--large` |
| `looping` | `false` | Wraps `max -> min` and `min -> max` when stepping |
| `supporting_text`, `error` | `None` | Active error sets `aria-invalid="true"` and `.sm-scroll-field--error` |
| `disabled`, `required` | `false` | Native `<input>` / `<select>` flags |
| `density` | `None` | Optional `data-sm-density` (snap row base 56dp, min clamp 40dp) |
| `on_change` | `None` | `Event::Change` on underlying form control |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-scroll-field` |

### HTML, classes, and behavior

For `Numeric`, the Light-DOM fallback is a native `<input type="number" role="spinbutton">` paired with step buttons (`.sm-scroll-field__step--dec` / `--inc`) and a snap-scroll wheel list (`.sm-scroll-field__wheel`). For `Choices`, the fallback is a native `<select>` synced with the visible scroll wheel list.

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<input type="number">` or `<select>` accepts direct keyboard entry, arrow stepping, validation, and form submission. |
| JavaScript on (`<surface-scroll-field>`) | Enables wheel scroll-snap selection (`.sm-scroll-field__option--active`), step button increment/decrement with `looping` support, `ArrowUp`/`ArrowDown`/`PageUp`/`PageDown`/`Home`/`End`, direct typing completion, and bidirectional sync with the native form input. |

---

## Search (`<surface-search>`)

- Builder: `search<H: Host>(options: SearchOptions<'_, H>) -> Option<Node<H>>`
- Host wrapper: `<surface-search class="sm-search-host">`
- `SearchKind`: `Bar` (inline pill, default) or `View` (bar + docked/modal suggestion combobox panel)
- `SearchSuggestion<'a, H>`: `id`, `label`, `supporting_text`, `leading_icon`, `action` (`Link`, `Submit`, or `SelectValue(&'a str)`)

### `SearchOptions<'a, H>`

| Option | Default | Notes |
| --- | --- | --- |
| `id`, `name`, `label` | Required | Valid ID; non-blank `name` and `aria-label` (or `<label>`) |
| `kind` | `Bar` | `.sm-search--bar` or `.sm-search--view` |
| `placeholder` | `None` | Placeholder hint inside `<input type="search">` |
| `value` | `""` | Initial query string |
| `leading_icon` | `MaterialSymbol::Search` | Rendered in `.sm-search__leading` |
| `clear_label` | `"Clear search"` | `aria-label` on `.sm-search__clear` button |
| `trailing` | `None` | Optional trailing slot (e.g. avatar or filter action) |
| `suggestions` | `[]` | Candidate rows rendered in `<ul id="{id}-listbox" role="listbox">` |
| `open` | `false` | SSR expanded state for `SearchKind::View` |
| `disabled` | `false` | Disables input and clear button |
| `density` | `None` | Optional `data-sm-density` (bar base 56dp, min clamp 40dp; suggestion rows follow `lists` 56→36dp) |
| `on_input`, `on_change` | `None` | Attached to `<input type="search">` |
| `data_attrs` | `[]` | Validated `data-*` on `.sm-search` |

### HTML, classes, and behavior

```html
<surface-search class="sm-search-host">
  <div id="global-search" class="sm-search sm-search--view">
    <div class="sm-search__bar">
      <span class="sm-search__leading" aria-hidden="true"><!-- search svg --></span>
      <input id="global-search-input" class="sm-search__input" type="search" name="q"
             role="combobox" aria-label="Search commands" aria-autocomplete="list"
             aria-expanded="false" aria-controls="global-search-listbox"
             placeholder="Search...">
      <button type="button" class="sm-search__clear" aria-label="Clear search" data-sm-search-clear hidden><!-- close svg --></button>
    </div>
    <ul id="global-search-listbox" class="sm-search__list" role="listbox" aria-label="Suggestions" hidden>
      <li id="global-search-opt-0" class="sm-search__option" role="option" aria-selected="false" data-sm-search-value="theme">
        <span class="sm-search__option-label">Theme settings</span>
      </li>
    </ul>
  </div>
</surface-search>
```

| Mode | Behavior |
| --- | --- |
| JavaScript off | Native `<input type="search">` inside a `<form>` submits queries normally; `open(true)` suggestion links navigate natively. |
| JavaScript on (`<surface-search>`) | Implements WAI-ARIA combobox: typing filters client suggestions (matching `data-sm-search-value` / label) and shows the clear button; `ArrowDown`/`ArrowUp` move `aria-activedescendant` and `.sm-search__option--active` across visible options; `Enter` activates the highlighted link/submit or fills the input; `Escape` closes the open suggestion list first (Escape layer isolation) and only clears/blurs on a subsequent `Escape` while keeping focus on the input. Clicking clear resets value and refocuses the input. |

## CSS & CSP

- CSS files: `slider.css`, `scroll-field.css`, `search.css` (included in `surface-material.css` inside `@layer surface-material`).
- Zero inline styles, zero Shadow DOM, zero HTML string injection.

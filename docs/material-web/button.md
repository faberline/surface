# HTML Button

Status: accepted on 2026-12-12, not built. Read the [shared design](../material-web.md) first.

A button runs one action: it submits a form, follows a link or calls a
handler. The numbers come from
[`button.rs`](../../crates/surface-material/src/button.rs) and the
[button audit](../stitch-md3/buttons.md). Google's page is
[Button specifications](https://m3.material.io/components/buttons/specs).

## Variants

Like the canvas, there are two builders.

| | Expressive: `ButtonOptions` | Baseline: `BaselineButtonOptions` |
| --- | --- | --- |
| Appearance | Elevated, Filled (default), Tonal, Outlined, Text | The same five |
| Size | ExtraSmall, Small (default), Medium, Large, ExtraLarge | One |
| Shape | Round (default), Square | Round |
| Toggle | All except Text | No |
| Corners change on press | Yes | No |

### Expressive sizes

| Size | Min height | Side padding | Icon | Gap | Square corner | Pressed corner | Border | Type |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| ExtraSmall | 32 | 12 | 20 | 4 | 12 | 8 | 1 | Label Large |
| Small | 40 | 16 | 20 | 8 | 12 | 8 | 1 | Label Large |
| Medium | 56 | 24 | 24 | 8 | 16 | 12 | 1 | Title Medium |
| Large | 96 | 48 | 32 | 12 | 28 | 16 | 2 | Headline Small |
| ExtraLarge | 136 | 64 | 40 | 16 | 28 | 16 | 3 | Headline Large |

### Baseline size

Min height 40, icon 18, gap 8, Label Large, border 1.

| Content | Icon side padding | Label side padding |
| --- | ---: | ---: |
| Text button, with icon | 12 | 16 |
| Text button, no icon | - | 12 |
| Other, with icon | 16 | 24 |
| Other, no icon | - | 24 |

## Options

| Option | Canvas | HTML | Reason for a difference |
| --- | --- | --- | --- |
| `id` | Required | Required | |
| `label` | Required | Required | |
| `accessible_name` | Optional | Optional | Must contain the visible label |
| `appearance`, `size`, `shape` | Yes | Same | |
| `disabled` | Yes | Same | |
| `checked` | `Option<bool>` | Same | |
| `icon` | `Leading` or `Trailing` with `VectorIcon` | `Leading` or `Trailing` with SVG path text | HTML keeps real curves |
| Message | Argument of the builder | `action`: `Submit`, `Link` or `Command` | A browser has three kinds of button |
| `direction` | Yes | Removed | `dir` on the page |
| `text_scale` | Yes | Removed | `rem` units |
| `max_width` | Yes | Removed | Page layout |
| `name`, `value` | - | In `Submit`, both optional | Form data |
| `form` | - | In `Submit`, optional ID | A button outside its form |

The builder returns `None` for:

- a blank ID or label, or an ID with a space;
- a Text button with `checked`;
- a `Link` with `checked`. A link has no pressed state.

## HTML

A submit button with a leading icon:

```html
<button id="save" type="submit" name="intent" value="save"
        class="sm-button sm-button--filled sm-button--small sm-button--round">
  <svg class="sm-button__icon" viewBox="0 -960 960 960" fill="currentColor"
       aria-hidden="true" focusable="false"><path d="..."/></svg>
  <span class="sm-button__label">Save</span>
</button>
```

| Case | Change |
| --- | --- |
| Link | `<a id href class>` with the same children |
| Command | `type="button"`, no `name` or `value`, and a click handler in the tree |
| Trailing icon | The `<svg>` comes after the label |
| Toggle | `aria-pressed="true"` or `"false"` |
| Other accessible name | `aria-label` |
| Disabled button | `disabled` |
| Disabled link | `<a role="link" aria-disabled="true">` without `href` |
| Baseline | `sm-button--baseline` in place of the size and shape classes |

Attributes always come in this order: `id`, `type`, `href`, `name`,
`value`, `form`, `class`, ARIA, `disabled`. Tests can then compare text.

A button always has a `type`. Without one, the browser submits the form.

The disabled link follows
[ARIA in HTML](https://www.w3.org/TR/html-aria/), which advises against
`aria-disabled="true"` on a link with `href`.

## Classes

| Class | Use |
| --- | --- |
| `sm-button` | Root |
| `sm-button--elevated`, `--filled`, `--tonal`, `--outlined`, `--text` | Appearance |
| `sm-button--extra-small`, `--small`, `--medium`, `--large`, `--extra-large` | Size |
| `sm-button--round`, `--square` | Shape at rest |
| `sm-button--baseline` | Baseline |
| `sm-button__icon`, `sm-button__label` | Parts |

## Colors

Names are Material color roles.

| Appearance | Container | Label and icon | Border |
| --- | --- | --- | --- |
| Elevated | Surface Container Low | Primary | - |
| Filled | Primary | On Primary | - |
| Tonal | Secondary Container | On Secondary Container | - |
| Outlined, Expressive | None | On Surface Variant | Outline Variant |
| Outlined, Baseline | None | Primary | Outline. Primary on focus |
| Text | None | Primary | - |

| Toggle | Off | On |
| --- | --- | --- |
| Elevated | Same as the command | Primary, On Primary |
| Filled | Surface Container, On Surface Variant | Primary, On Primary |
| Tonal | Same as the command | Secondary, On Secondary |
| Outlined | Same as the command | Inverse Surface, Inverse On Surface, no border |

Outlined, Expressive uses a light border. The label identifies the button,
so WCAG does not ask for 3:1 on that border.

## States

| State | Change |
| --- | --- |
| Hover | Label color over the container at 8%. Only where the device can hover |
| Focus | The same at 10%, plus the focus ring |
| Pressed | The same at 10%. Expressive uses the pressed corner |
| On | Toggle colors. Round becomes square, and square becomes round |
| Disabled, Expressive | Container On Surface at 10%. Label On Surface at 38%. No shadow |
| Disabled, Baseline | Container On Surface at 12%, none for Outlined and Text. Label 38%. Border On Surface at 12% |

Shadow: Elevated has level 1 and level 2 on hover. Filled and Tonal have
level 0 and level 1 on hover. Outlined and Text have none.

Changes take 200 ms with the Standard curve. This is Surface's choice, not
a Google mapping.

A button has no error state. Use a message or a field error.

**Forced colors.** Enabled buttons use `ButtonFace` and `ButtonText` with a
border. Text uses `Canvas` and `CanvasText` without one. An on toggle uses
`Highlight` and `HighlightText`. Disabled uses `Canvas` and `GrayText`.

## Behavior

| Input | Button | Link |
| --- | --- | --- |
| Tab | Reaches it once | Reaches it once |
| Enter | Activates | Follows the link |
| Space | Activates | Scrolls the page, as any link does |
| Disabled | Not in the Tab order | Not in the Tab order |

- All of this is native. The crate adds no key handling.
- The target is at least 48 × 48 px. An invisible part of the button
  extends a 32 or 40 px face. It takes no space in the layout, so leave at
  least 16 px between rows of ExtraSmall buttons and 8 px between rows of
  Small ones. The canvas reserves this space itself.
- A long label wraps and the button grows. It is never cut.
- The server receives `name` and `value` only from the button that
  submitted the form. A disabled button sends nothing.
- A `Command` does nothing without JavaScript. Use it only in an island.
- A toggle that submits works without JavaScript. The server saves the new
  state and returns the page.

The role, the name and `aria-pressed` follow the
[WAI button pattern](https://www.w3.org/WAI/ARIA/apg/patterns/button/).
Keep the name of a toggle the same when its state changes.

## Acceptance

1. Each appearance, size, shape and toggle state writes the expected HTML.
2. Every option set that must return `None` does.
3. Each size has the height, padding, icon, gap, corner and font in the
   tables, in Chrome, at normal text size.
4. Container, label and border colors equal the token values in light and
   dark, at rest, hover, focus, press, on and disabled.
5. With JavaScript off, a click, Enter and Space each submit the form once
   with the right `name` and `value`.
6. With JavaScript off, a link button opens its URL.
7. Tab shows a 3 px ring with a 2 px gap. A mouse click shows no ring.
8. A click 23 px above the center of an ExtraSmall button activates it.
9. The accessibility tree shows role, name, pressed and disabled.
10. Forced colors show an edge on all but Text, and a visible on state.
11. Reduced motion shows the end state at once.
12. With `dir="rtl"`, a leading icon is on the right.
13. At 320 px and 200% text, a long label is complete and stays inside.
14. A label of `<b>&"` shows as text.

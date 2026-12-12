# HTML Text field

Status: accepted on 2026-12-12, not built. Read the [shared design](../material-web.md) first.

A text field takes one line or several lines of text. The numbers come from
[`outlined_text_field.rs`](../../crates/surface-material/src/outlined_text_field.rs),
its adornment and counter files, and the
[text field audit](../stitch-md3/text-fields.md). Google's page is
[Text field specifications](https://m3.material.io/components/text-fields/specs).

## Variants

| Choice | Values |
| --- | --- |
| Appearance | Outlined, Filled |
| Lines | One line, or several |
| Editing | Editable (default), ReadOnly, Disabled |
| Extras | Leading icon, prefix, suffix, supporting text, counter |

There is one size.

| Measure | Value |
| --- | --- |
| Min height of the face | 56 px |
| Default width | 280 px, or the parent if that is narrower |
| Side padding | 16 px. With an icon, 12 px before it and 16 px after |
| Icon | 24 px |
| Corners | Outlined 4 px. Filled 4 px at the top only |
| Border or bottom line | 1 px. 3 px on focus |
| Gap above the supporting text | 4 px |
| Gap between supporting text and counter | 16 px |
| Value, and label at rest | Body Large |
| Floating label, supporting text, counter | Body Small |

## Options

| Option | Canvas | HTML | Reason for a difference |
| --- | --- | --- | --- |
| `id` | Required | Required | |
| `label` | Required | Required | |
| `value` | Current value | First value | The browser owns the text after that |
| `placeholder`, `supporting_text`, `error` | Yes | Same | |
| `editability` | Yes | Same | |
| `appearance` | Argument or method | Option | |
| `direction`, `text_scale` | Yes | Removed | `dir` and `rem` |
| `name` | - | Required | A field without a name is not submitted |
| `required` | - | Optional | Native check |
| `kind` | - | Text (default), Email, Password, Search, Tel, Url | Native keyboard and check |
| `autocomplete` | - | Optional text | Browser fills in the value |
| `autofocus` | - | Optional | For the first wrong field after a failed submit |
| `label_above` | Automatic | Optional, off | CSS alone cannot measure the label |
| Lines | `MultilineTextFieldSize` `Grow`, `FixedRows` | Same | |
| Leading icon, prefix, suffix | `TextFieldAdornments` | Same names | |
| `trailing_action` | Yes | Not in the first batch | Most uses need JavaScript |
| Counter | `TextFieldCounterOptions` | Same | Counts on the server only |
| `on_input`, `on_submit` | Closures | `on_input`, `on_change`, optional | Submit is native |
| Error icon | `with_error_indicator` | Not in the first batch | The error text carries the meaning |

The builder returns `None` for a blank ID, label or name, and for an ID
with a space. `Password` writes no `value` into the HTML, so a password
never comes back in a page.

## HTML

An outlined field with supporting text:

```html
<div class="sm-text-field sm-text-field--outlined">
  <div class="sm-text-field__face">
    <input id="email" class="sm-text-field__input" type="email"
           name="email" value="" placeholder=" " required
           aria-describedby="email-support">
    <label class="sm-text-field__label" for="email">Email</label>
    <span class="sm-text-field__outline" aria-hidden="true">
      <span class="sm-text-field__notch">Email</span>
    </span>
  </div>
  <div class="sm-text-field__below">
    <p id="email-support" class="sm-text-field__support">We reply here.</p>
  </div>
</div>
```

The same field after a failed submit:

```html
<div class="sm-text-field sm-text-field--outlined sm-text-field--error">
  <div class="sm-text-field__face">
    <input id="email" class="sm-text-field__input" type="email"
           name="email" value="jo@" placeholder=" " required autofocus
           aria-invalid="true" aria-describedby="email-support">
    ...
  </div>
  <div class="sm-text-field__below">
    <p id="email-support" class="sm-text-field__support">Enter a full address.</p>
  </div>
</div>
```

| Case | Change |
| --- | --- |
| Filled | `sm-text-field--filled`. No outline part |
| Several lines | `<textarea rows>` in place of `<input>`. The value is its text |
| `Grow` | `rows="1"` and class `sm-text-field--grow` |
| Read-only | `readonly` |
| Disabled | `disabled` |
| Leading icon | `<span class="sm-text-field__icon">` with an SVG, before the input |
| Prefix, suffix | `<span id="email-prefix" class="sm-text-field__prefix">` with two parts: the visual text with `aria-hidden="true"`, and the spoken name, which only assistive technology gets |
| Counter | `<p id="email-count" class="sm-text-field__count">` in the row below |
| Label above | `sm-text-field--label-above`. The notch stays closed |

- `aria-describedby` lists only the parts that exist, in this order:
  support, prefix, suffix, count.
- The input comes before the label in the HTML. CSS can then move the label
  from the state of the input. The `for` attribute still links them.
- The notch repeats the label in small type. It sets the width of the gap
  and is hidden from assistive technology.

## The floating label

The label floats when the field has focus or has text. CSS finds an empty
field with `:placeholder-shown`, which needs a placeholder. Without one
from the caller, the field writes a single space.

The placeholder is invisible until the field has focus, so it never covers
a resting label. The label also floats when the browser fills in the value.

A label that is too long ends with an ellipsis. Its full text is still the
name of the field. Set `label_above` for long labels. The canvas measures
the label and does this itself.

## Colors

| Part | Rest | Hover | Focus | Error | Disabled |
| --- | --- | --- | --- | --- | --- |
| Filled container | Surface Container Highest | On Surface 8% over it | As rest | As rest | On Surface 4% |
| Outlined border | Outline | On Surface | Primary | Error | On Surface 12% |
| Filled bottom line | On Surface Variant | On Surface | Primary | Error | On Surface 38% |
| Label, Outlined | On Surface Variant | On Surface | Primary | Error | On Surface 38% |
| Label, Filled | On Surface Variant | On Surface Variant | Primary | Error | On Surface 38% |
| Value | On Surface | On Surface | On Surface | On Surface | On Surface 38% |
| Caret | - | - | Primary | Error | - |
| Supporting text, counter | On Surface Variant | Same | Same | Error | On Surface 38% |
| Leading icon, prefix, suffix, placeholder | On Surface Variant | Same | Same | Same | On Surface 38% |

A wrong field without focus uses On Error Container for its border and
label on hover. The counter turns to Error only when the text is over the
limit.

The border grows inward on focus. Nothing moves. The focus border is the
focus mark of this component, so there is no extra ring.

**Forced colors.** The face uses `Field` and `FieldText` with a border in
both appearances. The focus border is 3 px in `CanvasText`. Labels above the field
and text below it use `CanvasText`. Disabled parts use `GrayText`.

## Errors

- `error` replaces the supporting text, adds the error class and sets
  `aria-invalid="true"`.
- A disabled field shows no error and is never invalid. This matches the
  canvas.
- The error text is part of the description. `aria-errormessage` is not
  used.
- After a failed submit, the server returns the page with the typed text
  and the error. Set `autofocus` on the first wrong field. A screen reader
  then reads its name, state and error.
- The component writes no live region. Nothing changes after the page
  loads. The canvas announces new errors at once. An island will need
  that too, after Weave v0.4.
- Native checks such as `required` still run in the browser and show the
  browser's own message. Put `novalidate` on the form to leave all checks
  to the server. The server must always check.

## Counter

The counter counts what a reader sees as one character, as the canvas does.
It shows the count for the value that the server sent. It does not change
while the user types. That needs JavaScript.

The limit is soft. The field does not write `maxlength`, because
[`maxlength`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input)
counts UTF-16 units. One emoji can be several. The server checks the limit.

## Behavior

| Input | One line | Several lines |
| --- | --- | --- |
| Tab | Reaches the field once | The same |
| Enter | Submits the form | Adds a line |
| Click on the face or label | Puts the caret in the field | The same |

- Text input, selection, clipboard and Chinese input are native.
- A read-only field can be focused, selected and copied. It is submitted.
  [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/readonly)
  has no effect on it, so the builder leaves it out.
- A disabled field cannot be focused and is not submitted.
- `Grow` uses `field-sizing: content`. A browser without it shows a field
  with one row that the user can resize. `FixedRows` scrolls inside.
- Do not put a text field in a Weave island before v0.4. The island builds
  the field again and loses the typed text.

## Classes

| Class | Use |
| --- | --- |
| `sm-text-field` | Root |
| `sm-text-field--outlined`, `--filled` | Appearance |
| `sm-text-field--error`, `--label-above`, `--grow` | State and layout |
| `sm-text-field__face`, `__input`, `__label`, `__outline`, `__notch` | The field |
| `sm-text-field__icon`, `__prefix`, `__suffix` | Extras |
| `sm-text-field__below`, `__support`, `__count` | The row below |

## Acceptance

1. Each appearance, line mode, editing mode and extra writes the expected
   HTML.
2. A blank ID, label or name returns `None`.
3. `for`, `id` and every ID in `aria-describedby` match, with no
   duplicates.
4. Sizes, corners and border widths match the table in Chrome. Focus does
   not move the text.
5. Colors equal the token values in light and dark for each column of the
   color table.
6. The label rests in an empty field. It floats on focus, with text, and
   after the browser fills in a value.
7. With JavaScript off, the form sends the typed text under `name`.
8. Enter submits from one line and adds a line in several.
9. A read-only value is sent. A disabled value is not.
10. After an error page, the typed text is still there, and focus is in
    the first wrong field.
11. The accessibility tree shows the label as the name, the error in the
    description, and the invalid, read-only, required and disabled states.
12. A multiline value that starts with a line break comes back unchanged.
13. A value of `</textarea><script>` and one of `"><b>` show as text.
14. A password value does not appear in the HTML.
15. The counter counts a joined emoji as one.
16. Forced colors show the edge, the focus and the disabled state.
17. At 320 px and 200% text, no text overlaps, left to right and right to
    left.

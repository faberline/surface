# HTML Card

Status: accepted on 2026-12-12, not built. Read the [shared design](../material-web.md) first.

A card groups content about one subject. The numbers come from
[`card.rs`](../../crates/surface-material/src/card.rs) and the
[card audit](../stitch-md3/cards.md). Google's pages are
[Card specifications](https://m3.material.io/components/cards/specs) and
[Card guidelines](https://m3.material.io/components/cards/guidelines).

## Variants

| Choice | Values |
| --- | --- |
| Kind | Elevated, Filled, Outlined |
| Use | Passive card, or action card |
| Action | Link, press or toggle |

A passive card holds content and its own controls. An action card is one
control.

| Measure | Value |
| --- | --- |
| Corners | 12 px |
| Content padding | 16 px |
| Gap between parts | 8 px |
| Gap between title, subtitle | 4 px |
| Width | 100% of the parent |
| Min height of an action card | 48 px |
| Outlined border | 1 px |
| Mark of a selected card | 24 px circle |

The space between cards belongs to the page. Google uses up to 8 px.

## Options

| Option | Canvas | HTML | Reason for a difference |
| --- | --- | --- | --- |
| `id` | Required | Required | |
| `name` | Required | Optional if there is a title | The title names the card |
| `kind` | Yes | Same | |
| `title`, `subtitle`, `supporting` | Optional text | Same | |
| `heading_level` | - | 2 to 6, default 3 | HTML headings need a level |
| `media` | Optional view | Optional slot | |
| `body` | Optional view | Optional slot | Not in a press or toggle card |
| `actions` | List of views | List of slots | |
| Action | `Press`, `Toggle` | `Link`, `Press`, `Toggle` | A browser has links |
| `disabled` | Any card | Press and toggle cards only | HTML cannot disable a group |
| `direction` | Yes | Removed | `dir` on the page |
| `interaction` | Yes | Removed | CSS finds hover, focus and press. No drag in the first batch |
| `restore_focus_to` | Yes | Removed | Needs JavaScript |

`Press` and `Toggle` hold a button action: `Submit` or `Command`, as in the
[Button spec](button.md). `Submit` works without JavaScript.

The builder returns `None` for a blank ID, an ID with a space, a card with
neither title nor name, and a press or toggle card with a body.

## HTML

### Passive card

```html
<div id="trip" class="sm-card sm-card--outlined"
     role="group" aria-labelledby="trip-title">
  <div class="sm-card__media"><!-- media slot --></div>
  <div class="sm-card__heading">
    <h3 id="trip-title" class="sm-card__title">Two days in Tainan</h3>
    <p class="sm-card__subtitle">12 to 13 March</p>
  </div>
  <p class="sm-card__supporting">Temples, food and the old harbor.</p>
  <div class="sm-card__body"><!-- body slot --></div>
  <div class="sm-card__actions"><!-- action slots --></div>
</div>
```

Parts without content are not written. A card without a title uses
`aria-label` in place of `aria-labelledby`.

The root is a group, as on the canvas. It is not an `<article>` or a
`<section>`. Those add structure that only the page can judge. The caller
can wrap the card in one, or in an `<li>`.

### Link card

```html
<div id="trip" class="sm-card sm-card--elevated sm-card--link">
  <div class="sm-card__heading">
    <h3 class="sm-card__title">
      <a class="sm-card__target" href="/trips/tainan">Two days in Tainan</a>
    </h3>
  </div>
  <p class="sm-card__supporting">Temples, food and the old harbor.</p>
</div>
```

The link is in the title. CSS stretches its click area over the card. The
heading stays a heading, and the link name stays short. A link card needs a
title. It can have a body and actions. They sit above the stretched area,
so they stay clickable.

### Press and toggle card

```html
<button id="plan-basic" type="submit" name="plan" value="basic"
        class="sm-card sm-card--filled sm-card--press"
        aria-label="Basic plan" aria-pressed="true">
  <span class="sm-card__mark"><svg ...></svg></span>
  <span class="sm-card__heading">
    <span class="sm-card__title">Basic</span>
    <span class="sm-card__subtitle">One project</span>
  </span>
  <span class="sm-card__supporting">For trying things out.</span>
</button>
```

- All parts are `<span>`. The
  [HTML Standard](https://html.spec.whatwg.org/multipage/form-elements.html#the-button-element)
  allows only phrasing content in a button, and no other control. There is
  no heading, as on the canvas.
- This is why a press card takes no body. A media slot must hold an image
  without its own meaning, with `alt=""`.
- `aria-pressed` and the mark are only for a toggle. A toggle always
  has the mark part, so the layout does not move. It shows only when on.
- `aria-label` is written when the caller gives a `name`. Otherwise the
  text of the card is the name.

## Classes

| Class | Use |
| --- | --- |
| `sm-card` | Root |
| `sm-card--elevated`, `--filled`, `--outlined` | Kind |
| `sm-card--link`, `--press` | Action card |
| `sm-card__media`, `__heading`, `__title`, `__subtitle`, `__supporting`, `__body`, `__actions` | Parts |
| `sm-card__target` | The stretched link |
| `sm-card__mark` | The selected mark |

## Colors and type

| Part | Elevated | Filled | Outlined |
| --- | --- | --- | --- |
| Container | Surface Container Low | Surface Container Highest | Surface |
| Border | - | - | Outline Variant |
| Disabled container | Surface | On Surface 38% over the container | Surface |
| Disabled border | - | - | On Surface 12% |
| Shadow at rest | Level 1 | Level 0 | Level 0 |
| Shadow on hover, action card | Level 2 | Level 1 | Level 1 |

Title uses Title Large in On Surface. Subtitle and supporting text use Body
Medium in On Surface Variant. Disabled text uses the same colors at 38%.
The selected mark is On Primary on Primary.

| State, action card only | Change |
| --- | --- |
| Hover | On Surface at 8% |
| Focus | On Surface at 10%, plus the focus ring. Outlined also gets an On Surface border |
| Pressed | On Surface at 10% |

Changes take 200 ms with the Standard curve. A card has no error state. Put
the error on the field inside it.

A passive card never changes on hover.

**Forced colors.** Every kind gets a `CanvasText` border, because the
browser removes shadows. The selected mark uses `Highlight` and
`HighlightText`. Disabled text uses `GrayText`.

## Media

Media sits inside the 16 px padding and has the card's rounded look from
its own clip. This matches the canvas component today. It does not run to
the edge of the card. The caller sets the image size and its `alt` text.

## Behavior

| Card | Tab | Keys | Without JavaScript |
| --- | --- | --- | --- |
| Passive | Skips the card. Reaches its controls | Native | Works |
| Link | Reaches the title link, then inner controls | Enter | Works |
| Press, toggle | Reaches the card once | Enter and Space | Works with `Submit` |
| Disabled press or toggle | Skips the card | None | Nothing is sent |

- A form can go in the body of a passive card. The card does not take part
  in the form.
- The slot holds content from the caller. In Weave it is a `View`.
- The crate cannot look inside a slot. A test of the final page must check
  for a control inside a press card.
- Text can be selected in a passive card. In a link card, the stretched
  area covers the text, so it cannot.

## Acceptance

1. Each kind and each use writes the expected HTML. Empty parts are absent.
2. Every option set that must return `None` does.
3. Corners, padding, gaps and border match the table in Chrome.
4. Container, border, text and both shadow layers equal the token values
   in light and dark.
5. A passive card shows role group and its name. It is not in the Tab
   order. Its title is a heading with the right level.
6. With JavaScript off, a click anywhere on a link card opens the link. A
   click on an action inside it does not.
7. With JavaScript off, a toggle card submits its name and value once.
8. A press card has no heading, block element or control inside.
9. A toggle shows its pressed state in the accessibility tree and by a
   mark, not only by color.
10. Focus shows a 3 px ring with a 2 px gap around the whole card,
    including a link card.
11. Forced colors show an edge on all three kinds.
12. At 320 px and 200% text, text and actions wrap inside the card.
13. With `dir="rtl"`, text and actions start on the right.
14. A slot placed in the body appears once, unchanged.

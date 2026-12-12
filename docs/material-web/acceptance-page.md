# Acceptance page for the first batch

Status: accepted on 2026-12-12, not built. Read the [shared design](../material-web.md) first.

One Weave page uses the Card, the Text field and the Button together. It
proves that they work from server HTML, inside a Weave `View`, with a form
and without JavaScript. The page belongs in the Weave repository, as an
example. Do not build it from this document before the crates exist.

## The page

The route is `/feedback`. It has `page` for GET and `action` for POST, as
in the Weave todos example. It has no island, so Weave adds no script.

| Part | Options |
| --- | --- |
| Card | Outlined, passive, title "Send feedback", `heading_level` 2. The form is in the body slot |
| Email field | Outlined, `kind` Email, name `email`, `required` |
| Message field | Filled, `Grow`, name `message`, `required`, counter with limit 200 |
| Button | Filled, Small, `Submit`, label "Send", leading icon |

The form has `method="post"` and `novalidate`, so the server shows the
errors. The layout links one CSS file. The app's own CSS is in a layer
before `surface-material`.

The app turns on Weave's default policy with `Security::csp(Csp::new())`
and adds no source to it.

## Answers

| Request | Answer |
| --- | --- |
| GET `/feedback` | 200 with the empty form |
| POST with both fields right | 303 to `/feedback`. The next page shows "Sent." once |
| POST with an empty or wrong field | 422 with the form, the typed text and the errors |
| POST with a message over 200 characters | 422. The text is kept in full |
| POST from another origin | 403, from Weave |

## Checks without a browser

1. The HTML of GET contains "Send feedback", both labels and "Send".
2. It contains no `<script>`, no `style` attribute and no `on...`
   attribute.
3. It has one link to the Surface CSS. That URL returns 200 with type
   `text/css`.
4. The form, its fields and its button are inside the card's body.
5. A 422 answer has `aria-invalid="true"` on each wrong field, the error
   text in its description and the typed text as its value.
6. `<b>&"'` in each field comes back as text, escaped once.
7. A message that starts with a line break comes back unchanged. This
   needs the Weave change listed in the design.
8. The answers match the table above.

## Checks in Chrome

Run these with JavaScript turned off unless a line says otherwise.

1. Type in both fields, press the button, and see "Sent.".
2. Press Enter in the email field. The form is submitted.
3. Submit an empty form. Focus is in the email field, and both errors are
   visible.
4. The Tab order is email, message, button.
5. The accessibility tree has a group named "Send feedback", a heading of
   level 2, two named text boxes and a button named "Send".
6. The console shows no policy errors. Run this once with JavaScript on.
7. The page is right in light, dark, forced colors and reduced motion.
8. At 320 px and 200% text, nothing is cut and the page does not scroll
   sideways.

## Not covered

Safari, Firefox, a real screen reader and real Chinese input are not part
of this page. Report each as "did not run" unless someone runs it.

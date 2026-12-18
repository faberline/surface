# Material, Chinese input, and consumer migration

The full framework target is tracked in
[surface@0.2.0](https://github.com/faberline/surface/milestone/2).
The current [0.1.0 checkpoint](delivery-stages.md) is a partial foundation.
Completion requires all three workstreams below. A starter set,
an API-only test, or a compatible duplicate implementation does not close
this goal. Each row needs current source and matching execution evidence.

## Material 3

Use the [Material 3 component catalog](https://m3.material.io/components)
as the coverage baseline. Track every family and its variants: app bars,
badges, bottom sheets, buttons, button groups, cards, carousels, checkboxes,
chips, date pickers, dialogs, dividers, floating action buttons, icon
buttons, lists, loading/progress indicators, menus, navigation bars,
navigation drawers, navigation rails, radio buttons, scroll fields, search,
segmented buttons, side sheets, sliders, snackbars, switches, tabs, text fields,
time pickers, and tooltips. The official overview has 36 family cards,
including extended FABs, FAB menus, split buttons and toolbars. Google's
navigation adds the published Scroll fields family. Track all 37 families
before declaring Material complete.
[Catalog check on 2026-11-23](https://github.com/faberline/surface/blob/481422231a5e36fd7eaebd21b7c3c7813b061408/docs/evidence/md3/list-corners-v0.1.33/catalog-refresh.md)

Shared foundations include color roles and generation, typography, shapes,
elevation, motion, state layers, focus, selection, disabled/error behavior,
and adaptive sizing. Components must perform their named behavior through
the same Rust runtime on desktop and WebGPU. Static drawings alone do not
prove an interactive component. Provide a browsable component gallery and
tests for keyboard/pointer behavior, focus and overlay handling, state,
rendering, and both themes.
A component documentation website is also planned, not built: see
[docs site](docs-site.md). It does not replace the gallery or these tests.

## Chinese text and IME

- Bundle licensed font coverage for traditional/simplified Chinese and
  common phonetic composition text on desktop and WASM.
- Keep committed app state separate from active preedit text.
- Handle composition begin, updates, selection, commit, cancel, and blur.
- Draw selection, caret and composition underline using the same shaping
  and geometry as text paint. Place the native candidate window at the caret.
- Support grapheme-safe cursor movement/deletion, selection replacement,
  pointer placement/drag, clipboard, and undo/redo.
- Use a browser input bridge for real composition and mobile keyboard
  integration. Prevent duplicate commits and ordinary-key interference.
- Run model tests, renderer tests, a real browser composition journey, and
  a native OS input-method journey. Record which OS/browser/input source ran.

## Core and Jet

- Pin both Jet packages to one standalone Surface revision. Keep generated
  Rust on that source too, so no generated app silently pulls the old Core types.
- Make Core's old package names forward to the same standalone types, or
  remove them after updating every consumer. Preserve API/type identity.
- Verify fresh remote state, discussions, PR overlap and AW ownership before
  changing each repository. Keep unrelated WIP intact.
- Run the relevant Core and Jet gates, including generated-Rust builds and
  applicable browser/DOM/WASM parity. A manifest edit alone is not migration.
- Publish reviewable branches/PRs with exact dependency pins and evidence.
  Do not mark the older Core issues accepted without their own full criteria.

## Evidence

Keep source pins, executed checks and remaining gaps in the verification
record. Surface is public. Linux hosted CI passes at the input checkpoint
`1754a2e96e487ea693be558041abdf21ffc63d27`. Later source revisions need their
own checks. Failed, skipped and unrun gates do not establish acceptance.

# Cards

Google specifies Elevated, Filled and Outlined cards. The
three use 12 dp corners, 16 dp content padding and up to 8 dp
between neighboring cards. Their shape and elevation tokens
apply to the current card family. Google also shows optional
expansion transitions for important content.
[Google overview](https://m3.material.io/components/cards/overview#7aa694fb-16f0-44fb-adf2-be0288ec22dc) ·
[Measurements](https://m3.material.io/components/cards/specs#9abbced9-d5d3-4893-9a67-031825205f06) ·
[Optional expansion](https://m3.material.io/components/cards/guidelines#bf5047a9-e858-435b-812c-7bcb0ea59e72)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603661033) | Three appearances, pointer and keyboard states, selection, disabled cards and constrained layout. |
| [Elevated](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836344544) | Resting elevation and card content. |
| [Filled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836346647) | Filled surface, spacing and nested actions. |
| [Outlined](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836344654) | Outline and distinct focus indicator. |
| [Press ripple](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18338176632130929401) | Accepted press position, rounded wave boundaries, RTL and reduced motion. |
| [Rounded content](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2789491537837888801) | Clipped photographs, action focus, selected and disabled states. |

## Findings

- An earlier card used an inset 2 dp focus outline. Mouse
  focus left it visible after the pointer moved away. The
  card now uses a Secondary stroke 3 dp thick, with a 2 dp
  gap from the surface. Outlined also changes its separate
  1 dp outline to On Surface while focused. Rest, hover,
  focus, press, drag and disabled elevation remain tied to
  the three appearances.
  [Tokens](https://m3.material.io/components/cards/specs#daab7734-3b3e-464c-a967-7c7fa14e6478) ·
  [Keyboard focus](https://m3.material.io/components/cards/accessibility#0a347e5e-663a-48ac-840a-c23ade64d775)
- The cards now use On Surface at 8% for hover, 10% for
  focus and press, and 16% for drag. The wave uses the point
  where the card accepted the press. The Filled disabled
  face composites On Surface at 38% over the normal
  container. That color role follows Google's current
  token table. Compose uses Surface Variant in its default
  disabled Filled implementation. Disabled Elevated keeps
  Compose's Surface-over-Surface result.
  [Google tokens](https://m3.material.io/components/cards/specs#daab7734-3b3e-464c-a967-7c7fa14e6478) ·
  [Compose disabled colors](https://github.com/androidx/androidx/blob/b97a56c7d89c9eea6a2626cada1658972ce9253f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Card.kt#L497-L511)
- In Forced Colors, the card boundary disappeared when the
  surface and page shared Canvas. Disabled text also used
  dimmed CanvasText. The card now uses the host's Canvas
  edge and uses GrayText for disabled text when available.
  The checked marker uses the host's Highlight pair.
- The Gallery now uses 8 dp between cards. Wrapped card
  text follows the reading direction on each line. The
  actionable itinerary names its two-day content. The
  earlier action card also accepts assistive activation.
  [Measurements](https://m3.material.io/components/cards/specs#9abbced9-d5d3-4893-9a67-031825205f06) ·
  [Accessible names](https://m3.material.io/components/cards/accessibility#7b78d688-0bcc-4013-93fa-373ea912841d)
- A drag begun immediately after resizing from 960 to
  320 dp could shrink its reserved slot by 40 dp at 200%
  text. The card now moves within its measured slot and
  leaves adjacent cards in place until the move commits.
  The Move button provides the same reorder without a drag.
  [Single-pointer alternative](https://m3.material.io/components/cards/accessibility#26b009bd-1ae2-4409-add7-6059827091ee)

## Verification

- Chrome WebGPU passed nine Gallery steps and 497 checks
  on WebAssembly SHA-256
  `14e944f1b0dd3bb23be8b7355efd26a8b04f5b904283396912a647ee064fcca8`.
  The earlier build failed the same pointer-focus regression.
  An independent replay recorded 74 browser frames. It measured
  both focus strokes, tested the two reading directions and
  checked dark and light Forced Colors. At 320 dp and 200%
  text, the final short RTL lines aligned to the right.
- The same source produced 42 native Gallery frames on Apple
  M1 Max Metal with native SHA-256
  `23021b8e69af52f5b0c513cb4ecc1d7f9e4d708488b0e089ac5cc47af2589659`.
  A direct Metal test recorded 32 rendered frames in eight
  resize and drag combinations. Each cancel returned the card
  to its original slot. The rounded photo examples retained
  their clipping and independent actions. Callers can keep
  an existing ID ending in `-focus` beside a card.
- `sh scripts/check.sh` passed provenance, formatting,
  Clippy, 1,986 Rust tests and three WebAssembly checks.
  It skipped 24 tests. The separate native Metal suite passed
  21 tests. The bounded 2,032 KiB ARM64 editor test passed
  five runs. Physical touch hardware and spoken screen
  reader output did not run.

## Stitch readback

The gallery details now use full 1920 × 1608 frames from the
tested build. Their screen and print layouts passed 18 checks.
Pixels outside the replaced images matched the earlier
previews.

The press-ripple study keeps four static frames with true
right-to-left layout and a visible forced-color press layer.
Rounded content keeps the original photographs and makes the
card and its child controls operable. The two studies passed
136 and 222 Chromium checks respectively at 17 widths.

The visible overview contains 25 actual Gallery crops and
links to the five original details. It fit at 1280, 390 and
320 CSS px. Mouse and Enter activated all eight links at each
width. Chromium reproduced all six previews from downloaded
HTML. The five details kept their original IDs and could be
retrieved after hiding their canvas instances.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `ca7900753e5ee1749d26b0d5e738d3a5bcb1744c3adc37f635a47834332c58b5` | `2504c0b08dcd909a5f69ecf696706ce02f8c4e4719c627c7ca5f34d6b7fee445` |
| Elevated | `db37756b90c53555512e56f84491a3640b448acc0cd51b9c9720d2263f12cc2a` | `461aac01a746fa00e74ee43058ed8f233336a4ec819269ca98beb8b6f84da12f` |
| Filled | `2236d35828ec469bdfc22bf97b2238616521cc7acd665c583e392bc2a68acbeb` | `f7479db032840419e58de46cfb67a742efbcaa798b05a48b41e7d6d09f22667e` |
| Outlined | `cc6b3c7382e9a88d8714cace0e94f89af18a8cf1096f96a492df2fde95e39be3` | `d5e5fc4b0899d9472e1462d14701e231c8a376d1aaee4c1ab81963c34efe1425` |
| Press ripple | `a8d15b66403b638063830751fb2617684d4483cd503b03951fac31bf369aa3e2` | `c6c151b4bfab1acfec7cedd579f97b1f7f891491c5fd1370dbdd025db9af878e` |
| Rounded content | `09e34de49e2ea7fe3b6ee02c2fe45ebfa64c8e73febd82b9c972805c58c4b4a7` | `8dbeb710faa23f0e9a10089e902472673329985399917f3a3c3535c91baa3444` |

</details>

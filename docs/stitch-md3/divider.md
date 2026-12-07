# Divider

Material 3 defines a 1 dp line in Outline Variant. A full-width
divider spans its parent. A leading inset leaves 16 dp at the
logical start. A middle inset leaves 16 dp at both ends. A
vertical divider runs between adjacent areas. Use spacing or
headings to group content when the line adds little information.
[Measurements and tokens](https://m3.material.io/components/divider/specs#f7d1605e-1629-404c-86a5-0ef6848ce520) ·
[Divider guidelines](https://m3.material.io/components/divider/guidelines)

Material Components for Android also defines an 8 dp Heavy
divider. It uses 16 dp of space above and below when it marks
a break between major sections. Surface includes this Android
style in its Gallery. The current Material 3 catalog publishes
one Divider token set.
[Android Heavy divider](https://github.com/material-components/material-components-android/blob/2dd36cdd89691898e72f118cf2fd6bc430f606b7/docs/components/Divider.md#adding-heavy-divider)

Decorative dividers have no keyboard, hover, pressed, selected
or disabled state. A heading or another semantic element can
identify a group. Applications can use a semantic separator when
the separator itself conveys meaning.
[Google accessibility](https://m3.material.io/components/divider/accessibility#452c6146-3cb1-43ea-81fc-a5d1e795306d) ·
[Material Web separator semantics](https://material-web.dev/components/divider/#accessibility)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603663312) | Line geometry, direction, layout and decoration. |
| [Full width](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201035056) | A line that spans the parent. |
| [Leading inset](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201033525) | The 16 dp logical start inset. |
| [Middle inset](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835276771) | The two 16 dp insets. |
| [Vertical](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835274740) | The line between neighboring columns. |

## Findings

- The Gallery home exposed two decorative lines as separators
  and announced their wrappers and spacers. The home and
  navigation drawer now use the decorative builder. Their
  lines retain the 1 dp stroke and Outline Variant ink.
  [Decorative semantics](https://m3.material.io/components/divider/accessibility#452c6146-3cb1-43ea-81fc-a5d1e795306d)
- The leading line inset already mirrored in RTL. The Gallery's
  labels now follow the reading direction, and the vertical row
  places its first item on the right in RTL. The accessibility
  reading order follows the authored logical order.
  [Divider layouts](https://m3.material.io/components/divider/guidelines)
- At 320 × 240 with 200% text, the old viewport exposed only
  4 dp of the scrolling area. Below 600 dp of width or 400 dp
  of height, the Gallery puts its title, controls, and
  examples into one scrolling region. Touch can pan through
  the examples in both layouts.

## Verification

- Chrome WebGPU passed six stages and 1,139 checks. An
  independent run captured 82 frames in light, dark, RTL
  at 200% text, and Forced Colors. All ten viewport cases
  revealed the entire 48 dp side-sheet opener. They included
  220 × 460, 280 × 400, and both sides of the 600 dp boundary.
  The verified Wasm artifact is
  `303b19c8d8dc8f5c05e5c7c71558fcf71191f2b1f749c2e2cac35c7eee6cfe1b`.
- Apple M1 Max Metal replayed 42 Gallery frames and 12 direct
  touch samples. Four native accessibility trees verified that
  the Gallery reports its groups and controls without reading
  the decorative lines. The verified native binary is
  `4f5c98cb1ae8d94753f5973c59cf368d08d82b3a38f76def99b627e2f1642097`.
  Physical touch and spoken screen-reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,996 Rust tests and three Wasm checks. It skipped 24 tests.
  The physical Metal suite passed 21 tests. The bounded
  2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The old narrow detail pages shrank a single wide Gallery
capture. Its horizontal line reached about 0.28 CSS px at
320 px, while the vertical example drew a 2 CSS px line.
Each detail now uses a wide light capture and a compact dark
RTL capture at original scale. Chromium measured a 1 CSS px
line in all 40 configurations. All 28 device-scale 2
configurations exactly reproduced the corresponding Gallery
crop.

The original overview shows 15 exact Gallery crops. Its four
detail links and three Google links worked with a mouse and
Enter at 320, 390 and 1,280 CSS px. Chromium independently
reproduced the downloaded board PNG.

The canvas shows one Divider overview. The four hidden details
retain their original links. Each detail matched its HTML and PNG
again after the visibility change.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `6233465579603663312` | `2de5676a5e88795fedfc4426db74f74d234bbab802de3260fb901c5496f2df4d` | `ab4cc1e09812ac49d1d65881b184a97a737f17d2eb6d1f615a85c2c7dab85fbf` |
| `12007494129201035056` | `a920aeb15658dee1fdf321ef8137992105610c8b8ef759c0f4a14050099048da` | `a72a2f4ca12c09e54838f0ead366ffaad6de7751e1479da9d8c356b7655d25aa` |
| `12007494129201033525` | `b2620771ee18221ca84d582c5c7c020fafc883b3da2a5427b1ff3f579bb40050` | `9dc70b49ceec019f99773279b706a66417e3db52183085ff9624a06a8912bb02` |
| `1301110558835276771` | `cfd32348588fa32033dbc4555c1da16dbe2eb20c377c08fa7d374e0aa90acbc4` | `98caec82135e18c11909f2fbb3cca3f04fc5ec7022480235163e980f43c4b7da` |
| `1301110558835274740` | `eb8de011d3e68f6d97490a5eac4aa91e78be2c8f6c062602fc332702661e039c` | `3bcb3a9162c54bbba6bc4c758657b66544b96d0bea21f080998a5d64ed59e5d5` |

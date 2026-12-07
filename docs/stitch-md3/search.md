# Search

Material 3 has one Search family. Contained is the Expressive style.
Divided is the Baseline style. Both support docked and full-screen
layouts. The compact Gallery opens full-screen. A wider Gallery can
dock the Search view below its entry.
[Styles and layouts](https://m3.material.io/components/search/specs#da4ed6f2-4c21-4b71-88d5-1d432cde51dd) ·
[Adaptive layout](https://m3.material.io/components/search/guidelines)

The 56 dp resting search bar has full corners. Its leading icon is
24 dp with 16 dp before the image and 16 dp between the image and text.
Contained uses 24 dp side margins at rest and 12 dp after focus. In
the open bar, a 48 dp button sits 4 dp from the edge and 4 dp from
the editor. The Divided full-screen header is 72 dp high. The
Contained full-screen bar stays 56 dp high.
[Measurements](https://m3.material.io/components/search/specs)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161597198) | Entry states, the four layouts and the result flow. |
| [Docked Contained](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142570742) | A separate pill and results container. |
| [Docked Divided](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142568583) | A divider inside the docked surface. |
| [Full-screen Contained](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142570520) | The full-screen pill and list. |
| [Full-screen Divided](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142568361) | The full-width header and results. |
| [Wide light](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=435037271673251138) | Entry, results, keyboard and layout combinations. |
| [Compact dark RTL at 200%](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=16153560593002401271) | Search, editing, and scroll in a narrow view. |

## Findings

- A retained query took several lines through the 56 dp opener and
  covered the controls above and below it at 320 dp and 200% text.
  The opener paints one clipped line. It keeps the full query in its
  accessible name. Direction still determines the leading edge.
  [Label in Name](https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html)
- Mouse and touch dismissal left the keyboard ring on the resting
  bar. The 3 dp ring now uses a 2 dp gap and follows keyboard or
  assistive focus. The leading icon and state layer use On Surface.
  Hover and focus use 8% as shown in Google's state illustration.
  Held press uses the 10% search bar token.
  [States](https://m3.material.io/components/search/specs#4b8ac4b6-8904-49db-a536-2f8fed5f38a7) ·
  [Focus guidance](https://m3.material.io/foundations/interaction/states/applying-states)
- The docked Contained results use the 12 dp corners. Divided uses
  Surface Container High in both layouts and Outline for its divider.
  Contained uses Surface Container Low around the full-screen bar.
  [Color and surfaces](https://m3.material.io/components/search/specs#57697d17-f5d0-4b78-80ea-73da84420e75)
- Once composition finishes, Enter submits the visible query and
  gives focus to the named results region. Tab or ArrowDown moves
  from that region to the first enabled result. The Gallery shows
  the result count or empty state. An early submit can focus the
  dialog while the results are entering. The app still owns
  the query and result selection.
  [Executing a search](https://m3.material.io/components/search/guidelines#55acb8fc-2136-45a0-b8df-708ee67fb26c) ·
  [Result announcements](https://m3.material.io/components/search/accessibility)
- Contained uses the Expressive Default Spatial spring to open
  docked and the Expressive Fast Spatial spring in the other
  directions. Divided uses the Standard motion scheme. Reduce Motion
  settles the view immediately.
  [Compose Search transitions](https://github.com/androidx/androidx/blob/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/SearchBar.kt#L1376) ·
  [Expressive spring parameters](https://github.com/androidx/androidx/blob/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ExpressiveMotionTokens.kt#L24)

## Verification

- Chrome WebGPU passed nine Gallery cases and 1,639 checks on
  WebAssembly
  `8ff09ca1fb7b0aed130055218ddab1edc4d86267a599ae0af9be504ae698c6e3`.
  The cases cover the four layouts, mouse and emulated touch, live
  palette changes, synthetic composition and retained results on
  resize. Independent Chrome runs captured 58 frames and recorded
  24 keyboard observations.
- When keyboard activation opened Search, submitting focused
  the results group in both the browser DOM and Chrome's accessibility
  tree. When the mouse opened Search, the DOM focused the canvas on
  submit. Surface still focused the named results region. Tab or
  ArrowDown then focused the first enabled result in the DOM and
  accessibility tree. None of these paths opened a document during
  submit. Chrome's accessibility tree exposed the count as a polite
  status message.
- Apple M1 Max Metal rendered 96 native Gallery frames on binary
  `1defa0302bad411bac1e3c0886f94acf904a169cc58ad250098f1b1ff4d83759`.
  Another 36 input timing samples covered hover, held press,
  cancellation, layer cleanup and touch dismissal with normal and
  reduced motion. Touch was injected through the native Runtime.
  The macOS AccessKit tree focused the results group in all four
  mouse or keyboard and matching or empty combinations. Its polite
  status exposed the count or empty message. Spoken screen reader
  output, physical touch and live native input method composition
  did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,992 Rust tests and three WebAssembly checks. It skipped 24 tests.
  The separate physical Metal suite passed 21 tests. The bounded
  2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original overview shows 22 exact crops from 21 Gallery frames.
Chromium rendered the downloaded HTML to the exact 2,560 × 6,798 PNG.
At 320, 390 and 1,280 CSS px, the six original detail links and three
Google links worked with mouse and Enter.

The four Gallery details use complete frames from the passing run.
The details passed 24 screen and print profiles. Pixels outside the
embedded frames matched the original layouts. The two authored studies
now support input, filtering, submission and return. They passed
1,024 checks across 19 widths per study. The narrow study was
captured after its entry animation settled.

The canvas shows the family overview. Its six hidden details keep
their original IDs. The following files were read back by original
ID after the canvas update.

| Screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `10474328130161597198` | `c43380a8f1b295cf8fcb184268bf5364125e75e8f4f76b1c30d2f14ef3928314` | `58c80684f2bee2d9c3336fb6212d7b021e11a321c83eee71ac4f7da4dac2068d` |
| `12791474751142568361` | `a085d2d9a6586b6f80e59d5bd8f318d2a29f0cdf601621c2dde2cba4a7417d78` | `f975cad0e8f26641e517eb6307e060fce1225ec1f042a605ddcb5c95fdcaa30d` |
| `12791474751142568583` | `457ddddc16fabac05c8fd49be63fe3d45367b645e5f304b20c3243a672ce532a` | `d3268b03b641fae6405914a5b59679f8ba5652df5fefae5e33e6aac520aa0699` |
| `12791474751142570520` | `614ebace77514abcf48658a95e1ae53405821adb82829c797fe9055b9783d382` | `9013ee0278aee37ffefb799532f8d4753290483cbceaf62e0dcb9179376f52d7` |
| `12791474751142570742` | `1a2098a325387c7edf0e62ee82e6116f511080bf3a9171951efb3ce3e0778d43` | `e9012bc276551d8341d33eec9f18d0d0921a975c04d1cb98a578c3e06ecc9c63` |
| `16153560593002401271` | `3de0a7ac24e273f3aaa0528056021050d69fa957caca24a0b199acaa35613074` | `2ee6997261ef2a74ebf0f6ccfdded20caad5e7846d461f63c8f00c44887c4376` |
| `435037271673251138` | `72e3243d595c8cf46d7e83dc3920757271470f6bc334414caed5e4f38696b359` | `c6decdee3a31e232dfabcf6e6d94fdc5042c6031e335594085033b97a1ed030c` |

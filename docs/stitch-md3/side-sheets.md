# Side sheets

Google lists two variants, standard and modal. The standard
sheet leaves the main page available. It can cover part of
the page or reserve space beside it. The modal sheet adds a
scrim and keeps focus inside until dismissal. Both can dock
at the edge or sit 16 dp inside it. The published token
table gives a 256 dp default width and a 400 dp maximum.
Google publishes one set of component specifications.
[Google overview](https://m3.material.io/components/side-sheets/overview) ·
[Google dimensions](https://m3.material.io/components/side-sheets/specs) ·
[Android overlay and coplanar layouts](https://github.com/material-components/material-components-android/blob/66c334b7946dabf33adfe1a2b7cad6bcaa4ea3ad/docs/components/SideSheet.md#L214-L222)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477897989) | All three presentations, mirrored placement, compact widths, focus, scrolling, gestures and forced colors. |
| [Standard coplanar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922533806) | The sheet reserves space beside the available page. |
| [Modal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922531069) | The named dialog, scrim, focus and dismissal. |
| [Standard overlay](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876392347) | The sheet covers part of the available page. |
| [Emphasized motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=16849877818384997800) | The 275 ms enter and exit curve, with narrow diagrams. |
| [Touch axes](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=414566152331658758) | Independent vertical content scroll and horizontal dismissal. |

## Findings

- Chrome exposed both standard variants as groups. All
  three now use the Dialog role and get their name from
  the visible heading. Focus remains free to enter the
  page when a standard sheet is open. The modal sets the
  modal flag and keeps focus inside.
  [Google labeling](https://m3.material.io/components/side-sheets/accessibility#74e63a18-1e5c-4a0b-bcb7-3816ca14d139)
- The title started 12 dp in, the content started 16 dp in,
  and the title used On Surface. The title and content now
  have 24 dp side spacing. The Title Large text uses
  On Surface Variant and aligns to the reading direction.
  The Close icon stays 36 dp from the trailing edge. It
  uses a 24 dp vector, a 40 dp face, a 48 dp target and
  a 3 dp focus outline with a 2 dp gap.
  The artwork uses anonymous nodes so the app can use its
  existing IDs in the panel content.
  [Standard dimensions](https://m3.material.io/components/side-sheets/specs#258cefcd-df89-44f6-a166-d3e8875cc4e2) ·
  [Modal dimensions](https://m3.material.io/components/side-sheets/specs#0d41a0e3-8b99-4493-9958-27b51cd831c6) ·
  [Component tokens](https://m3.material.io/components/side-sheets/specs#52c60e05-d7f8-4aeb-9fed-aaa0ff920133)
- The 275 ms transition used a single cubic approximation.
  The pinned Android side-sheet styles use two cubic
  segments. At 27.5 ms, the earlier Gallery showed 15.6%
  reveal. The corrected path calls for 9.35%. Reduce Motion
  uses the final position.
  [Android duration](https://github.com/material-components/material-components-android/blob/66c334b7946dabf33adfe1a2b7cad6bcaa4ea3ad/lib/java/com/google/android/material/sidesheet/res/anim/m3_side_sheet_enter_from_right.xml#L18-L19) ·
  [Android path](https://github.com/material-components/material-components-android/blob/66c334b7946dabf33adfe1a2b7cad6bcaa4ea3ad/lib/java/com/google/android/material/motion/res/values/tokens.xml#L54-L57)
- Chrome forced colors gave the standard surface and page
  the same fill. The panel now uses a 1 dp edge in the host
  CanvasText color.
- Tab could focus the page's Return button underneath the
  overlay at 320 dp with right-to-left layout and 200% text.
  Below 600 dp the Gallery uses the modal sheet for either
  standard choice. The overlay keeps page controls in its
  uncovered area on wider screens. Coplanar reserves space
  beside the page.
  [Google adaptive layout](https://m3.material.io/components/side-sheets/guidelines#1c372aa2-ff26-4b96-955d-f9d228fde561) ·
  [Google compact layout](https://m3.material.io/components/side-sheets/guidelines#75f04622-0299-4fec-8d02-335b839f3e4c)

## Verification

- Chrome 158 on Apple WebGPU passed M45–M49 and 1,387
  checks on WebAssembly binary SHA-256
  `1707bd2d514024b2df2ec3491890b5673add9a3d9a854fc871a6f98db785ff5c`.
  The run checked the dialog roles, keyboard and pointer
  input, disabled activation, scrim, independent scrolling,
  dismissal, Reduce Motion, forced colors and simulated
  touch. At 599 and 600 dp it checked the same open sheet
  across the layout change. All 26 checked page controls
  at 600 dp were visible in right-to-left mode at 200% text.
  The measured reveals at 27.5 and 68.75 ms were 0.09348
  and 0.77283.
- The WebAssembly build produced 77 independent Chrome
  captures. The native build from the same source produced
  50 Apple M1 Max Metal captures. Its binary SHA-256 is
  `19038deab62979fb8140c9d3c562125c5eabcef7922b893b9e44631d64140e33`.
  A direct native replay produced 28 more frames. It checked
  focus paint, held movement and cancellation across four
  configurations. Physical touch hardware, spoken screen
  reader output and Android predictive back did not run.
- `sh scripts/check.sh` passed provenance, formatting,
  Clippy, 1,976 Rust tests and three WebAssembly checks.
  It skipped 24 tests. The dedicated native Metal run passed
  21 tests. The multiline editor regression passed five runs
  on an ARM64 thread with a 2,032 KiB stack.

## Stitch readback

The emphasized motion detail now labels elapsed time and the
visible panel width. Its revised diagrams passed 544 checks at
17 widths. The touch detail uses interactive examples for
vertical scroll, horizontal dismissal, cancellation, Close,
Escape and scrim dismissal. It uses the Gallery's scrim opacity.
Its downloaded HTML passed 328 checks at 17 widths. Chromium
reproduced the previews from both downloaded pages.

The visible overview contains 25 Gallery crops and links to all
five original details. The downloaded overview fit at 1280, 390
and 320 CSS px. Mouse and Enter activated each link in the local
browser test. The three original Gallery details contain full
1920 × 1608 captures. The final Gallery produced the same three
images, pixel for pixel. Chromium reproduced all six previews
from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `af7e0935e7a1e46a77ab0ab96e0aa2b3679ef1cbea35ec24c31b1aa3c91c8d8c` | `2b6b41fc36384169f1fff7d9b852e27ed4f4df45421ea4d9816c4a00389fb1a0` |
| Standard coplanar | `7bd6ee3edd8818e613990246da8c4c448ec01ee0b4de441234823857ae34c17b` | `1c64cbe5f3448ae633a159e80dd4b1b7064a980a54ebfbd3aae0cdea87a073bd` |
| Modal | `406eb721dfe8dcc19c0460cefbcffd8aae039f660e0beba48981f05be2d6eb08` | `d1dc27fe224a6958ff2c66a70646963b6344e1b96510e4a6b913d8d9abe0e823` |
| Standard overlay | `509d02f0e280d107c0e2da2e3e96a29c7fc15944d4ffb82afcf0326c7f0b631f` | `22710b956684baa94e94fe7cb669fb70860e87df9740e2ed29e43015d3e39644` |
| Emphasized motion | `71c0a5f6182c2ad3b5d08764ea1c3507c0b18defb7b316b551f6fdeeb4b9bd09` | `b182da9bca3e742841d5f06bfc8fc8bc771c5d48afb52049f15d0a1d3f523450` |
| Touch axes | `01ec3c32a2135d4f8d44570450616719ef940ffacbea821d9ee40dfd57ae5a75` | `7c2500b25a3b11fb9d34ccdd67e95fc9f7382c19a2b60cdd5b5bc8a119380b7d` |

</details>

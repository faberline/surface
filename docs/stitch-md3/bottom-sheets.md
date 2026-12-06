# Bottom sheets

Google lists standard and modal bottom sheets. They use the
same appearance. A standard sheet keeps the uncovered page
available. A modal sheet adds a scrim and keeps focus inside
until dismissal. [Google overview](https://m3.material.io/components/bottom-sheets/overview) ·
[Google specifications](https://m3.material.io/components/bottom-sheets/specs)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477896426) | Standard and modal placement, compact windows, touch, focus, animation, scrolling, and forced colors. |
| [Modal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922531088) | The named modal, scrim and focus scope. |
| [Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922532447) | The sheet and uncovered page stay available. |
| [Emphasized motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=4731564327234616329) | The two-part animation curve and the effect of Reduce Motion. |
| [Anchors and scrolling](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18197129658204622532) | Peek, Partial and Expanded, and the transition between sheet movement and content scrolling. |
| [Desktop placement](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=3283226350088036204) | The detached panel, compact attached panel, modal focus and dismissal. |

## Findings

- A 700 dp window used a 640 dp panel with 30 dp on each
  side. The Gallery now supplies the available width and
  keeps at least 56 dp on each side above 640 dp. Its usual
  expanded placement leaves at least 72 dp above the panel
  on compact widths and 56 dp above on wider layouts. The
  desktop sample uses a 16 dp detached bottom gap. Resizing
  to compact attaches the panel and saves the desktop choice
  for when the window widens again.
  [Google dimensions](https://m3.material.io/components/bottom-sheets/specs#e69f3dfb-e443-46ba-b4a8-aabc718cf335) ·
  [Desktop components](https://m3.material.io/foundations/desktop/components#8d064ac6-a051-4590-9808-6eea6295b16d)
- Only the central 48 × 48 dp area used to accept a tap or
  drag. The top 48 dp band now accepts input up to the separate
  Close button. The visible grip stays centered in either
  reading direction. The 3 dp Secondary focus outline leaves
  a 2 dp gap around its face. It appears for keyboard and
  assistive focus. The old 2 dp Primary stroke also stayed
  visible after a pointer activation.
  [Grip interaction](https://m3.material.io/components/bottom-sheets/accessibility#c489be7c-9c37-46e5-9639-e9180a8a5bfb)
- The default modal in a 320 × 320 dp viewport at 200% text
  initially opened to 271 dp with three heights. The ordinary
  first position now fits within half the viewport where the
  minimum control height permits it. The explicit direct
  expansion option still opens to the supplied expanded
  position.
  [Modal height](https://m3.material.io/components/bottom-sheets/guidelines#2437a6ca-9a99-40eb-8c71-fe7093200521)
- Three-height mode used to switch between Partial and
  Expanded with the grip. The grip now cycles through all
  three positions. It dismisses a modal when only one height
  fits. The standard sheet disables that action at a single
  height. Returning to the Gallery starts the demo closed.
  [Touch and keyboard alternatives](https://m3.material.io/components/bottom-sheets/guidelines#b60abc12-bdde-45cf-9512-9d6ea4205285)
- The sheet and its controls use host system colors in forced
  colors. The fixed-content modal sample supplies its width
  and omits the decorative grip. Its content still uses the
  original close action.

## Verification

- Chrome passed 12 Gallery steps and 690 checks on WebAssembly
  binary SHA-256
  `7d1c6e9bc1a91841c627ea88e7bbcfa44e8793248a422cab4da762011dc1a121`.
  The tests exercised mouse and keyboard input, simulated
  touch, focus return, dismissal, all three positions, scrolling,
  host colors and Reduce Motion.
- The exact Gallery build produced 89 independent Chrome
  captures and 36 native Apple M1 Max Metal captures. A direct
  native runtime probe produced 28 more frames for hold and
  cancellation. The 320 × 144 dp check verified a single 72 dp
  opening height. The 700 dp test measured the side clearance
  and actuated the header outside the visual grip.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,976 Rust tests and three WebAssembly checks. It skipped
  24 tests. The dedicated Metal run passed 21 tests. The
  Gallery multiline editor regression passed five runs on an
  ARM64 thread with a 2,032 KiB stack. Physical touch hardware
  and spoken screen reader output did not run.

## Stitch readback

One visible overview contains 19 Gallery captures and five
links to the original detail IDs. Its downloaded HTML fit at
1280, 390 and 320 CSS px. Mouse and Enter activated each link
in the browser test, which recorded its destination.

The modal and standard details contain new 1920 × 1608
Gallery images from the tested build. The anchors and desktop
details passed 191 and 192 checks on the interactive HTML.
The original motion reference passed 40 geometry and timing
checks and kept its original files.

The five revised screens returned the submitted HTML and PNG.
Chromium reproduced the five previews. The retained motion
detail also returned its original HTML and PNG.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `fa0b721f78f3de35af2a88690a5cab69d8d162341ca77ca030dd53204b5713b8` | `ff205a827b0b19b0d866a9ac70c03cb720f8a7c6f5d9c1c7a353e8f3045bd0e0` |
| Modal | `14b768e6e3a3df71991a0f06d35f50cec50e73ec47f1f619e8f3045c9608dd8a` | `c8269dfdfb90fee9503f30bd93f7e4de68af5c540367d931de968542b9822cc0` |
| Standard | `91a5faca32a59fe2cd0d2d1ef4e9527977a7365ccfa3e78e5a3ab437a9997699` | `a07784ac5af603c42ef32e8340a2904ece7e284835cf17935b3983d756993fec` |
| Emphasized motion | `2dd2a8a72261cea82156bb77a2c3f2223dd2026137386349b48fd390c81d966e` | `76cbbbd34b6bdd990cd7d3d8cbd7249c0a06cad79b025089b53fbd0f97996b42` |
| Anchors and scrolling | `55b2f5671481d4eed82133535ab5baef7a86c77ac226047e0f4361f845a5a2ce` | `aaca05746428979200c624435ce4385ffc206685352f6c9a68be0158210527f8` |
| Desktop placement | `a5e05113274e983ecb1c9f7aa2fbf665772b0d108ec4abbb97b28fd7c45d1cf7` | `d2e5b72a910597e18a0853e14577e05b02a1b87d6913fc01b04dc1e359618a94` |

</details>

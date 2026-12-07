# Chips

Material 3 defines Assist, Filter, Input and Suggestion chips. The
Baseline styles use 32 dp faces and 48 dp minimum targets. A close
action can use its own 48 dp target. Groups allow at least 8 dp
between chips. The four Baseline styles use 8 dp corners.
[Configurations](https://m3.material.io/components/chips/specs) ·
[Placement](https://m3.material.io/components/chips/guidelines#6e1b1bbd-240a-4891-8939-4ac9bea53949)

The published Expressive tokens apply to Filter and Input. The
default unselected radius is 12 dp. A selected chip or an Input
with an avatar has full corners. A held press changes the radius
to 8 dp with the fast spatial spring. Expressive chip content uses
4 dp between the icon and label. Its selected disabled fill and
unselected disabled outline use 10% On Surface. The Gallery starts
in Baseline and offers an Expressive switch for these two variants.
[Published token table](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.484a63be03b01a17.json) ·
[AndroidX implementation](https://android.googlesource.com/platform/frameworks/support/+/d4760d3f7264419017cb9f68c178bc7470d09ec0)

At standard text size, the static Label Large font is 14 sp,
weight 500, with 20 sp line height and 0.1 sp tracking. The
glyphs are 18 dp and the avatar is 24 dp. Labels and targets
reflow with the available space.
[Type, measured layouts and states](https://m3.material.io/components/chips/specs#a93c9762-7897-427c-bc49-94942a4a0767)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603664858) | Baseline and Expressive configurations and interaction states. |
| [Assist](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201036050) | The regular and elevated action chips. |
| [Filter](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201034519) | Selection, check mark and optional menu. |
| [Input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201037084) | Independent body and remove actions. |
| [Suggestion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201035553) | The regular and elevated suggestions. |
| [Tracked compact RTL](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7840650776983498203) | Row navigation and enlarged labels. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=435905845239084341) | Separate host color roles and keyboard focus. |
| [Reorder](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11571468987719772938) | Move Input chips within and between fields and remove a chip. |
| [Compact reorder](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=9019952793138442177) | Wrap and reorder at 320 dp. |

## Findings

- Mouse and touch left the same face tint and outline as keyboard
  focus. The 3 dp Secondary ring with a 2 dp outer gap now follows
  keyboard and assistive focus. The body and separate close or
  menu each keep their own interaction feedback. Pointer use keeps
  the logical focus for the next keyboard action. Touch release
  clears the hover paint. The first mouse move can show hover
  again on that same target.
  [Focus tokens](https://m3.material.io/components/chips/specs#a93c9762-7897-427c-bc49-94942a4a0767)
- An unselected Baseline Input vector now uses Primary during
  hover, keyboard focus and press. During dragging, a Baseline
  Input remover uses Primary for either selection state. The
  Expressive versions use On Surface Variant for unselected
  ink and On Secondary Container for selected ink. Both retain
  the 16% dragged layer and level 4 elevation.
  [State tokens](https://m3.material.io/components/chips/specs#a93c9762-7897-427c-bc49-94942a4a0767)
- The Gallery's general Actions section used a 24 dp Remove target.
  Its Filter name said the item was selected before activation.
  The examples use the standard builder, a 48 dp Remove target,
  a clear Filter name and a localized Remove name. The long
  recipient's Remove name includes the complete recipient label.
  The Gallery wraps long labels at 200% text so their content
  remains visible.
  [Accessible names](https://m3.material.io/components/chips/accessibility#9734e814-ff23-43a2-a24d-8c6d998a8756) ·
  [Label and target guidelines](https://m3.material.io/components/chips/guidelines#6e1b1bbd-240a-4891-8939-4ac9bea53949)

## Verification

- Chrome WebGPU passed six Chips stages and 615 checks. These
  cover all Baseline appearances, the Expressive Filter and
  Input, keyboard and emulated touch, independent Remove and
  menu actions, and reorder within and across fields.
- Independent Chrome runs captured 242 frames. They verified
  hover, focus, held and released controls, Forced Colors,
  Reduce Motion, and 320 dp dark RTL with 200% text. The
  homepage Filter exposed its true checked state. The localized
  Remove control used a 48 × 48 dp target. The verified Wasm
  artifact is
  `6d142f6513057c9196d5f82b296aba949c586bae4696c1b38ca5d8b499dfd581`.
- Direct Runtime input and Apple M1 Max Metal reproduced the
  lingering hover and focus paint in the previous Gallery.
  After the repair, raw touch release clears the tint and
  focus ring. A mouse move at the same point
  immediately requests a repaint and shows the 8% hover layer.
  Both motion settings preserve the next logical keyboard target.
  The verified native binary is
  `2c9fae143635f98909b6247439fa4dd245c26c35581bf961cb9669fab8fdd135`.
  Metal replayed 44 Gallery frames and 74 direct input frames.
  It also checked 16 vector ink samples, 16 disabled states and
  four drag samples with 16% paint and level 4 elevation.
  Physical touch and spoken screen-reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,994 Rust tests and three Wasm checks. It skipped 24 tests.
  The physical Metal suite passed 21 tests. The bounded
  2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original overview shows 27 exact crops from the passing
Gallery and native component runs. Chromium independently
reproduced the downloaded 2,560 × 5,198 PNG. The eight original
detail links and three Google links worked with a mouse and
Enter at 320, 390 and 1,280 CSS px.

The Assist, Filter, Input and Suggestion details use the updated
Gallery frames in the original ten image slots. The four pages
passed 24 screen and print configurations and 16 hover checks.
The pixels outside the embedded frames match when the same
browser renders the original and updated HTML.

The original tracked RTL example now supports keyboard focus and
arrow navigation. The original system-color page uses the browser's
resolved palette when Forced Colors is active. Both original
Reorder pages have working move, drag, cancel and remove controls.
Chromium passed 1,372 checks across the four downloaded HTML files
and reproduced all four PNGs at their original dimensions.

The canvas shows one Chips overview. All eight hidden details
remain reachable by their original links. The HTML and PNG of
each detail matched again after the visibility change.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `6233465579603664858` | `8d5449a469d35fbd699a92d855e0779cb616022fd3090e8a1338eab8e0217cc4` | `a12b8458d5be23a7285150a62ef424cc951fca625c94df871a6309e066f72c4c` |
| `12007494129201036050` | `2b0db71e9a1e6e331c2749c6c5a5afd83a97c26e20e634c37ce6213c3785da0d` | `162a1971832b5257b3de0074e57d7eaee66d5e3fc972c59d2b5eafb89f0ee504` |
| `12007494129201034519` | `465f40b6c22e7e74a92d05e6fbb033876d58acdffe1fddce0cfce7b786967b2f` | `4dd695fbb30d7707d72b3a964b34ebd84117d58fafe1abcdce369e972726f269` |
| `12007494129201037084` | `e254d4894250961ba6a960dd4b33a0adf41bd7963aa8dd99c75e22de35ee4b62` | `e496d2a00bb222eb89c4562289550577bcb854ddc229216c4105584fc8496eda` |
| `12007494129201035553` | `a41fb34aaa138005d67d3aa640fe1b2f27ca32f3f1b8e61c2a87c8a98cd36161` | `e8ad79683a48830e14bc39a10f3555801da881116ffee6e0f93129198fca490f` |
| `7840650776983498203` | `e50465ef6db524b65dbc0c6803e65cc93b2a40d995f09caaad0425b0884c1704` | `b97c16bbeb151a5d72a7d899533b0bf96d9501653a5900e3180687f103e29713` |
| `435905845239084341` | `3938391cb32417389c635cf29e8f5de97ac2d17991a412a224a98657d627b7a6` | `69c162c228c8a1fc100eb39e404d4eb801b281a74c5751b4c387e004bf20999f` |
| `11571468987719772938` | `a388b1ffb306f4d2082e7e23544967e3d53db4d300718ddc8e4db332daa88c1c` | `ea51af44e9ae63d1056aaca735a334fb664b56f3f272fa2efd9132e02ea8040a` |
| `9019952793138442177` | `a388b1ffb306f4d2082e7e23544967e3d53db4d300718ddc8e4db332daa88c1c` | `9de7edba904cfcfab4f2ecf17b2b71ccfe7a68d3974e0feab148c5f159716082` |

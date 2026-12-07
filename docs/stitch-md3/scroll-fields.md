# Scroll fields

Google introduced Scroll fields in Material 3 Expressive. One family
supports a scroll wheel and direct input. The token table and dimension
drawing specify minimum widths of 100, 120 and 186 dp. The guidelines
also list 144 dp for medium. Surface follows the 120 dp token and
drawing. The default height is 200 dp and the minimum is 120 dp. The
16 dp corners and minimum 48 dp targets apply across the three sizes.
[Overview](https://m3.material.io/components/scroll-fields/overview) ·
[Measurements](https://m3.material.io/components/scroll-fields/specs#fcf6bad4-79ee-446b-9a9f-7ca0a627440e) ·
[Sizing guidelines](https://m3.material.io/components/scroll-fields/guidelines#56e8a97f-e671-4525-8931-a5196bddd0f1)

The wheel uses Surface Container Lowest. It shows the centered value in
On Surface and Display Large Emphasized. It uses Outline and Display
Medium for its neighbors. Direct input uses Primary for the text, caret
and 2 dp border. The state tokens specify 8% On Surface for hover and
10% for focus. The state illustration shows the focus rings with the
same background as the enabled state. The Secondary ring has a 3 dp
stroke with a 2 dp gap.
[Color roles](https://m3.material.io/components/scroll-fields/specs#96f4ba4a-9cde-4ba5-a9f1-1c9208b40141) ·
[State illustration](https://m3.material.io/components/scroll-fields/specs#3a21ed4c-6806-4801-984f-7ada6ece7c2f) ·
[Token table](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.42f95ef205743188.json)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161595665) | Sizes, both modes, placement and input states. |
| [Finite numeric](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142569027) | Values, targets, resizing, dark mode and the editor. |
| [Finite text choice](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196720738) | Qualified choices and direct input. |
| [Looping numeric](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196721132) | Scrolling through the range boundary. |
| [Looping text choice](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196722983) | Scrolling through the choice boundary. |
| [Paired fields](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142570964) | Quantity and unit, side by side and stacked. |
| [Modeless popup](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142568805) | Anchoring and access to the outside page. |
| [Modal dialog](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142571186) | Focus containment and one Save or Cancel for the pair. |
| [Selection motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10534365786684541359) | A static study of drag, settle, cancellation and display modes. |

## Findings

- Direct input placed the caret and text to the left. Both now use the
  shared editor's centered alignment when the text fits. The editor
  still scrolls horizontally to keep the caret visible in a long draft.
  The full face accepts a pointer, and mouse hover adds its 8% tint
  inside the Primary border. The same editor handles the value,
  selection and input method composition.
  [Input behavior](https://m3.material.io/components/scroll-fields/guidelines#27b9bb2d-ba56-4b0c-a151-e3b8f7dc2e92)
- At 320 dp, with right-to-left layout and 200% text, clicks on
  parts of the visible upper and lower numbers opened the editor.
  The tap zones now stretch to the midpoint between the row centers
  when that distance needs more than 48 dp. Tapping the center still
  opens the editor. Up and Down keep selecting the displayed upper
  and lower rows. Surface's published numeric order increases upward.
  The mouse wheel continues to scroll the surrounding page.
  [Scroll and tap](https://m3.material.io/components/scroll-fields/guidelines#0d553fed-6422-4db7-90f7-fe9e051a316f) ·
  [Keyboard and target guidance](https://m3.material.io/components/scroll-fields/accessibility)
- Pointer and touch focus could show the keyboard focus ring after a
  tap. The ring now follows keyboard or assistive focus. The scroll
  face uses the focus state tint for those inputs. Logical focus
  remains available for keyboard navigation and text editing.
  [Focus states](https://m3.material.io/foundations/interaction/states/applying-states#9edb181a-ed5e-4961-b3d0-cae33125a4a9)
- Forced Colors now uses the host's disabled text color when supplied.
  This applies to values, the direct input outline, labels and the
  input mode icon. Ordinary themes keep the 38% disabled opacity.
  [High contrast](https://m3.material.io/components/scroll-fields/specs#8edd255c-bf00-4943-a888-5b502b1991e1)

## Verification

- The final Chrome WebGPU Gallery passed 45 cases and 3,381 checks.
  It covered all placements, timed selection, reduced motion, both
  forms of input, keyboard focus, and forced color roles. At the
  218 dp modal height, pointer Save preserved input focus. Tab and
  Shift+Tab displayed both bands of the complete keyboard ring.
- Independent Chrome WebGPU runs captured 79 frames from the final
  WebAssembly asset
  `57c9190cdea7a30e6744981b26ae6e448cc831abfd243c6fdcf50611fa17cef8`.
  Home and End bounded centered input in normal, compact and 200%
  profiles. The 24-digit draft moved its caret between both ends
  within the 254 dp editor. Escape restored 1200 without a commit.
  At 320 dp, a mouse click on the upper glyph accepted 16. An emulated
  touch on the lower glyph accepted 12. Each path committed once.
  The tested light and dark forced palettes supplied GrayText for
  disabled numeric, text choice and paired fields.
- Native macOS on Apple M1 Max Metal rendered 40 Gallery frames from
  binary `592f09d0f0530f22dddef4efa2a42a7bc4815defd963836938bce7d30417d6c9`.
  Another 52 direct Runtime samples covered mouse and injected touch
  taps, drag and cancellation, input hover and release. The samples
  used normal and reduced motion. They checked the face and ring
  after 400 and 1,100 ms. Native forced palettes were injected.
- The browser exercised synthetic composition, selection and caret
  movement. The native window reached the text editor. The scripted
  macOS input source switch stayed on ABC, so live Zhuyin composition
  did not run. Physical touch, spoken screen reader output and
  Windows system color delivery did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,992 Rust tests and all three WebAssembly checks. It skipped
  24 tests. The separate physical Metal suite passed 21 tests.
  The bounded 2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original overview contains 29 verified crops from the Gallery.
Chromium rendered its downloaded HTML to the exact 2,560 × 8,950 PNG.
The 320, 390 and 1,280 CSS px checks activated eight detail links and
three Google links by mouse and Enter.

Seven details use nine full frames from the passing Gallery run. The
details passed 42 screen and print checks. Pixels outside the embedded
frames matched the original layouts. The original motion study keeps
16 static illustrations. Its updated layout and color roles passed
1,615 checks across 19 widths, including high contrast.

Stitch shows one overview for this family. The board links to eight
hidden details at their original IDs. After the canvas update, the
following files were read back by their original screen IDs.

| Screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `10474328130161595665` | `398980b62c9444e3694071c7d5c914512a1dd2a683080f85cd53ff2862114dde` | `f80977c031d8dd0ceae8be1d65b56277557131545bb00f54ca8c7666ac6a02e3` |
| `10534365786684541359` | `6573599c70993e7026041d7428ab94e84143728d4f83d1a3fe8ea9e10e68c227` | `876ca397f5248ed81168068981427742551cbf471a8da609749f75e8f5f69cab` |
| `12791474751142568805` | `896e65f0cf75d3224b0c17266b3bbf1044d185ce9c4e25450ecf06874a1e3ea1` | `4966cfa5cf0c8a03c70decf7dbbbf7bc5f24fbd569b47fef3c208e7f896e226a` |
| `12791474751142569027` | `c6e63eae43394a409dd8f6b99735955463ad5e8e934ed41289a6fba71abd5b52` | `32ad6b66b5ffa9df92bcdb79c3e9c9c31ec08eea42c579ad9ddc75dc0beeff7c` |
| `12791474751142570964` | `59ca0adaff18470749c4ec292428af08f1f4a625036bd025d403f778230e79a6` | `fbf79c27ca6615aa7e3c80eabe7ef013b690a64ef2356246a32fb9557b42812b` |
| `12791474751142571186` | `ec0857e98c07c4d4c9d9efcdb0a9c4e8d69c8f99795ce3374bc5bdd3d71c2a2b` | `311ab7aad05811b01017f50f13a2367200939d410fc17ccffc7f188061c43b03` |
| `2716214321196720738` | `4537c491bd103d5a1df6bfb0223c343f5e843fab7830643f12c0464e24782bc9` | `0224e8fdc0819f4dd79889b06844cd4c63c46babe081e2887722a3de6c916e78` |
| `2716214321196721132` | `a0ca508121630fb174295fccfc39a75e683771c0bba917f428562716f6634f80` | `53a1cc81c33e03c580e9d14c9293bd0ff327a8a4a5f44d732f7116a6b70b65be` |
| `2716214321196722983` | `43ece4f406eb15d4ffc8e9f78265ed2ba5f2f608638b6981154c6426e728fcf4` | `140bd607eb839e1e7b1aa8a3e29bd1c43a4c475fa3c46b2d8a3777e8dcf84939` |

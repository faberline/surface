# Radio button

Google specifies one Material 3 radio button family. A group allows
one selected item. The 20 dp indicator has a 2 dp outline and shows
a 10 dp dot when selected. The state layer is 40 dp. Each option has
a minimum 48 dp target. The Secondary keyboard ring has a 3 dp stroke
and a 2 dp gap outside the indicator. Its full diameter is 30 dp.
[Google specifications](https://m3.material.io/components/radio-button/specs) ·
[Light and dark states](https://m3.material.io/components/radio-button/specs#bbd8f980-f650-4c03-a565-59048716e720)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161598228) | Selection, disabled state, focus, press, wrapping and system colors. |
| [Unchecked](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835274808) | An empty ring, label and shared hit target. |
| [Selected](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835276839) | The 10 dp dot and focus indicator. |
| [Disabled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835276805) | The muted ring and label. |
| [Horizontal group](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835274774) | The group heading, the compact order and the complete last option. |
| [Qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10094871416409264355) | Group selection, keyboard entry, direction and an empty group. |
| [Native Forced Colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=14763043728289242606) | The system selected-item and fallback palettes. |

## Findings

- The dedicated Gallery uses `radio_with_options_and_display_contrast`
  and `radio_group_with_options`. The compatibility `radio_with` and
  `radio_group` have their own activation and focus behavior. The
  compatibility button uses Outline for disabled ink and can send a
  request when the checked option is activated again.
- A mouse click left the keyboard ring and tint visible after the
  pointer moved away. The ring and tint now follow keyboard or
  assistive focus. Pointer input retains logical focus so Tab can
  continue from the current group.
  [Focused state guidance](https://m3.material.io/foundations/interaction/states/applying-states#9edb181a-ed5e-4961-b3d0-cae33125a4a9)
- A held press colored the whole state layer in the first frame. The
  layer now grows a wave within its 40 dp circle. An unselected press
  uses Primary at 10%. A selected press uses On Surface at 10% and
  leaves the value and request count intact. Reduce Motion uses a
  steady press layer. Mouse hover stays distinct from a touch release.
  [Pressed state guidance](https://m3.material.io/foundations/interaction/states/applying-states#d8d475ac-672e-4692-ae60-eb557c4990bc)
- The accessible name for the weekly option now includes its full
  visible label. This gives voice control the same words as the Gallery
  and keeps the long label available in the accessibility tree when
  it wraps. The group keeps one Tab stop and skips disabled options
  while arrow keys change selection.
  [Radio button keyboard guidance](https://m3.material.io/components/radio-button/accessibility#b96b4c31-c2b1-43bf-a463-f50266bf9ad7) ·
  [Label in Name](https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html)

## Verification

- Chrome WebGPU passed five Gallery cases and 690 checks on
  WebAssembly SHA-256
  `f651b724aed7cdb7c91d1ff43b908a472bc77049a9ed8b06bd35d3e91acc0787`.
  The tests covered controlled selection, keyboard entry in both
  directions, arrows, the empty group, disabled items, forced colors,
  and the compact horizontal layout at 320 dp and 200% text.
- Independent Chrome replays recorded 52 frames. A pressed wave
  first colored the near sample. At 300 ms both sides of the state
  circle had the 10% press tint. A pressed selected item sent zero
  requests. After a pointer click, its logical focus remained and both
  tint and keyboard ring returned to rest. The focused and unfocused
  indicators retained the same 20 dp geometry.
- Apple M1 Max Metal rendered 40 Gallery frames on native SHA-256
  `cc543f99f94be2d904f03fdaff363f1783c2eae48d31d13d662a2e4dc60d4817`.
  The replay used wide light, compact dark RTL and injected system
  colors. Another 28 timing samples covered mouse and injected touch
  through the direct runtime. The samples checked press, cancel and
  release in normal and reduced motion. The released area was back
  to its resting color and the selected value remained. Physical
  touch hardware and live screen reader speech did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 1,992
  Rust tests and three WebAssembly checks. It skipped 24 tests. The
  separate native Metal suite passed 21 tests. The bounded 2,032 KiB
  ARM64 editor test passed five runs.

## Stitch readback

Four details use captures from the final Gallery. The horizontal group
crop now includes the whole heading and the last option's target. The
four details passed 24 screen and print profiles. The original and
revised HTML produced matching pixels outside the embedded images in
the same Chromium build.

The qualification study now responds to keyboard, pointer and touch
input. An empty group accepts Tab from the start and Shift+Tab from
the end. The Native Forced Colors study shows a readable selected dot
with either the injected selected-item pair or the canvas fallback.
The two studies passed 492 checks across 19 viewport widths.

The visible overview has 25 crops from the tested Gallery. The board
fit 1280, 390 and 320 CSS px. Mouse and Enter opened each of the nine
links at each width. The six details keep their original IDs and are
hidden on the canvas. Their HTML and PNG were retrieved again after
hiding. Chromium independently reproduced all seven previews from the
downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `88bb6b2548a2ee8f647a9705753f233c3f7feb79c5abec81861b64608e6ec612` | `248bcf6d70ac9028df8e6002f4f504ead219e48107ec520795344a8b826c88a8` |
| Unchecked | `b611398525ac86fd333a01591bcbd1619ad127d346da0d446f5010f090d79dde` | `7b0300879f0045125e6318ff2812d04cc07b72b67b281415405c0c3e6fd8971a` |
| Selected | `a1e0644b81c5e72d647558168f56453db7cd68eeb80c5457c901606d85db750e` | `60d6d850704405b7d115ae7bad72899111c724f2e2272bad5b37a242beac550a` |
| Disabled | `9ac20e0095a3bee213b845887b479bfeecd0019816ca8cd5a154c7ddbff11c24` | `e6f0b3990dfd35a78b2af11ff1ecaf74de19d4ac0b5dadccfd7359a03cb3ec32` |
| Horizontal group | `ccbae3d4a9a38bd8c61618d107b101a46c1ed8ea7ad0246c6370f3f79e9358b0` | `269a40a99fd0fc0ed759f895bae69dbc04875bc6414c69ba8b483c25ff86d187` |
| Qualification | `09061722ba0b93933c2f7eebd80d70a88317be3a4996e50f802ce9c239a6a2e5` | `d2f40ee0c8f5f6c1c572d5e1975767f8da4fe07dfea887854383030bee65158d` |
| Native Forced Colors | `da1deebc4086eadc64771dd7a18a88d890cdb6182aa12f7690db9402dacfd04d` | `dc0e895cf78f0c43a88137ddf51279eaa7e9ba78b20a215dfc5f46b54e6b7a4b` |

</details>

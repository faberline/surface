# Toolbars

Material 3 Expressive has Docked and Floating toolbars. The legacy
Baseline bottom app bar is still supported. It has its own geometry
and tokens. The current Docked toolbar spans the bottom edge. It is
64 dp high with square corners and at least 16 dp of leading and
trailing padding. Its default item gap is 32 dp. Compact layouts can
use a smaller gap or distribute actions across the available width.
[Variants](https://m3.material.io/components/toolbars/specs#7619f916-fbf3-402b-afc3-64f2d69cbefc) ·
[Placement and spacing](https://m3.material.io/components/toolbars/guidelines#f37f2e50-9ffa-4296-9f2f-9afd165c7cee)

The Floating toolbar is fully rounded and uses Level 3 elevation.
Its cross axis measures 64 dp, with 8 dp end padding and 4 dp
between action targets. A horizontal toolbar needs 16 dp of clear
space at the window edge. A vertical toolbar needs 24 dp. Both
palettes can use an adjacent 56 dp floating action button (FAB)
with an 8 dp gap and Level 1 elevation. It uses Secondary Container
in Standard and Tertiary Container in Vibrant.
[Floating geometry](https://m3.material.io/components/toolbars/specs#10602fd4-321e-4965-8959-6af6da3ba0b1) ·
[Vertical placement](https://m3.material.io/components/toolbars/guidelines#ecfc2129-de0f-4771-a5b6-219dbbac9680) ·
[Palette and size tokens](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.2956a7939bf0879c.json)

## Stitch screens

| Original screen | What it shows |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168366955) | The three forms, both palettes, adaptive layout and visibility states. |
| [Docked Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710423108) | The full-width bottom surface and Standard colors. |
| [Docked Vibrant](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710425201) | The full-width bottom surface and Vibrant colors. |
| [Paired FAB](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710423198) | The separate primary action and its spacing. |
| [Horizontal Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710425291) | The Standard floating toolbar with a horizontal layout. |
| [Horizontal Vibrant](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710423288) | The Vibrant floating toolbar with a horizontal layout. |
| [Vertical Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710425381) | The Standard floating toolbar with a side placement. |
| [Vertical Vibrant](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710423378) | The Vibrant floating toolbar with a side placement. |
| [Motion and qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12387128365442258311) | Keyboard and pointer actions, scroll visibility, and reduced motion. |

## Findings

- The previous Gallery could show a Docked toolbar at the top. It now
  uses the bottom. Its compact controls have equal spacing. Wide
  layouts center them with the default 32 dp gap.
  [Docked guidelines](https://m3.material.io/components/toolbars/guidelines#0b691b81-3dbc-400d-a10a-54e56a88b2f0)
- Vertical floating previews had a 16 dp margin. A 320 × 240 dp
  right-to-left preview cut off the first action and paired FAB. A
  compact horizontal pair moved its menu onto a second row. The
  Gallery now applies the correct margin and moves extra actions into
  the trailing menu. A floating toolbar can pin, hide, or collapse
  to its key action or its paired FAB. A canceled touch restores the
  toolbar and scroll position.
  [Adaptive layout](https://m3.material.io/components/toolbars/guidelines#f60ad3e4-9ca0-4dae-9bc8-7548c312631c) ·
  [Scroll behavior](https://m3.material.io/components/toolbars/guidelines#9fd93f14-271a-4da5-95e9-2f16594b31c9)
- Web previously exposed a generic group with one Tab stop. The
  named toolbar now exposes its orientation. Tab visits each enabled
  action, and the axis arrows still move focus. This follows Google's
  keyboard example. The native accessibility tree reports the
  toolbar and its orientation.
  [Google keyboard guidance](https://m3.material.io/components/toolbars/accessibility#7d1f56cb-c43c-4d1f-9bfe-696bc77321ac)
- Mouse and touch release used to leave the keyboard focus ring.
  The 3 dp ring with a 2 dp gap now follows keyboard and assistive
  focus. Hover, focus, and press use 8%, 10%, and 10% state ink.
  A press ripples within the 40 dp face. Touch release clears its
  tint. A disabled action keeps its 48 dp target and uses On Surface
  ink at 38% in the Material palettes.
  [Pointer feedback](https://m3.material.io/components/toolbars/accessibility#23fe2f58-8583-4ec7-9f7f-b73e6a090c19) ·
  [Touch feedback](https://m3.material.io/components/toolbars/accessibility#800b3a7b-da40-4109-8bb6-81b5aabd2e28)
- Forced Colors previously used a blended gray even when the host
  supplied a disabled color. Toolbar icons now use the host GrayText
  for disabled actions and the SelectedItem pair for checked actions.
  CanvasText and Highlight serve as fallbacks when needed.
  [CSS system colors](https://www.w3.org/TR/css-color-4/#css-system-colors)

## Verification

- Chrome WebGPU passed nine Gallery cases and 896 checks from
  WebAssembly SHA-256
  `16337a34e22521655271eba44ae4e3cc33bfb19820c96c0f17a87a690d7224e8`.
  An independent replay captured 53 frames across geometry, input,
  motion, overflow and keep-visible checks. The 320 × 580 dp RTL
  paired horizontal toolbar fit on one row. At 320 × 240 dp, the
  vertical toolbar kept full 48 dp targets, a 56 dp FAB, and a 24 dp
  edge margin. Back and Share remained available through the menu.
  Chrome exposed both toolbar orientations in its accessibility tree.
  In light and dark Forced Colors, four palette and theme combinations
  rendered 112 exact GrayText pixels in each disabled glyph.
- The first Linux browser run stopped advancing in M65 after the
  driver returned to its original tab. The test now completes the
  original tab's animation checks before opening separate pages for
  press feedback and Forced Colors.
- The M1 Max Metal Gallery used SHA-256
  `aa5d946a6c8cfc289e606c8e28771720e530976b6a237e35207d3bd95e4c74d4`.
  It produced 49 Gallery frames and 72 direct runtime frames. After
  touch release, the same paint sample returned to its resting color.
  An assistive focus request on that action restored the ring without
  triggering it. Chrome used trusted emulated touch. The native replay
  sent runtime events to a physical GPU. Physical touch input, Windows
  runtime and spoken screen-reader output did not run in this audit.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 2,008
  Rust tests and three WebAssembly checks. It skipped 24 tests.
  `sh scripts/check-gpu.sh` passed 21 tests on the physical Metal
  adapter. The existing multiline editor passed five repeats under
  the same 2,032 KiB ARM64 stack limit.

## Stitch readback

Seven details use wide Gallery captures and separate 320 dp captures.
The compact examples keep the actual 48 dp action targets at their
original scale. They passed 882 checks across 63 browser profiles.
The motion detail passed 3,669 checks across 29 profiles. It includes
live controls and labeled still frames for the visibility sequence.

The overview uses 29 crops from the verified Gallery. It fit at 1280,
390, and 320 CSS px. Mouse and Enter activated all ten links at each
width. The eight original details are hidden on the canvas and are
still available through their original links. Their HTML and PNG
matched when read again after hiding. Chromium independently drew
all nine previews from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `5188a2a86243f1ce6662a1aac2f9f1e4571682a0d50eab2112156f19b66f5c08` | `655ff3c07c6b6312534553a528b0318144786dab1ddc34e7106ae215c752f494` |
| Docked Standard | `654f749e17a3b8c0998f08e5c40b1f54ac80ecec4165c1778b1c4cce900078e7` | `fb335b194d788b86b0703094ab5e684210597d18538ddffe697bda302d56f800` |
| Docked Vibrant | `79b0e223e0b98eb1f17644b4366bc5ea4290291e87535d20083a9748326d7a20` | `ffa42c7f6a3a630d77587cd0411946d2c8bf9af595dbe2f607837460698dc83c` |
| Paired FAB | `609a758caa9cdd5f058719b70cb513f159d0b6a6d3b357d9a7ab8c280aa09937` | `3d4782d258411b1c7f398026094eceaa2bd4dce06cfc13dab6bab4fb048edfd4` |
| Horizontal Standard | `3db05c7d0f27c1c7d8c1c280d4309ef163c0cca084a3f4ca0483bbbc6f3942c8` | `42f996d0dc1a05b6934679dbdfd36cecb9f9f5629e93d584d9a4d312dc45ce76` |
| Horizontal Vibrant | `ac15979d0e2b4bca6d5ba99a2f2f51b83eac8deaa78ba26f8a9a011339e58446` | `52acae79339c543ce0c4591d056314c75de79551ffb1c031d3f0f4ebbfecea4b` |
| Vertical Standard | `b9c496f35e9a791301a8d379ba7ddc5cc951281a2ba5c371f4c71ac3992466e3` | `cd972ed70746b221dae0da4c0e12f8565650304ac4f06d3d8916d5140b55e6fa` |
| Vertical Vibrant | `f8fd4d212344990a6c5a165ecf64fffa3e2c9970b97e727e07d9ba568f7893db` | `bd0564d31c81908ad9f425a19250c73f24b6d0c93b33c4b887a1595815a33e39` |
| Motion and qualification | `54e2031b6ef5773c078f2fcddf45efda972a8a7785f2e25741c3dce2d1715b05` | `a1b69414e91a65a75c8c2bb34d395253a7d8811657f595da818afd148e972a7c` |

</details>

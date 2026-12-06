# Progress indicators

Material 3 Baseline provides flat linear and circular indicators for
known and unknown progress. Expressive adds an active wave and custom
thickness. Linear indicators follow reading direction. Circular
indicators keep their clockwise direction in RTL. [Google overview](https://m3.material.io/components/progress-indicators/overview) ·
[Google specifications](https://m3.material.io/components/progress-indicators/specs) ·
[Direction guidance](https://m3.material.io/components/progress-indicators/guidelines)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853878514) | Baseline and Expressive examples, known and unknown progress, direction, motion, thickness, dark mode and system colors. |
| [Flat linear](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654342851) | Gallery progress fill, track, gap and stop. |
| [Wavy linear](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654342200) | Gallery active wave and flat backing track. |
| [Flat circular](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539145) | Gallery determinate arc and trackless indeterminate arc. |
| [Wavy circular](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539052) | Gallery active wave on a flat circular track. |
| [Linear colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6475246049053450777) | Author colors, theme fallbacks and host colors. |
| [Circular colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6475246049053452370) | The two shapes and independent active and track options. |
| [Expressive thickness](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15112644906293204996) | The 4 and 8 dp examples. |
| [Flat circular track](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10491303811304333906) | Transparent default and explicitly supplied track in unknown progress. |

## Findings

- The Actions gallery used the earlier caller-controlled linear builder.
  On Chrome its 40% example painted the active color and track edge to
  edge. The updated example uses the Baseline gap and stop. Existing
  callers can still use the earlier builder with its fixed-length
  indeterminate bar. [Baseline update](https://m3.material.io/components/progress-indicators/overview)
- In Chrome the 8 dp linear sample drew an 8 dp stop. The stop now fits
  the track, remains at most 4 dp and sits 2 dp from the end of an 8 dp track.
  A flat stop keeps its size until the fill reaches it. It then leaves
  one layer of paint, which keeps translucent colors even. A wavy stop
  shrinks as the active cap approaches it. On Metal, the old initial portion could
  paint a thin stripe instead of a visible dot. Both Surface shapes now
  start a positive value with a rounded cap. [Stop guidance](https://m3.material.io/components/progress-indicators/guidelines#817a3dbd-9dd5-471f-a7d0-50eae6270ee0) ·
  [Linear measurements](https://m3.material.io/components/progress-indicators/specs#d8440566-d118-4191-9b75-2e9d3cedb578) ·
  [AndroidX wave stop](https://android.googlesource.com/platform/frameworks/support/+/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/internal/LinearWavyProgressModifiers.kt#641)
- The circles in the old 4 and 8 dp Gallery examples had matching outer sizes.
  The revised samples use Google's illustrative 40 and 44 dp flat sizes,
  and 48 and 52 dp wavy sizes. A sized builder accepts 24–240 dp and scales
  the wave. Existing builders keep their default 40 and 48 dp boxes.
  [Circular measurements](https://m3.material.io/components/progress-indicators/specs#161e3828-4bee-41dd-974e-9faeb7aeb12b) ·
  [Responsive sizing](https://m3.material.io/components/progress-indicators/guidelines#5dab959b-c933-4496-8a15-cb22296029ed)
- The Gallery's authored active color measured 2.27:1 against its dark
  card and 2.79:1 on the browser's forced dark background. The dark
  sample now uses a lighter active color and a darker track. All of
  the color samples follow host colors during Forced Colors. Chrome's
  15 progressbar names now identify each operation and its content.
  The ranges stay read-only. [Contrast and naming guidance](https://m3.material.io/components/progress-indicators/accessibility)
- The original standalone sheets stretched the 4 dp stop and gap,
  overflowed at narrow widths, and left their progress out of the
  accessibility tree. The revised sheets use measured dimensions and
  named progressbar roles. Their unknown linear examples move in the
  reading direction. The track stays flat while the active shape waves.
  [Google anatomy](https://m3.material.io/components/progress-indicators/specs) ·
  [Motion and direction](https://m3.material.io/components/progress-indicators/guidelines)

## Verification

Chrome 158 WebGPU passed ten Gallery cases and 644 checks. The run
covered readable progress values, Tab exclusion, light and dark colors,
Forced Colors, Reduced Motion, and dark RTL at 260 and 320 dp with
200% text. The candidate WASM SHA-256 was
`987ac9466c61e2976d8bdf4ea089269262b5eb8bb9d76f1c8fa8f23b01bb09f9`.

Independent Chrome captures measured 10.15:1 on the dark card and
21:1 in both emulated host palettes. Apple M1 Max Metal rendered 42
Gallery frames across six profiles. Separate Metal samples verified the
4 dp starting dot from 0.01% through 1% and an empty start at 0%.
The translucent flat fill kept one layer of ink at 97%, 99% and 100%
in both reading directions.
Chrome used emulated Forced Colors. Native tests injected system
colors. Spoken screen-reader output and physical touch did not run.

The macOS workspace check passed provenance, formatting, Clippy, 1,970
Rust tests and three WASM checks. The default run skipped 24 tests.
All 21 separate Metal tests passed. The earlier multiline Gallery
regression passed five times on ARM64 with a 2,032 KiB thread stack.

## Stitch readback

The original board shows 30 captures from the tested Gallery. Chromium
checked it at 1,280, 390 and 320 CSS px. Eight detail instances are hidden
from the main canvas and keep their original IDs.

Four standalone pages passed 549 Chromium checks at 15 widths from
240 to 1,280 CSS px. The checks include dark and light Forced Colors,
RTL, 200% text, named ranges, motion and Reduced Motion. A separate
pixel check measured the fill, gap, track and stop of 12 flat lines
in the downloaded previews.

Nine original IDs returned the submitted HTML and PNG bytes. Chromium
reproduced the nine previews. The original Gallery pages use nine full
or cropped placements from fresh Gallery captures. The two full source
frames used by the four detail pages matched an independent replay of
the final build byte for byte.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `ea1dbcd92fa52e148a36054d9050423178e9222f51d137f3516b90b3fad9dfda` | `33c5477561c5bc1259e94a5c15c0e2acfe25e03bcbc23b5dbc4b3d39c3531422` |
| linear-flat | `4b719d8907f18d7203f0d653e48cc06c73c0d392ff4cb83111d75006fd9fa56d` | `94b9f9304c9739e1ff788a5325506b6f3e4d29fa56ac573e8583086da9048065` |
| linear-wavy | `c06fcbdb053548806e0596a8c2007e1de81fd92c6f7a143179acf076672bf71c` | `4ae4a3ab53321f97f5c6961fffb17ea5ba97ea93073a165941d3f5c1b62fa3e7` |
| circular-flat | `14d22c0251ee1a67607547372c6a794f793f17314f726f40bb08b7f4adab065c` | `a6228510965d3c60a60ec69c4de49ea46b215587b49be0bafd4cbde27a4508a8` |
| circular-wavy | `0fa649c57b9d4e8e08ab5943327ea5fe80905a783087235e0c179cd6543b4a2a` | `a4c0a2688f393428c874ef38a189d540b60b39fbd6de28251ddcc6c24e3658f0` |
| linear-color-overrides | `4bbf29aca5e666b19111b159440562a023be524509f19c61fdd6d1ed30223a82` | `66bfb83ad3421881cbbd3ffbb2bb33de922903ffb790dccbddb07b97aa5a3754` |
| circular-color-overrides | `adf9773792c4a803515fb697514bfd57c577014c39d8cf273ad11e6c222276fc` | `4b3cb4dfea3c9fb38fce392a00411b1bd07b6cb20fbe6da1c46618484117a3c8` |
| expressive-thickness | `359d432310b5c0a17616108fca5be0a053c68927575e4d1256125ed845ff8d15` | `78afa129925c06b3dbab40c9c7a00a41fb4be37416962463a22bdec6cd5baeb7` |
| circular-flat-track | `3f7a696a12b4994ef7292ddef002dd72f6fa24875e5371d47d3d4768f605394f` | `7994226429ab5a85235b94a4be51c62655ee3649ccf03855eeb8fd35de485e9a` |

</details>

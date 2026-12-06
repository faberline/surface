# Loading indicator

Material 3 offers two Expressive configurations, Default and Contained.
Both use a 48 dp outer box and a 38 dp active area at the default size.
Default paints Primary on the backing surface. Contained paints On Primary
Container on a Primary Container circle. The active shape needs at least
3:1 contrast against its immediate background. [Google variants and
measurements](https://m3.material.io/components/loading-indicator/specs) ·
[Google accessibility](https://m3.material.io/components/loading-indicator/accessibility)

Google recommends this indicator for a short wait. The pinned AndroidX API
also accepts a known fraction. It morphs between Circle and SoftBurst and
rotates up to 180 degrees as progress changes. The Gallery shows both that
API and a pull-to-refresh example. [Usage](https://m3.material.io/components/loading-indicator/guidelines) ·
[AndroidX determinate API](https://android.googlesource.com/platform/frameworks/support/+/428942a35fedec39ca7253a473a2ec3be06f614c/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/LoadingIndicator.kt#100)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853880769) | Both configurations, the shape cycle, motion settings, size, light and dark, narrow RTL layout, determinate progress, system colors, and refresh. |
| [Default](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539238) | Actual 24, 48 and 240 dp Gallery captures. |
| [Contained](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539331) | Actual Gallery captures at the same sizes with the round container. |
| [Determinate](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7732828056208792452) | Named progress ranges with the corresponding contours. |
| [Custom colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7119388415741117638) | Default and authored colors in light and dark. |
| [Pull to refresh](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=3189539430836644884) | Hold, cancel, release, refresh button, keyboard focus and completion. |
| [Forced Colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13336489574922405048) | Browser colors and the reduced-motion pose. |

## Findings

- The main Gallery motion already uses the seven AndroidX contours. In
  native Metal, the caller-controlled phase used to produce only four
  distinct shapes at the seven step boundaries. It now draws the same seven
  contours as the timed API. Its normalized phase wraps without a visible
  jump. The caller-controlled API still reserves only the ID that the caller
  supplies. The retained animation keeps its 650 ms shape interval and
  independent 4,666 ms rotation. Reduced Motion keeps a still pose and stops frame
  requests. [Shape guidance](https://m3.material.io/components/loading-indicator/guidelines#d8a820ad-c859-4e3e-b12f-fe8e6d246c95) ·
  [Pinned AndroidX animation](https://android.googlesource.com/platform/frameworks/support/+/428942a35fedec39ca7253a473a2ec3be06f614c/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/LoadingIndicator.kt#380)
- The four determinate progressbars used appearance labels in Chrome's
  accessibility tree. They now name their example operations. The visible
  captions still describe the four color samples. Forced Colors uses
  CanvasText for Default, and ButtonText on ButtonFace for Contained. The
  Gallery also uses those system roles in the custom samples while Forced
  Colors is active. [Naming guidance](https://m3.material.io/components/loading-indicator/accessibility#8aee0a61-d3d3-40c9-a942-b3d1c8e01d58) ·
  [Contrast guidance](https://m3.material.io/components/loading-indicator/accessibility#06677b1c-959f-48c4-ba61-99489909a2ac)
- The refresh demo used to show 0% progress during a horizontal or upward
  drag, and after a downward drag returned to its origin. It now shows
  progress only while the user pulls down. Releasing at the 64 dp threshold
  starts one request. The refresh button remains available to keyboard and
  pointer users. [Pull-to-refresh guidance](https://m3.material.io/components/loading-indicator/guidelines#7b5283d5-a353-4045-83a8-793efbed8b52) ·
  [Refresh button guidance](https://m3.material.io/components/loading-indicator/accessibility#e998472e-7184-46d7-854d-ee827d523733)
- The original standalone refresh sheet used static text for the refresh
  controls. The original Forced Colors and refresh sheets also lost the
  active shape on a light forced-color background. The revised sheets use
  system colors, named progressbar roles, and a working refresh button.
  The determinate and color sheets use the corresponding Surface contours.
  Their ranges are read-only.

## Verification

Chrome 158 WebGPU passed six Gallery cases and 718 checks. They covered
the cycle, Reduced Motion, keyboard focus, dark RTL at 320 dp with
200% text, 10%, 50% and 90% progress, and refresh. Four progress samples
used the supplied system colors in both light and dark emulation. Their
active shapes measured 21:1 against the immediate backing. The tested
WASM SHA-256 was
`15dc356a6e3b6d8b2a6f863422760f1115d40e3b6b9259c5535895164afdee9e`.

Independent Chrome checks sampled 70 Gallery frames. Apple M1 Max Metal
rendered 55 main Gallery frames, 22 supplementary system-color and compact
frames, and 28 frames of the manual and timed shapes. The independent
pixel checks measured at least 5.56:1 for the tested active shapes.
Chrome used emulated touch and Forced Colors. The native tests injected
system color values. Physical touch, OS color delivery, and spoken
screen-reader output did not run.

The macOS workspace check passed provenance, formatting, Clippy, 1,967
Rust tests and three WASM checks. The default run skipped 24 tests. All
21 separate Metal tests passed. The earlier multiline Gallery regression
passed five runs on ARM64 with a 2,032 KiB thread stack.

## Stitch readback

The original board shows 31 captures from the tested Gallery. Chromium
checked the board and the six detail links at 1,280, 390 and 320 CSS px.
Stitch hides six detail instances on the main canvas. Their original
IDs still return the updated files.

The four standalone pages passed 207 Chromium checks from 240 to 1,280
CSS px. The checked states included 320 px RTL with 200% text, Forced
Colors, Reduced Motion, progress ranges, and refresh by touch, pointer
and keyboard. The test recalculated 38 determinate contours.

All seven original IDs returned the submitted HTML and PNG bytes.
Chromium reproduced all seven previews from the downloaded HTML.
The three Gallery pages embed seven placements from fresh captures.
The final Gallery build reproduced all 37 embedded Gallery images byte
for byte. The replay used 433.2 ms for the wide light frame.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `975b95a8cc6af02964b7deda44cb39dad6e7142a26a6aed04c6e77c241c58f8e` | `c7e74f36e393ba37dc94e2b3680a522b4074b0e4131dc7aa765a08519d7800ff` |
| default | `dc15e52eb84191cb8bb7fa92c4d42a8cefe925890c26434d9448a63bf006964d` | `2fae5e1fea0df29b4972baca4acd09c77ee7eac3b7b15a932e46bf921949ef48` |
| contained | `64f3d57e6cc90e22f4947f06d653b789deed46c6857ec7023fd4445ddf793f92` | `18fef47eedd49aea73e22f0fc63122068e3e146a9f8b204f25cf5bda72fcb0f2` |
| determinate | `1035952093bb56fb1d8657190cc5d8fc936ea3c65845ec3ec19988a23ac7ce20` | `0f5440d05a81226bbbb869741e4653ef602f206563752f90cb7a6fff6335eab4` |
| custom-colors | `1431ad79b2ade4911727accdb47fbda6340c37c4fc799188c412072e58615694` | `f9831a8b4908edadb257a69f53255117433737bea1b3037c3a68dccb101419f3` |
| pull-to-refresh | `7aab44e93989e52dd26443c088298200a31281438f54c5f642be96914bd4177a` | `afbd3fba4f419635948450a09ea624985b0ae83422b0754815ebed6c9e5c743b` |
| forced-colors | `bc2141f71e01414b5c9515fddef09c60b7592f974da8426a2275a551ad05fb94` | `949dbddde0c8f0933f70bae22488441c7cc6f12002a27c14cdcd876f1f3d54cd` |

</details>

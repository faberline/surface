# Switch

Google specifies one current switch with three icon configurations.
A switch can use no icon, an icon only when on, or an icon in both
states. These configurations share one set of tokens. Standard and
Expressive have separate Fast Spatial settings and share Fast Effects
for the handle color. Surface uses Standard Fast Spatial.
[Configurations](https://m3.material.io/components/switch/specs#803dc934-1893-4c31-a1a6-a15d80ed849f) ·
[Motion](https://m3.material.io/styles/motion/overview/how-it-works#947e5ca1-6366-4683-948c-9ee38adf5a42)

The track measures 52 × 32 dp and has a 2 dp outline when off.
The handle measures 16 dp when off without an icon and 24 dp when on
or displaying an icon. It grows to 28 dp while held. Icons measure
16 dp. The 40 dp state layer follows the handle. Its hover, focus
and press opacities are 8%, 10% and 10%. The Secondary focus ring
uses a 3 dp stroke with a 2 dp gap. The default target measures at
least 48 × 48 dp.
[Measurements](https://m3.material.io/components/switch/specs#f860b994-be1f-4437-8c95-fd5af132293b) ·
[State tokens](https://m3.material.io/components/switch/specs#3708644e-b4d7-4237-bb0a-7afeeae4a9b0) ·
[Touch and keyboard](https://m3.material.io/components/switch/accessibility)

## Stitch screens

| Original screen | What it shows |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168368926) | Three icon configurations, interaction, compact layout and system colors. |
| [Off](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835276907) | The 16 dp handle and outlined track. |
| [Off with icon](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835274876) | The 24 dp handle and visible off icon. |
| [On with icon](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1497380704040539667) | The selected-only icon configuration. |
| [Disabled off](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835276873) | The muted off position. |
| [Disabled on](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1301110558835274842) | The muted on position. |
| [Qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8320981784039537890) | Live keyboard, pointer and touch examples. |
| [Motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11339629092029261763) | A static sequence for movement, reversal and Reduce Motion. |
| [Native Forced Colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=4580573909553534488) | SelectedItem, Canvas and GrayText roles. |

## Findings

- Google marks the handle elevation and shadow tokens as deprecated.
  The previous Gallery still showed a Level 1 shadow. The handle now
  uses a flat fill. The homepage convenience switch also follows the
  off outline and the 16 dp off handle.
  [Current component token data](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.33b1b2925d9ff561.json)
- Logical focus used to leave a keyboard ring and tint after a mouse
  click or touch release. The ring and focus tint now follow keyboard
  and assistive input. An assistive focus request on the already focused
  switch shows the ring without changing the value.
  The held handle grows to 28 dp. The press wave stays in the handle's
  40 dp state layer. The handle color uses the shared Fast Effects
  spring. Reduce Motion settles the color and uses a steady press tint.
  [Input feedback](https://m3.material.io/components/switch/accessibility#4c6bc107-2848-4bae-9fed-ac3980908e38) ·
  [Fast Effects](https://m3.material.io/styles/motion/overview/specs#1b299695-5822-4738-ae56-ef9389b412d2)
- At 320 × 240 dp with right-to-left layout and 200% text, the old
  scroll region was 16 dp high. The whole page now scrolls on a short
  or compact viewport. In a larger viewport, users can scroll the
  switch list below the controls. A vertical gesture can scroll
  without changing any switch value. The long mobile-data row
  exposes its full visible label as its accessible name.
  [Adjacent labels](https://m3.material.io/components/switch/accessibility#6582033b-920d-405c-9c4b-ee3cd06e27f9) ·
  [Label in Name](https://www.w3.org/WAI/WCAG22/Understanding/label-in-name.html)
- In Forced Colors, the old disabled on switch shared the enabled on
  palette. Both disabled positions now use GrayText for the label,
  outline and handle. They use CanvasText if the host omits GrayText.
  Handle position still conveys the on or off state. The enabled on
  switch uses the host SelectedItem pair when available.
  [CSS system colors](https://www.w3.org/TR/css-color-4/#css-system-colors)

## Verification

- Chrome WebGPU passed six Gallery cases and 970 checks. It used
  WebAssembly SHA-256
  `4b2d1e3e5edc4ef7af6d00283ab53822c548c5e7076f4cedbae9e57d6c8ccf17`.
  Another 49 visual and interaction checks used 86 Chrome captures
  and the corresponding native replay. A held touch colored the near
  side first. Both sides reached the press tint within the 40 dp
  circle. Light and dark Forced Colors showed GrayText on both disabled
  positions. At 320 × 240 and 320 × 500 dp, a vertical touch gesture
  reached the last row without toggling a switch.
- The M1 Max headless Metal Gallery used SHA-256
  `512ce0cad0299d7888983bd166a96203f2a1d5b03f921fdacb24146bcab2ce5e`.
  It captured 25 frames in five profiles. A direct Runtime replay drew
  another 64 mouse and touch frames and repeated the two short-window
  scroll tests. After a mouse click, explicitly requesting focus on
  that same switch restored the Secondary ring in Chrome and Metal.
  Its checked value stayed the same. Chrome used trusted emulated touch.
  Metal used direct Runtime events on a physical adapter. Physical
  touchscreen input, Windows device behavior and spoken screen-reader
  output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 2,004
  Rust tests and all three WebAssembly checks. It skipped 24 tests.
  The separate Metal suite passed 21 tests on the physical adapter.
  The 2,032 KiB ARM64 editor stack check passed five runs.

## Stitch readback

Five details use wide and narrow captures from the final Gallery.
Their track measured 52 × 32 dp at both sizes. The details passed
620 checks across 55 profiles. The qualification and Forced Colors
studies use working controls. The motion study uses system colors
when requested. The three studies passed 4,739 checks.

The overview shows 23 crops from the verified Gallery. It fit 1280,
390 and 320 CSS px. Mouse and Enter opened all ten links at every
width. The eight detail screens are hidden on the canvas and stay
available by their original links. Their HTML and PNG matched when
read again after hiding. Chromium reproduced all nine previews
from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `2619803a5d65cd7363b1fb96efc7772918eebd87ee20f5a9e3b16bc411c6f3ef` | `8e23f99502a9074604910a0a6ae8ed14e57adf1f4de98cb26f552560b8543c94` |
| Off | `29d71015578c2e99ca4817d6ae9d2be981e9438bfe0683d07b13b13350e98f2f` | `868617f5727c88dd5e1c5b7291b620816c238619b7b511b6e251dce7c1a6c2aa` |
| Off with icon | `f23f5857a940ef6cffd2b6d7bf36f469846c5565b55cb21df34c0bcf5185a10b` | `36bfa5d3a3999e38b45c62933be88cd268baae64a532bb0fc461b713e5083a72` |
| On with icon | `5833656c40428241df80931d2ce52a2b9c9365daa562dde4df6c2573c4bf4046` | `59ea53eac0ed8a2ae21446d1dc6e74d9311aa2e3bb82cf05c8b117a581b5a0d6` |
| Disabled off | `b8dcb91ab2ac6afb3b454da228fa797f89097047098bff440b00d417378ca2a2` | `3a3cfd2654bf328869aa7d783a45d3e0f83cd1d4e4a728314f4370a54524f0a7` |
| Disabled on | `ce574f4b6d9b218f42b0d6e07ec8bebaecced4c6833031d92d50834ff2c7c157` | `b9bf363f70c0f3508e30a5ee17e132a27e5d8109e766571798a7f6a97729f755` |
| Qualification | `a05fcf8055f0afa6b9467037ee43e3a5f4bbea30761c3fd0bd8a9b809d5d7323` | `c5e7aa456214ee354975467c28b6cfb4ccb1bbbea7c803e84dc4743cf489d17a` |
| Motion | `8e459be646eae41d14bbfdae750ef1606a0479c0922ad1e5bebfe45d7ec000bd` | `f481b460b2c8e3793d9607b9140e5302dc93fbd9480f264d9c659b5db121dd7f` |
| Native Forced Colors | `7ad90ab67ed6b6f593df159e9839af17d562e1fc3fa6521a60dac7aa53a32fd6` | `18e9b7383ab7937982c768cdb089b431702c20cc4b760e20f537a3e48a9756ed` |

</details>

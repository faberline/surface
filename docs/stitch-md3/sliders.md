# Sliders

Baseline uses the horizontal Extra Small slider. Its track is 16 dp
thick and the resting handle is 4 × 44 dp. Baseline also supports stops
and two-handle ranges. Google lists the centered Baseline slider for
the web. Expressive adds Small through Extra Large, vertical forms,
and optional track icons on the three largest Standard sizes.
Google recommends horizontal ranges.
[Styles](https://m3.material.io/components/sliders/specs#cba2ecd7-b886-4c30-bb49-32d6a2b65ec8) ·
[Configurations](https://m3.material.io/components/sliders/specs#58ee99ee-6c3d-4fa6-a2ae-4d3c11d05b68) ·
[Range guidance](https://m3.material.io/components/sliders/guidelines#063d481f-4724-4f9a-a580-2b98207359fe)

| Size | Track | Handle length | Outer track corners |
| --- | ---: | ---: | ---: |
| Extra Small | 16 dp | 44 dp | 8 dp |
| Small | 24 dp | 44 dp | 8 dp |
| Medium | 40 dp | 52 dp | 12 dp |
| Large | 56 dp | 68 dp | 16 dp |
| Extra Large | 96 dp | 108 dp | 28 dp |

The track leaves 6 dp beside the handle. Its inner corners are 2 dp.
The end stop is 4 dp. The target spans at least 48 dp. The vertical
form keeps its minimum at the bottom. The horizontal form reverses
the physical ends in RTL. Each range handle has its own accessible
name and value.
[Measurements](https://m3.material.io/components/sliders/specs#2bd5bf17-77fb-4e1f-81ce-b3a105d63bff) ·
[Logical direction](https://m3.material.io/components/sliders/guidelines#70a70b78-c033-4a0b-85f7-43ed8696d138) ·
[Accessible names](https://m3.material.io/components/sliders/accessibility#85d82637-a93c-4052-b398-a335a6ca6884)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161594635) | Baseline, Expressive, input states and adaptation. |
| [Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793553097) | Five sizes, stops and the disabled slider. |
| [Centered](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142570298) | Positive and negative values fill from a neutral point. |
| [Range](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793554034) | The two separately named handles, limits and stops. |
| [Vertical Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793556256) | Bottom-to-top values and an upright value bubble. |
| [Vertical Centered](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793555319) | Neutral point, negative and positive values, and RTL. |
| [Inset icons](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12791474751142568139) | Horizontal and vertical Standard in Medium, Large and Extra Large. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17548102166599129216) | Responsive, operable specimens with native names, values and system colors. |

## Findings

- In the original Gallery, press, pointer release and keyboard focus
  all kept the same ring, narrow handle and value bubble. Keyboard
  focus now paints the Secondary ring. A held pointer shows the
  value and the 2 dp handle. Release and cancellation bring back the
  4 dp handle. The Extra Small and Small focus ring measures
  20 × 64 dp with a 4 dp stroke.
  [State illustrations](https://m3.material.io/components/sliders/specs#0ead3403-84ad-4d39-abb6-46400f9515a8)
- The value bubble was 9 dp from the handle. It now sits 4 dp away.
  Its regular 14 sp text has a 20 sp line height and 0.5 sp tracking.
  The horizontal bubble grows with enlarged text. The vertical
  layout keeps it upright and puts it at the logical trailing edge.
  The handle has no elevation.
  [Measurements](https://m3.material.io/components/sliders/specs#2bd5bf17-77fb-4e1f-81ce-b3a105d63bff) ·
  [Value tokens](https://m3.material.io/components/sliders/specs#ed715338-b9b5-4971-ae5f-50d705e62b9e) ·
  [Android style](https://github.com/material-components/material-components-android/blob/2dd36cdd89691898e72f118cf2fd6bc430f606b7/lib/java/com/google/android/material/slider/res/values/styles.xml#L55-L84)
- Holding Space with an arrow used the ordinary increment. The chord
  now uses the same larger interval as PageUp and PageDown. Space
  release and loss of focus clear the chord. RTL still reverses
  Left and Right. Range handles remain inside the limits set by their
  peers. The Gallery home volume uses the current Baseline Extra
  Small style and keeps its five-unit stops. Its value stays visible
  next to the slider.
  [Keyboard demonstration](https://m3.material.io/components/sliders/accessibility#f614609c-43c9-468c-a517-4d17628201d8) ·
  [Keyboard guidance](https://m3.material.io/components/sliders/guidelines#b68a918e-86a2-4ff8-8eb3-d5cd875fbdf0)

## Verification

- The Chrome WebGPU Gallery runner passed all 20 cases and
  1,733 checks. It covered continuous and stepped values, keyboard
  and pointer input, emulated touch release and cancellation,
  disabled controls, 320 dp dark RTL at 200% text, and browser
  system colors. After touch, Tab moved the Runtime focus and
  restored visible keyboard feedback while the browser kept
  focus on the canvas.
- Independent Chrome WebGPU runs captured 102 frames from WebAssembly
  `e87832381cc21a794ab8374c73c502751cdcc2ec438a8b700575538f5f1aa1d2`.
  Both the canvas and the projected browser accessibility controls
  accepted trusted key events. Space + Right changed 0 to 10. The
  next Right key after release changed 10 to 15. Pixel probes checked
  the 4 dp stroke all the way around the Extra Small and Small rings.
  The home rail kept the existing five-unit pointer steps.
  The Chrome runner waited for the rendered accessibility update
  after Home. In the prior Gallery, an ordinary arrow sent before
  that update also left the value at Home in all five probes.
- Apple M1 Max Metal rendered 80 native Gallery frames from
  `c93d8cbea6b360f063047978831940a7576e839c28bfa72ad8316d082a64e815`.
  A separate headless macOS AccessKit check read the home, Standard,
  disabled, Vertical and Range controls. It verified names, numeric
  values, value text, orientation and the disabled state. It set the
  Range lower end above its peer and read back the clamped value.
  Another 112 input samples used direct Runtime events.
  Keyboard input produced the same 0 to 10 to 15 progression with
  both normal and reduced motion.
  The final rebuilt binary
  `0696b0ca5618f6b17fd4344caa60c90dc4fc90f5d1c184cf0a4b5d0c6229fcd2`
  reproduced all 80 images and 112 samples exactly.
  Physical touch, foreground macOS key delivery and screen reader
  speech did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,993 Rust tests and three WebAssembly checks. It skipped 24
  tests. The separate physical Metal suite passed 21 tests.
  The bounded 2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original family overview has 30 exact crops. Chromium reproduced
its 2,560 × 6,700 PNG from the downloaded HTML. At 320, 390 and
1,280 CSS px, the seven detail links and three Google links worked
with mouse and Enter.

The six Gallery details use complete frames from the passing browser
run. Chromium independently redrew all seven updated details.
The six Gallery pages passed 36 screen and print profiles and 24
hover comparisons. Pixels outside their embedded frames matched
the original pages.

The system colors detail has separate native controls for the range
endpoints. It passed 731 checks across 27 environments and 20
widths. The checks covered keyboard, mouse, touch, RTL, 200% text,
and both light and dark system colors.

The canvas shows one Sliders overview. The seven hidden details
retain their original IDs and can still open from that board.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `10474328130161594635` | `705a4e2aa293502c9d618cf5893a115b810a17a714d5e4760afb4dbf06d345fb` | `73171ada8f6ad927be6e836a6747211948dce4d09fba2b1b065d98680671a805` |
| `5026214289793553097` | `a2b131cc56ce3af3a57e79cd96252729ec2448a1181bf8da1b5cf3b27ed08561` | `db060b4898e3dafbfab9ea906f3aa659c17b9b5202a6263596f831f53d688102` |
| `12791474751142570298` | `4c8466446eda46d88ad38fdfbbde09b2a277887aa73f8a4b51b51ad0453609dc` | `35b47ce3f3600f673db2855e555e339a27df96f78924e1271a60a14027e2c35f` |
| `5026214289793554034` | `a837155803ecee69c65ff7c64938929bc1c76e9a65cff47307f360dcdcc41b1d` | `53e0ddc8a977769629f899ff54e839e0d79d5dfdefb581fe5d68dca9398b2933` |
| `5026214289793556256` | `218e648baa2b315ef42c1d08e3c94fda34ceeaf3a94f3eab4c531f49405c91f1` | `964a3183b8be250ad3d36702044155448ae43e3ce2a8cfca65d6fed6aa6e8616` |
| `5026214289793555319` | `5962a282f70409e6cc9b99d1881ce2c1c0be3400e272320a069ba913b0c4f486` | `432d58d57365b462eaf11a12d1857ddab79abafe6f522c97a981e5380e23a7e9` |
| `12791474751142568139` | `bc76448581e654c94d17c748ccccfc62fa7190dc61ef30cc86c43331555149e2` | `f2ce322a4befbae6eab45239e9384330be042a73053c7a1ccd4c3807658eeb64` |
| `17548102166599129216` | `ac23d369eacfa1a39993f8560752e5a92b210a7b586ff744655161093e3562a2` | `40822e8b2ba4ad3b4e6365b0c00ff834f6fae31518b6c273f4c5f0c56e6e25aa` |

# Icon buttons

Both sets have commands and controlled toggles. They offer Standard, Filled, Tonal and Outlined colors. Baseline uses a small round face. Expressive adds four sizes, a square shape and narrow and wide faces. [Configurations](https://m3.material.io/components/icon-buttons/specs#ba6d673c-c316-4a7f-a9cf-0fa9688303ab)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649412050) | Gallery captures of both sets and their states. |
| [Filled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432512813) | The extra-small narrow command with a 48 dp target. |
| [Outlined](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561535700) | The medium and extra-large outlines and square corners. |
| [Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561535607) | The large narrow Standard command. |
| [Disabled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561535514) | The transparent face and disabled Standard glyph. |
| [Tonal toggle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5528043623561539517) | The off and on shapes, artwork and focus. |
| [Forced Colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=9654658551356659556) | Interactive light and dark host colors, including disabled ink. |
| [Qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=9128640474480863958) | The fifteen Expressive sizes and widths, state paint, focus and 200% text. |

## Findings

- The fifteen Expressive footprints, corner radii, outline widths and color roles agree with Google's current table. On Web, Android and Compose, Expressive Fast Spatial uses stiffness 800 and damping ratio 0.6. The equivalent Standard motion scheme uses different values. The visual footprint grows from 32 to 136 dp in height. The minimum target stays 48 dp. A toggle switches its resting shape and uses separate outlined and filled artwork. [Dimensions and corners](https://m3.material.io/components/icon-buttons/specs#55452e15-d6a1-4d12-8c7d-dc4f12529405) · [Current token table](https://m3.material.io/components/icon-buttons/specs#5309610a-4515-44f9-830d-880e2a2240a2)
- The original Baseline glyph grew with text. It now keeps its 24 dp size on the 40 dp face. Disabled Baseline glyphs use 38% On Surface. Filled and Tonal faces and the selected Outlined face use 12% On Surface when disabled. Standard stays clear. The disabled Outlined command and off state retain a 12% On Surface border. Expressive keeps its published 10% disabled fill and Outline Variant border. [Baseline token table](https://m3.material.io/components/icon-buttons/specs#f4224ada-d43f-4037-ad8b-b45538cac0d4)
- Both sets originally showed keyboard paint after pointer input. Keyboard and assistive focus now show a 3 dp Secondary stroke at a 2 dp gap. Forced Colors uses CanvasText for the stroke and GrayText for the disabled icon when the host supplies it. Baseline uses a bounded press ripple at 10%. The Baseline Outlined focus state uses 8%, and the command and off toggle use On Surface for the pressed glyph and ripple. [State layers](https://m3.material.io/components/icon-buttons/specs#f802f078-91aa-4aeb-b8a8-dd9bee7afe5a) · [Keyboard access](https://m3.material.io/components/icon-buttons/accessibility#f8fb479c-ee75-4441-a786-721a4d10f5b3)
- The old Gallery Filled toggle stayed off after activation. It now changes state. The Baseline comparison offers four commands, toggles and disabled examples. Each toggle reports a stable action name and its selected state. Enabled examples show hints. The selected star shows a hint to remove the star. A visible keyboard tooltip keeps priority while a pointer hovers over another control. A pointer press changes the focus mode. [Icon labels and hints](https://m3.material.io/components/icon-buttons/accessibility#05112ac1-b23d-4611-bc90-81c219f56542) · [Toggle artwork](https://m3.material.io/components/icon-buttons/guidelines#41ab76ac-c461-4f62-9532-a0075ceed78d)
- The original forced-color and qualification sheets could neither take focus nor activate. The original qualification sheet also overflowed by 20 px at 240 CSS px. The revised sheets have operating controls. They show the keyboard ring, pointer feedback, canceled presses and separate toggle states. The forced-color sheet uses the system colors when the browser enables them. [Icon and background contrast](https://m3.material.io/components/icon-buttons/accessibility#4eb7f2af-4460-41c5-a822-7bdecd9dcc03)

## Verification

The two downloaded standalone pages passed 166 Chromium checks at 19 widths from 240 to 1,280 CSS px. The checks exercised keyboard, assistive focus, pointer input, emulated touch and cancellation, RTL, 200% text and light and dark system colors. Chromium reproduced both downloaded previews byte for byte.

Chrome 158 ran five Gallery browser cases and passed 722 checks on Apple WebGPU. They covered the four appearances, keyboard and assistive focus, held keys, controlled toggle states, pointer cancellation, disabled controls, Forced Colors and a 320 dp RTL viewport at 200% text. The tested WASM SHA-256 was `68956077e51800867d7c2c75c253a42eb2c6540a8a39b49bdc32ecbcc13f06f1`.

Independent Chrome probes captured 82 Expressive states, 180 Baseline states, 27 timing and tooltip states and 10 board context views. All 80 resting Baseline examples drew a glyph. The Standard command and disabled views had been blank in the first comparison build. The replacement glyph registered 226 device pixels at 2× across five profiles. At 46 ms, the Baseline press changed the near sample while the far sample kept its rest color. By 300 ms, both showed the press layer. The Outlined glyph used On Surface only while held.

Apple M1 Max Metal verified the replacement glyph in five Gallery profiles. Earlier native runs with the same component code captured 220 Gallery frames and 135 input phases. They measured the Baseline star at 20 × 18 device pixels at both 100% and 200% text. Chrome emulated touch and Forced Colors. Physical touch and spoken assistive output did not run.

Both initial Ubuntu checks reproduced a stack overflow in the Gallery multiline-editor test. The first pressed-glyph binding made every node 32 bytes larger on ARM64. The revised binding uses the existing paint flag byte and reads the press ink from the face. The rebuilt Gallery WASM SHA-256 was `4c37ab1a97452dd5610360c93ea41b6fe161ba04f9ae90864e16c748a40e9fb9`. Its five Chrome cases again passed 722 checks. The 33 board captures and seven detail placements reproduced the published image bytes.

The macOS workspace check passed provenance, formatting, Clippy, 1,964 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 separate Apple M1 Max Metal tests passed.

## Stitch readback

Stitch shows one Icon buttons board with 33 Gallery captures. Seven hidden detail instances retain their original screen IDs. The live Button groups board extended into the reserved slot. The Icon buttons board sits 180 canvas units below it. All 324 other instances retain the values read immediately before this layout update.

Chromium checked the overview and five Gallery detail pages at ten widths from 240 to 1,280 CSS px. Stitch returned the submitted HTML and PNG bytes for all eight original IDs. Chromium reproduced all eight previews from the downloaded HTML. The seven links on the board point to those detail IDs.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `fa5438af5b6386a44f608729efbb6d503df99ba54f3f9a4d43e9504b0a2c9d3d` | `963a21474e9b7640f99b0b00964e41630759231fdbf0872eaa10d78786a58e2b` |
| filled-command | `fc21c0ceddf180728a04b16979601aedc06832921c880d0b3506dc2ed03d3a06` | `e13189dba82e0c0a6f1bac20db18a209f8706780ba8e588f9bf4d4acb68a0654` |
| outlined-command | `77255cc369daad7ecbf1bfa7ed08cb01e031713840b54210a2b5c730b5b371e2` | `b4b751757762bf8e95252e62f4fd7b2103ae40ee11f33f86c6dc4333ae8cc0bb` |
| standard-command | `39924c0f4b1c845ec48a6ffd2dbd4ebc3c58f1e392ca1cc37b97c75e64eb4b6b` | `9f46952389b6e5413aed90d5260265d4a74f9937ec237dae1fe2082b82238281` |
| standard-disabled | `40f48f33741da410568a6a439895acd95bcfa4775beb7dec0163fda6c92d8689` | `05bfc8b2a3616e1fbe4f22544e31a6f50a9e01afe00b84297fc501833268cb69` |
| tonal-toggle | `93bd94c2d648d38c41e1b06690068323c29f5b5ca9fd173b3fd754062754b881` | `1738c1d3f9735f8c95a07851e65ace95d1e2f9ad274ce655e0079310e191df1a` |
| forced-colors | `93a2a1b7c5288af77fc4eaa2c9ff44e83d382c442cf269fd23cd885f4fdc406a` | `fc4e02cf2f0176f1222b1529b45386512ba55441cf39f58f15332388e583f8f0` |
| qualification | `bb987e444e2a968add785d1d9de83355fe99af612800b0f02c4c0e5085930ea2` | `2293fa2ab5abf22ee2465ab71b2a14af4ad77b40f6843e63230d01b29006396c` |

</details>

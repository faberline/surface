# Extended FAB

The extended floating action button gives a screen a primary action with a visible label. This Gallery implements the Small, Medium and Large Material 3 Expressive versions. Google lists the previous Baseline design as a 56 dp face with an 80 dp minimum width, a 24 dp icon and Label Large type. Google recommends the Small Expressive version for new designs. [Overview](https://m3.material.io/components/extended-fab/overview) · [Baseline specifications](https://m3.material.io/components/extended-fab/specs#fa0c1ddc-9cf6-4c9f-ae07-8bf386e60e9e)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649409249) | Three sizes, six palettes, text-only and icon layouts, focus, motion and system colors. |
| [Primary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548049408) | The Primary palette and On Primary content. |
| [Secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963484230) | The Secondary palette and On Secondary content. |
| [Tertiary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963485091) | The Tertiary palette and On Tertiary content. |
| [Tonal primary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963486813) | Primary Container and On Primary Container. |
| [Tonal secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963487674) | Secondary Container and On Secondary Container. |
| [Tonal tertiary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963484439) | Tertiary Container and On Tertiary Container. |
| [Text only](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963485952) | The label can serve as the entire action. |
| [Lowered](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432512437) | A Surface option with a reduced shadow. |
| [Press ripple](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18338176632130928718) | Bounded pointer feedback during the press and release. |
| [Size and visibility motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=3186285836576373120) | The expansion, collapse, entrance and exit storyboards. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17981530997207419845) | A keyboard and pointer example with host colors and an inactive state. |

## Findings

- The Gallery's Expressive face heights are 56, 80 and 96 dp. The respective corner radii are 16, 20 and 28 dp. The icon sizes are 24, 28 and 36 dp. The logical side padding is 16, 26 and 28 dp, with 8, 12 and 16 dp between icon and label. The label styles are Title Medium, Title Large and Headline Small. The original system-color draft used smaller icons and one shared text and spacing style. The revision uses the three sizes and tests the host palette with real keyboard and pointer actions. [Expressive measurements](https://m3.material.io/components/extended-fab/specs#7ec96133-ea4b-4177-ad11-c227699ba570) · [Current token set](https://m3.material.io/components/extended-fab/specs#9a9222ac-d141-406f-bbe7-2154ce44d58d)
- The standard shadow follows the current 3, 4, 3 and 3 elevation levels at rest, hover, focus and press. The three filled and three tonal palettes use their corresponding foregrounds for the 8%, 10% and 10% state layers. The Gallery also shows two Surface options for application use. One lowers the shadow. The other disables the action. [Color styles and states](https://m3.material.io/components/extended-fab/specs#a46ef8f3-fd2c-4f83-acee-daca46c485a0)
- A first pointer activation originally showed the keyboard focus outline in Chrome and native Metal. The active control now keeps its logical focus. Keyboard or assistive focus controls the 3 dp outline, its 2 dp gap and the focus layer. The renderer uses the same focus state for the face and its descendant clip when a control changes corners on focus. The Gallery now places the primary action immediately after the header in the focus order. Its visual placement stays anchored at the edge of the page. [Initial focus order](https://m3.material.io/components/extended-fab/accessibility#f80b5ed2-c167-4089-9489-1f0f7190bebe) · [Expressive state examples](https://m3.material.io/components/extended-fab/specs#8fda5b79-238d-44a8-9ec6-cfd4e41b4343)
- The narrow dark right-to-left recording uses 200% text and a long Chinese label to test accessibility. The label wraps inside the expanded face so it remains readable. Ordinary layouts use a short action label on one line. The same accessible action stays available through the icon collapse. [Label guidance](https://m3.material.io/components/extended-fab/guidelines#3b8de927-3000-4eb3-855a-c3dfba261713) · [Transforming on scroll](https://m3.material.io/components/extended-fab/guidelines#eeafcf33-f245-474b-a69e-68a51c9f3eef)

## Verification

Chrome 158 ran the release Gallery with Apple Metal WebGPU. Nine browser cases passed 759 checks. They covered all six palettes and three face sizes, pointer and keyboard focus, accessible activation, disabled behavior, collapse and reveal, the bounded touch ripple, Reduce Motion and Forced Colors. The narrow case used 320 dp, right-to-left layout and 200% text. The tested WASM SHA-256 was `b0a8c9605e8a15306361912f3fbd243a420a6d08c1d8db1e315f921d91f68c0c`.

Separate Chrome captures recorded the press ripple near the touch point at 46 ms, across the rounded face at 300 ms and fading after release. Five headless native profiles on Apple M1 Max Metal rendered 40 Gallery frames. Ten further native frames and 12 Chrome frames checked focus cues. They covered pointer-only input, keyboard focus, a switch back to pointer input and the accessible focus and activation paths. The checks supplied the native host palette and simulated touch in Chrome. Physical touch and spoken assistive output did not run.

The downloaded system-color example passed 80 browser checks at 11 widths. The motion storyboard passed 217 checks at 12 widths. The checks covered the responsive examples, both host palettes and touch in Chrome. The motion board showed all 16 frames at each tested width.

The macOS workspace check passed provenance, formatting, Clippy, 1,960 Rust tests and three WASM checks. It skipped 24 tests in the default run. All 21 separate Apple M1 Max Metal tests passed.

## Stitch readback

The project shows one Extended FAB board with 33 captures from the tested Gallery. Chromium checked the board at 1,280, 390 and 320 CSS px, and checked links to all 11 detail IDs. The 11 detail instances are hidden on the project canvas. Their original resources still return both files.

All 12 original IDs returned the submitted HTML and PNG bytes. Chromium reproduced each PNG from the downloaded HTML. Eight detail pages embed full Gallery frames. The press detail embeds four measured ripple frames. The final Gallery build reproduced all 33 overview source captures and all eight full frames byte for byte. The first text-only replay captured a one-step color change in the settings chip as it animated. A repeat reproduced the full frame.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `7a6cb3b1fe8c632801607c01761902e9e5b5715bb2a54a31e7af8f4ca195e61b` | `441b77cb73ff5182d623fc9751c8acc730ad4a24520f440425f3cc60da3e7408` |
| primary | `0ae99d86047134571bffe06ccd79a2ad65ebeeea99f5f55a6bded58168ff0e70` | `8f50c6b81877a5a28ab2feed0f46abcc7912a48c679adcc1cbf073772a6f184d` |
| secondary | `4a05e6c4b4e0f00e661b1bab8ab637f15aca5fdfb8af8a44d06d8fb527abf10f` | `9cde5a9983d03333cb9bbca5f49650eebf080f904585ec89c0c91ec7af53059f` |
| tertiary | `b8565117e0afc973da4d60ecc099285dee8fd5cc19a95818c74a41151ea56926` | `be3c148c1e68fd7c29d97f8ef73028f53f4d3601ab52a9f50c3f51cd7b9727ce` |
| text-only | `18f9a3fe081c5320de54047f57eadf671149a62bbcb62731803693b68189dc89` | `7ba26809bc07cbaf447b11b31253bcb44613c574ba5eacdf095a9a1092dc41ee` |
| tonal-primary | `91fdf587f4408d15d8f18eaa9eeeb7581a3b0b86add020a97c1a3af9e6e2b3ab` | `adca080cb98cfcbf1de62ca3a8522495578f50010c0fe79def5bdde4205e63fe` |
| tonal-secondary | `1fdd5b93afd285a2b4c8036a362835169a8ad6e32532865411c088648a84ea9b` | `10953ca7990cb0154729f8bcc507be04a7d3ba1341f88644cc029b50d93de5d6` |
| tonal-tertiary | `32003434cc54da7a683b9648734510915f20bcb6c0d4a305a7f86b1f6702147c` | `200639484e920f19e8504581ded2ed0d1086da74877a0316c4338cadcb5fed66` |
| lowered | `e721b8b8e94a90d4a93b035723cadfbc78c11bce389b1e8e8419a1a5be591f47` | `68d226e17bb1b94d2caf5963339320f5db0ba6f4c9faa9da46892378ec6ed25f` |
| press-ripple | `2248d84c279dd06ea1f9586364e86e3ee4bf28700f37198d7fd6e9bf4c90ef7e` | `200232c27831b5ba116df2fb9377fa46637e43482760aa484e76ab7491799598` |
| size-visibility-motion | `c6d98eb4933b058382f5424aef72f529e177f12d56283e8a3763bd335cdbcc1e` | `d2d3416bac31e57bc41e44e15685357ad51a2703a029cb3ed85ac8e10e4f3262` |
| system-colors | `2bbf03d1d7047abda031800161f00dc59003ad6676457ef0262698a7902b5307` | `259d4a909205d1fbe942515b9f7f143fd87eaf0889804d1a7135ce008084ef5c` |

</details>

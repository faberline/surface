# Buttons

Google defines one round Baseline size for commands. Expressive adds five sizes, two shapes and toggles for Elevated, Filled, Tonal and Outlined buttons. Text stays a command. This audit covers common buttons. Split buttons, icon buttons and floating action buttons have their own records. [Specifications](https://m3.material.io/components/buttons/specs) · [Guidelines](https://m3.material.io/components/buttons/guidelines) · [Accessibility](https://m3.material.io/components/buttons/accessibility)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649411046) | Five Baseline commands, five Expressive command styles and sizes, toggles, keyboard focus, touch, and narrow layouts. |
| [Baseline and system colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17693352563913557585) | A keyboard-operable comparison of the Baseline states and the Expressive toggle in forced colors. |
| [Elevated](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623823694) | Expressive command at rest and held. |
| [Filled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623824205) | Expressive command at rest, keyboard-focused, and held. |
| [Tonal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548048918) | Expressive command at rest and held. |
| [Outlined](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623824716) | Expressive command at rest and held. |
| [Text](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548049741) | Expressive command at rest and held. |
| [Extra small](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548047448) | 32 dp face height, leading icon, and held corners. |
| [Small](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623826249) | 40 dp face height, leading icon, and held corners. |
| [Medium](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623825738) | 56 dp face height, leading icon, and held corners. |
| [Large](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623825227) | 96 dp face height, leading icon, and held corners. |
| [Extra large](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623826760) | 136 dp face height, leading icon, and held corners. |
| [Elevated toggle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548047938) | Unselected, selected, and held appearances. |
| [Filled toggle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548050231) | Unselected, selected, and held appearances. |
| [Tonal toggle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548050721) | Unselected, selected, and held appearances. |
| [Outlined toggle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548048428) | Unselected, selected, and held appearances. |
| [Narrow and right to left](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2093665404548047115) | A focused long label on two lines at 320 dp and 200% text. |


## Findings

- Baseline Elevated, Filled, Tonal and Outlined buttons used 24 dp on both sides of the content with an icon. The icon side now uses 16 dp and the label side uses 24 dp. Baseline Text uses 12 dp on the icon side and 16 dp on the label side. With a leading or trailing icon, right-to-left layout mirrors the insets. The 8 dp icon-to-label gap remains visible in the wrapped example. [Google Material Web Filled tokens](https://github.com/material-components/material-web/blob/main/tokens/_md-comp-filled-button.scss) · [Text tokens](https://github.com/material-components/material-web/blob/main/tokens/_md-comp-text-button.scss)
- Baseline focus and pointer hold used a 12% state layer. The current Google token table resolves both states to 10% for both versions, with hover at 8%. On the light Filled example, Chrome measured RGB (120, 106, 157) before the change and RGB (117, 102, 154) afterward. Pressing a Baseline button keeps its round shape. The outer focus ring stays 3 dp wide and 2 dp from the face. [Baseline token table](https://m3.material.io/components/buttons/specs#25a28928-19dc-47a4-b4df-4c74d8bcf335) · [The token data used in this audit](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.1c4257f8804f9478.json)
- The standalone contrast example overflowed on a phone-width page. Its preview lacked a visible keyboard focus ring. The toggle's choice stayed off after activation and both choices painted with the same system colors. The example now fits the viewport, shows focus, toggles from the keyboard or pointer, and applies the host selection pair. The narrow right-to-left example now puts its leading icon at the right. [Google high-contrast examples](https://m3.material.io/components/buttons/specs#cbeb4651-99f2-4a3a-9e23-d0d1671ec48b) · [WAI-ARIA Button pattern](https://www.w3.org/WAI/ARIA/apg/patterns/button/)
- Expressive face heights, icon sizes, gaps, color roles, toggle shapes, held corners and stroke widths matched the checked Google tables. All common buttons kept at least a 48 dp target. The compact sample preserved a complete two-line label at 200% text. [Google measurements](https://m3.material.io/components/buttons/specs#09223ea5-d842-469c-aec2-7ef628e240a5) · [Color roles](https://m3.material.io/components/buttons/specs#391fdbdc-4f2a-4c20-b673-42aef6e3a45d) · [Accessible labels](https://m3.material.io/components/buttons/accessibility)

## Verification

Chrome 158 ran the release Gallery with WebGPU on Apple Metal. Seven cases passed 855 checks. They covered all styles and sizes, four controlled toggles, mouse and emulated touch, keyboard navigation, forced colors, and dark right-to-left layout at 320 dp with 200% text. Two new pixel checks verify the 10% Baseline keyboard focus and held layers. A separate run captured 94 resting, focused, held and canceled states. It checked the icon insets in both directions and the held and canceled corner paint at all five sizes. The tested WASM SHA-256 was `fbbdd5f98ec16b57c0704ce3fcfc242716456a87c3a77a4d822dc227649d4bdf`.

The native headless Gallery rendered 15 images across six profiles with Metal. The profiles covered Baseline and Expressive, 960 and 320 dp widths, ordinary and supplied system colors, and dark right-to-left layout with 200% text. The tests checked focus, activation, toggle state, disabled actions and wrapping. They used a supplied system palette and test input. Live device touch, operating system contrast settings and spoken assistive output were outside these runs.

The Baseline Rust layout test covered 60 combinations of appearance, icon side, writing direction and text size. Chromium tested all 25 states in the standalone Stitch example. It checked 40 dp faces, 48 dp targets, focus, pointer cancellation, Enter and Space activation, forced colors, and widths from 320 to 1,280 CSS px.

The macOS workspace check passed provenance, formatting, Clippy, 1,943 Rust tests and three WASM checks. The default test run skipped 24 tests. A separate run on Apple M1 Max executed and passed all 21 GPU tests on Metal.

## Stitch readback

The Stitch project shows one Buttons board. It displays 50 Gallery crops and links to the 16 original detail IDs. The detail instances are hidden on the canvas and still return their original resources by ID. The other 315 canvas instances stayed in place. Chromium verified the board at 1,280, 390 and 320 CSS px.

All 17 original IDs returned the submitted HTML and PNG byte for byte. Chromium re-rendered each downloaded page to the exact PNG. The 15 Gallery detail pages use 34 crops from the tested build. The standalone page uses interactive HTML and passed the same Chrome checks after download.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `91e13de0fadb25dd9b1407e6b73e555d29259218da50c73706681992726f7646` | `f20571cdf1c81e5b67540a3d64705dfbdd65146ca7d4758ff9eb2577d8d63a13` |
| elevated | `e18a6bf1c0e35cdaec1c6eb0b689848c79c57aa55540192f520bc7befd71c797` | `f4baedca18e27b548f68ba9d76d4a1760fdcd217128ce0a55adcc7ba0d26f5d3` |
| filled | `cef447a02abc7710c0ed29742d6c548180044100d8fb1a3e9e5e22285be48f66` | `d4435168ae5fc8d0169aeef8b23f658a2087d53f87d8e49f5de67c35fb165403` |
| outlined | `4eeeb71ece9bc4fd6edd36fb71883791c29629cc149b3850bf1ca88ba09d9bf2` | `53e85cf2dd940054af2274a2464cf9b8e3ad980767b0d7546bf357e753ff3b3b` |
| size-l | `79cb21d7f3ed972b9e5338a9e4d15737194110df69a87facca7a731e6b0659af` | `f4056870691dd256d321ecd1ef609e3ce0fbe0db695c17dd23f8b674bb626c2f` |
| size-m | `6f1cad8c70db54c079d2ce1e4e750568adb8e6e00ed1e27a6b2a9f8c4f27dba3` | `4949b574906f1f49241f4d5d383cd729db1685bb828a7ee2bef83bfc876cf0c5` |
| size-s | `7ccdc4d790eb69cbc688e9241aee19a310058d0db5d6738cb5e6e1e57a02ae96` | `9e491e9bdb2bf3fe2c5db5137237119a185539e2d73d61d64a96f479777a71b3` |
| size-xl | `f193c0882e9627fc7f20e9acd04b246ba661a5b76f59f22798a2d1a21d7422c7` | `914d949032281ff43076db06ea9db0a7f82b78e72bf07bcf38d3a189670dc5ff` |
| size-xs | `4219df399304255acec5f31e04c66bc02baa60387381ba8f4d1725a173802238` | `489cfb7d290d181c0a7217f2ac9538f87c29b83a867ee923caa015c9b867264a` |
| text | `a95f010844dd270d61d55b21c6f858ab65cb9f5080a322f300d1bae80b963a35` | `25b37cc53d647a280a66e03547c77c889b27a1f25022db8107125570df90e98d` |
| toggle-elevated | `62eda8aa4b9bc2c8d8e8d32f5b54e6035c221f4f8c3e34f9654a2d0b2fa29272` | `af85b354c0fb98b1be1176b701f4c464a33d19f0814dfb52fe278d36ce02af27` |
| toggle-filled | `0283bcec659c757a33dece9c37f0de907d5ca5dace9683d2b4320e2b1676ed5f` | `3785f35a26ff0c6ce6bbecd93cc573aebcc63f9a4b75535d9d976a504077f616` |
| toggle-outlined | `09df4017fc63cc769d8f710ed577d4448c788a0f8abb1a07edca92571d09e796` | `8aa9f0b85b7016f016d494d513b2eeed1b2bda4e198f964f5088e66c72f60aff` |
| toggle-tonal | `86490026a2eaaeb5103b12efc595cec918080e3661e46de06460b8f7065d9812` | `9b1de1e5de1a79a5ba9c7481b13f29a3f85a7a56645cdb4e0893191b24fa3e83` |
| tonal | `fa9b590fa946e70cfb4b2d77c27eb67cbc073b6f90e8bf6bcfdddc5f73978f85` | `47c8c9eb066b2e329be8afe3f18d15cfa0df46d2547b677fbf9da1ed1d2dc01c` |
| wrapped-dark-rtl | `a5d6df0b55a1a0512ea2ca8946bf56da525fe785680fd39b9ed9a77daf12a95c` | `5912b6237356ad024f3698347ee1f5bae9b7c6cb22d9e32f5fa26edef21c6516` |
| baseline-system-colors | `364a6329383abd4fce6f8a8509eddff40189536f2b35c14e447e9973e03caafc` | `01227fdf91d97a9b1bd3a15d20350f1eb6d8f9fb88070475b84e7b7d5d1069b0` |

</details>

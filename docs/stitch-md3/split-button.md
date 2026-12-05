# Split button

A split button is available in Material 3 Expressive. The leading button runs the main action. The trailing button opens related choices. Each button has its own target and accessible name. The five sizes support Elevated, Filled, Tonal and Outlined. [Specifications](https://m3.material.io/components/split-button/specs) · [Usage](https://m3.material.io/components/split-button/guidelines) · [Accessibility](https://m3.material.io/components/split-button/accessibility)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853879342) | Four styles, five sizes, leading content forms, pointer states, focus and menu placement. |
| [Filled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425576558) | Primary fill and On Primary ink in the light and dark schemes. |
| [Elevated](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425574639) | Surface Container Low, Primary ink and elevation. |
| [Tonal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425574123) | Secondary Container fill and On Secondary Container ink. |
| [Outlined](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425576300) | Outline Variant stroke and On Surface Variant ink. |
| [Menu open](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425574381) | Trailing disclosure, open chevron, below and above placement, and compact RTL. |
| [Hold and system colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10327039413003836207) | Keyboard, forced colors, pointer feedback and the narrow right-to-left example. |


## Findings

- Normal light and dark themes used a 2 dp stroke inside the focused face. The focus outline now follows only the active half, is 3 dp wide, and leaves a 2 dp gap from that face. It paints over the neighboring face at the seam. The keyboard order remains leading then trailing in both writing directions. [Split button focus sequence](https://m3.material.io/components/split-button/accessibility#6fe99be0-a3dc-45cb-9403-fa9dfec19586) · [Standard button token table](https://m3.material.io/components/buttons/specs#71314b9e-b442-4c7b-9e18-56242370098e)
- The regular Filled sample originally rendered no focus layer and a 12% held layer. Both now use 10%. Hover uses 8%. The open menu button keeps its color role and uses a single 10% selected layer. The same current Expressive button rules apply to disabled colors and hover elevation. [Split button color and states](https://m3.material.io/components/split-button/specs#32c12225-2303-4cf2-8c33-45bb3ad48ab9) · [Google token data](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.624e8f2da4007fc8.json)
- The closed chevron now uses the five size-specific optical offsets of 1, 1, 2, 3 and 6 dp toward the seam. The open shape centers it. Right-to-left layout mirrors the offsets and spin. The leading button keeps the five published insets without an additional shift. The extra-small icon and label use a 4 dp gap. The inward turn matches Google's 200 ms Standard animation. [Measurements](https://m3.material.io/components/split-button/specs#b8ddd58f-0504-43a6-8f0c-6803a7aaff24) · [Android animator resources](https://github.com/material-components/material-components-android/tree/master/lib/java/com/google/android/material/button/res/animator)
- The standalone Stitch example overflowed at 320 CSS px. Its menu examples did not respond to activation or Escape. The sample now fits narrow widths, keeps both faces the same height, uses the correct state colors, and opens and dismisses the menu with visible keyboard focus. [Menu placement](https://m3.material.io/components/split-button/guidelines#cbe73610-0308-4567-981d-f882797a6d7e) · [WAI-ARIA menu button pattern](https://www.w3.org/WAI/ARIA/apg/patterns/menu-button/)

## Verification

Chrome 158 ran the release Gallery with WebGPU on Apple Metal. Seven cases passed 561 checks. The run covered both independent actions, four appearances, five sizes, menu keyboard navigation, pointer hold and cancellation, Reduce Motion, and forced colors at 320 dp. The disabled face pixel probe now samples the visible background above the content. The previous probe intersected the label after its position changed. The WASM SHA-256 was `1aebfa8c5f2269b51b48976f8a2114ac3c97303f5100a33c6f065269d9243256`.

A separate Chrome run checked 124 state crops and eight captures for leading forms, compact layout and forced colors. It checked both directions across all five sizes. The Filled face in light mode measured RGB (101, 85, 143) at rest, (113, 98, 152) on hover, and (117, 102, 154) at focus and during a hold. The open state used a single 10% layer. A canceled action left the existing focus and sent no command.

Native headless Metal rendered 33 frames across four profiles. They covered wide layout, LTR and RTL, forced colors, a 320 dp viewport with 200% text, menu commands, and both disabled actions. The 14 Rust split-button tests covered measured layout, paint order, input, and popup behavior. The browser tests used emulated touch and forced colors. The native harness supplied a system palette. Device touch, live operating-system contrast changes, and spoken assistive output were outside these runs.

Chromium tested the downloaded interactive Stitch page. Seventeen examples with two buttons each passed. Ten appearance and interaction probes covered five sizes and both halves. Seven viewport widths checked wrapping, layout, and focus. At 320 CSS px the largest example kept the full keyboard focus outline visible while scrolling.

The macOS workspace check passed provenance, formatting, Clippy, 1,949 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 GPU tests passed separately on Apple M1 Max Metal.

## Stitch readback

The project shows one Split button board with 30 Gallery crops and links to the six original detail IDs. Chromium checked the board at 1,280, 390 and 320 CSS px. The six details remain available by their original IDs and are hidden on the canvas. The other 325 instances retained their attributes and positions.

All seven original IDs returned the submitted HTML and PNG byte for byte. Re-rendering the downloaded HTML reproduced every preview PNG. The five Gallery detail pages use ten crops from the tested build. The independent interactive page passed its keyboard, pointer, width and forced-color checks after download.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `607b7b101d51332df116345c0914621a0756087f03dd1c04224a8cdec18cca97` | `420d3ab406be06ee8fbe643c7850a7536a72ecaca0a156692d5470b8e2360c2c` |
| elevated | `3822cc5f4692fc682f31e4cb9604b02534ae762fc2343e44727f694696b13b67` | `4ef472eea835ca8bd796011b7f50ad885ff2ee0b7433f2e6bb521a1f679d5b2e` |
| filled | `22a60519486c2a03b51649bdda28bd7d20273556a7aa0345462e305bc4159a77` | `f160c9558b5b4658f5887f42ad32e0ce0b2dc08fa3ee1dcd078bdbf3f2cf56b2` |
| menu-open | `d155726717cf492102b44cd56afc8ce8565a39c3f4a62956aebd96b5635ed537` | `7884b98224487aa64a61bce3dfe9ba562d299ddb03dde5210207f79b9676215d` |
| outlined | `60cdf065c0b5a895dcab26419ee4f76a7155c5060e87df9234c667a75cc7ef5a` | `4349758bdbcfc113b57d22c9058e0808786f08806a1196ea3755192bf051c0cd` |
| tonal | `ceeb0ff18652160de1a094b2d3a7159ed7c075b16ab5292aace38ccb82153502` | `238cba278592090beec8e4d28df961e56ddf45a6526fdc9723cdeb70675da2c9` |
| press-and-system-colors | `1ecc899c758cfe35f630b58c370f6847df3c3c7ce0a45c2b70d7c8b219f445fc` | `8e916e83c8ec871ecba27da9a3d8a58dc29f323c8f72e5569ec9ffef926b8ede` |

</details>

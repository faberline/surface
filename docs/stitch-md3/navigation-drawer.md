# Navigation drawer

Material 3 Baseline defines standard and modal drawers. A standard drawer shares space with the page. A modal drawer overlays the page on compact and medium windows. Google recommends the expanded navigation rail for an Expressive design. [Overview](https://m3.material.io/components/navigation-drawer/overview#036da8c4-f75f-4ef0-ad6f-14b8d56ec715) · [Guidelines](https://m3.material.io/components/navigation-drawer/guidelines)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477897396) | Permanent, dismissible, modal, destination states, narrow layout and system colors. |
| [Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922532485) | A wide Gallery frame with the drawer beside page content. |
| [Modal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922531126) | A wide Gallery frame with the first enabled destination focused and the page dimmed. |
| [System colors and touch](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17177461680719371597) | Six working examples with keyboard, pointer, touch, system colors and right-to-left layout. |

## Findings

- The Gallery's standard and modal sheets already measured 360 dp at full width. The indicator measured 336 × 56 dp with a 24 dp icon. The standard surface uses elevation 0. The modal uses Surface Container Low at elevation 1. Both round the two corners at the logical end by 16 dp. The standalone draft used a 48 dp row and overflowed by 70 px at a 320 px viewport. Its corrected row is 56 dp high at normal text size. A compact modal fits at 320 dp and allows labels to wrap at 200% text. [Standard measurements](https://m3.material.io/components/navigation-drawer/specs#c6c1ad9a-25d8-404d-afb4-4d0a17b332fe) · [Modal measurements](https://m3.material.io/components/navigation-drawer/specs#dbdc92ba-5f5e-48ed-9484-f5c53b255184)
- The Gallery originally reused three shapes across five selectable destinations. Every destination kept its outline or filled shape when selection changed. Each destination now has its own icon. The current item uses a filled icon, a 700-weight Label Large label and a Secondary Container indicator. Other destinations use an outlined icon and a 500-weight label. The main Gallery sample uses the same vector destination builder. [Selection and icons](https://m3.material.io/components/navigation-drawer/accessibility#60d72fb7-237e-49b7-8409-4d59effa6427) · [Google token data](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.376969f91547be8e.json)
- The modal previously started on Close. It now starts on the first enabled destination. Tab reaches Close and stays within the modal. The arrow keys skip disabled destinations. Escape, Close and the scrim return focus to the opener. The standalone draft had no working selection or dismissal. Its interactive version changes the current page and supports keyboard, pointer and touch controls. [Keyboard navigation](https://m3.material.io/components/navigation-drawer/accessibility#c91b0b02-9eca-468c-aab8-8d81a7805a48) · [Modal dismissal](https://m3.material.io/components/navigation-drawer/guidelines#07265415-3cda-4539-ac4b-2fb5f3a5f288)
- The normal focus stroke now paints 3 dp inside the row boundary in Secondary. Hover, focus and press use 8%, 10% and 10% state layers. Enabled inactive labels and icons use On Surface during these interactions. The Google token data replaces the deprecated drawer scrim values with Neutral Variant tone 10 at 50%. Surface derives that tone from its existing theme color. The generated themes checked in Rust recover each 8-bit channel within one step of the source palette. The system-color builders use the supplied palette and a 32% CanvasText scrim. [Keyboard illustration](https://m3.material.io/components/navigation-drawer/accessibility#c6880127-9630-4858-bc49-de817697bd14) · [Google token data](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.376969f91547be8e.json)

## Verification

Chrome 158 rendered the release Gallery with WebGPU on Apple Metal. An independent check read 46 states, 10 matched selected and inactive icon captures, and three images from the main Gallery sample. It measured the 3 dp focus stroke and the 8%, 10% and 10% layers in both themes. It also verified that each of the five enabled destinations had a distinct silhouette and changed shape after selection. The tested WASM SHA-256 was `bf34dc6d12ef2215f31215d178bd2f5b75e33fa8f6ee54827cebf106ef7c4db9`.

The release bundle passed eight repository browser cases and 455 checks. They covered permanent and dismissible layout, modal focus and isolation, scrim dismissal, resize, Reduce Motion, and pointer and touch gestures. The 320 dp case checked independent vertical touch scrolling, horizontal dismissal, and wrapping at 200% text.

The native headless Gallery rendered 44 frames on Metal. Four profiles covered light and dark themes, wide and 320 dp layouts, and right-to-left text at 200%. Each modal opened on the first destination. The tests checked keyboard focus, selection, standard reflow, and focus return. Physical-device touch and spoken assistive output did not run. Browser Forced Colors emulates the host palette.

Chromium tested the standalone Stitch example after downloading it by original ID. It checked six interactive examples, five visual states, four color modes and eleven widths from 240 to 1,280 CSS px. In both writing directions, browser touch input checked vertical scrolling, a short drag, cancellation and swipe dismissal. Ordinary modal paint used a 50% scrim. Host and forced colors used 32% CanvasText.

The macOS workspace check passed provenance, formatting, Clippy, 1,956 Rust tests and three WASM checks. The default test run skipped 24 tests. A separate Apple M1 Max run passed all 21 offscreen Metal tests.

## Stitch readback

The project shows one Navigation drawer board with 15 captures from the tested Gallery. Chromium checked the board at 1,280, 390 and 320 CSS px. Three detail instances are hidden and their resources still return by original ID. The layout check verified all 332 project instances.

All four original IDs returned the submitted HTML and PNG bytes. Each downloaded HTML reproduced its exact PNG. The two Gallery details use full 1,920 × 1,608 captures from the tested build. The standalone example has a 1,280 × 2,905 preview.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `c7f48fa543e2f01fc1adb3a74bfa26592d592a1ebdf9745e0d458bbab732d684` | `e66772dcad1ac65ee2125cf037857db959b4418afa5129755735c7fa7ed08c73` |
| modal | `9867d7584ceb4f80af65d03b1b16805faf76cf721864b31b800b840a98864894` | `df2096095bc774e413a45f496a59a32f6b025cf306ca3c1aca0897d7dad0aa7a` |
| standard | `47338353366d3474b41ff5a6ed1ed7f69f6bbb4fd0aba786b96f959564391f36` | `ec8fc03db8241a54dff0534c4a6891706397a9f4de92221c8248c9e7a963306e` |
| system-colors-and-touch | `6c15d842bdd6483aeece5deb92725544911442d3d84dc78f842e9291626bc7a0` | `25766f964e380d782fbe9396261c201024761d59f8887b342a1a482b1163a8e5` |

</details>

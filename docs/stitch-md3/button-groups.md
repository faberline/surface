# Button groups

Material 3 Expressive has Standard and Connected button groups. Standard groups can mix commands and toggles. Pressing a Standard item can redistribute space among its nearest neighbors. Connected groups share style and use a 2 dp gap. A Connected press changes the pressed item's shape and leaves item widths stable. Material 3 Baseline describes the older grouped selection as segmented buttons, which have a separate audit. [Variants and specifications](https://m3.material.io/components/button-groups/specs) · [Guidelines](https://m3.material.io/components/button-groups/guidelines)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2852172275753262189) | Standard, Connected, sizes, appearances, selection, input and narrow groups. |
| [Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623827279) | A group with distinct buttons and room for press motion. |
| [Connected](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623826257) | Shared shape, connected spacing and selection. |
| [Overflow](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12460303279623826768) | A narrow group with trailing commands in a menu. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8815494986190292968) | A standalone interactive sample for keyboard, pointer, selection and host colors. |

## Findings

- Both Gallery variants painted a 2 dp focus stroke inside the face. Their hover, focus and hold layers measured 8%, 0% and 12%. They painted a full hold layer without a touch ripple. They now paint a 3 dp Secondary outline with a 2 dp gap outside the actual face. The focused outline paints above neighboring buttons. The normal layers use 8%, 10% and 10%, and pointer presses can show a bounded ripple. [Standard states](https://m3.material.io/components/button-groups/specs#b08b5a1a-9a09-40ba-926b-86cf3fbf235d) · [Connected states](https://m3.material.io/components/button-groups/specs#ad0f9410-51fd-443b-8e52-63551d6e2b3e)
- At XS, an icon and its label previously had an 8 dp gap. The Expressive button token calls for 4 dp. The icon stays 20 dp. The normal disabled face now uses On Surface at 10%. The disabled text and icons use On Surface at 38%. A disabled Outlined command or unselected toggle uses Outline Variant for the stroke. System-color groups use the host Button, Highlight, Canvas and GrayText roles. [Button tokens and color examples](https://m3.material.io/components/buttons/specs)
- The Standard visual gaps are 18, 12, 8, 8 and 8 dp from XS through XL. The five face heights are 32, 40, 56, 96 and 136 dp. The Standard press can grow the active item by 15% when its neighbors can give up the space. Connected targets preserve the 2 dp visual gap. Google's token table gives 8 dp for XS Connected inner corners. One of Google's measurement diagrams labels that inner corner as 4 dp. Surface uses the 8 dp token for the inner corner and the illustrated 4 dp XS square end corner. [Measurements](https://m3.material.io/components/button-groups/specs#3a6c1cbb-cb55-4d4c-be1f-a89feebe3240) · [Accessibility](https://m3.material.io/components/button-groups/accessibility)
- The original standalone draft overflowed narrow windows. Tab skipped all its group items, and its two illustrated menus stayed visible after input. The interactive revision supports focus, selection, disabled items and overflow. It fits narrow viewports and exercises the system palette. [Keyboard behavior](https://m3.material.io/components/button-groups/accessibility#866811a5-1b12-4de7-8d4a-79b26bc2a61b)

## Verification

Chrome 158 ran the release Gallery with WebGPU on Apple Metal. Ten browser cases passed 699 checks. They exercised both kinds, all five sizes, single and multiple selection, disabled behavior, overflow and focus return, and dark RTL at 320 dp with 200% text. The tested WASM SHA-256 was `279fb04cf35963928b1884a7dd73cf9daeb8cadb2280de286ae6ec00d5abe31e`.

Separate browser checks recorded 106 real Gallery images. They measured the exterior focus ring, disabled paint, XS icon spacing, the shared gap and the regional ripple. The Standard wave continued during its width change. At 75 ms it had reached a near sample while the far sample still showed the base color. The far sample changed by 160 ms. The Connected wave also spread from the press while neighbors kept their widths. The Rust ripple test exercised the width opt-in and cancellation when the height changes.

Native headless Metal rendered 29 frames across five profiles. The native checks covered wide and compact layouts, RTL, selection, keyboard focus, wrapped labels and overflow. The host palette was supplied for the system-color checks. Chrome supplied emulated touch and Forced Colors. Physical touch, live operating-system contrast settings and spoken assistive output did not run.

The standalone Stitch page passed 124 browser checks after download. They included 10 viewport widths from 240 to 1,280 CSS px, both kinds of group, required and multiple selection, forced colors, overflow, focus return and touch cancellation.

The macOS workspace check passed provenance, formatting, Clippy, 1,959 Rust tests and three WASM checks. The default test run skipped 24 tests. All 21 separate Apple M1 Max Metal tests passed.

## Stitch readback

The project shows one Button groups board with 31 captures from the tested Gallery. Chromium verified the board at 1,280, 390 and 320 CSS px. Four hidden instances still return their original detail resources by ID. The layout check verified all 332 project instances.

All five original IDs returned the submitted HTML and PNG bytes. Re-rendering the downloaded files reproduced the exact PNGs. The three Gallery detail pages embed full frames from the tested build. The standalone example has a 1,280 × 2,332 preview.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `cee9b28d6c1bb1fe3f160910ae6402b4b2ccae2569451d651a27c422a86166ab` | `f6a4c81858ddd86ab2fe5ef49eba9c9d5cde8e04e7c96851768c436531aa0014` |
| connected | `7d823a178b82ac802b21ed8b19ca43ac4d38e51d8334059ed7308a25231b3bfd` | `d2fea10d4f014f57f04eef6355fca509272eb2bd3774859986eb276a557722b0` |
| overflow | `d83a4d95e4737571af2917991f27262659752ab8a8dc791714f91cd6ef80487a` | `6853edf014f41f0a5ba87497642f36ae42d11e289a0d4063d3ab3856fd671fd8` |
| standard | `042b42502ad04015765c9442ec07020917316beeb2dbdd5a91cf00c45327b0e3` | `4401ba4b3939713167549f51f65709745f0e26c78ac0e7334a97d739c1664da8` |
| system-colors | `db59f26c2358bc7eaf19ece9149e6a945e087009621da0228a7b1b1c3897a576` | `1277d2623a0c52c1a2e807aaac467310906eb81086da4be6cf42ce5ab1f065ef` |

</details>

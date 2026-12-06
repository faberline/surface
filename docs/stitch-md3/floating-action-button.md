# Floating action button

The single-icon FAB displays one primary action. The Expressive sizes are Regular, Medium and Large. The legacy builder also retains Small and the Surface color. Google discourages both of those choices in new designs. Extended FAB and FAB Menu have separate family boards. [Official overview](https://m3.material.io/components/floating-action-button/overview#4edb9a1e-4d9c-44c1-a1c6-d4e4def9ca61)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649409751) | The Expressive FAB and the legacy Baseline sizes, colors and states. |
| [Primary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963487022) | Primary and On Primary. |
| [Secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963487883) | Secondary and On Secondary. |
| [Tertiary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425573236) | Tertiary and On Tertiary. |
| [Tonal primary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425575155) | Primary Container and On Primary Container. |
| [Tonal secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425572978) | Secondary Container and On Secondary Container. |
| [Tonal tertiary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425574897) | Tertiary Container and On Tertiary Container. |
| [Baseline Small](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432514720) | The 40 dp face and centered 48 dp hit target. |
| [Baseline Regular](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432514626) | The 56 dp face and Primary Container. |
| [Baseline Large](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432512531) | The 96 dp face and Tertiary Container. |
| [Baseline Surface](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432512719) | Surface Container High and Primary. |
| [Baseline secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432512625) | Secondary Container and On Secondary Container. |
| [Baseline disabled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432514532) | The explicit Surface compatibility specimen. |
| [Lowered](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=732345031432514814) | The Surface option with a reduced shadow. |
| [Baseline elevation](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17456713609118133640) | An interactive light and dark comparison of the states and sizes. |
| [System contrast](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15103670610193241447) | The normal, increased and host-color states with keyboard and pointer input. |

## Findings

- Expressive faces measure 56, 80 and 96 dp. Their corners measure 16, 20 and 28 dp, and the icons measure 24, 28 and 36 dp. Baseline Small has a 40 dp face and a centered 48 dp hit target. Its 24 dp glyph now keeps its size when the surrounding text grows. The six Expressive palettes use the correct matching icon roles. Baseline keeps four color options. [Size and color specifications](https://m3.material.io/components/floating-action-button/specs) · [Published tokens](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.41587918e51cca98.json)
- The ordinary shadow uses elevation levels 3, 4, 3 and 3 at rest, hover, focus and press. The Lowered setting is a Surface option based on earlier elevation tokens. The legacy press originally colored the entire face at 12%. It now uses the 8%, 10% and 10% state layers and paints a contact-origin ripple on the rounded face. The touch padding around a Small FAB stays available. [State specifications](https://m3.material.io/components/floating-action-button/specs#3417ddbd-fd22-4d88-a3d0-114c2607c8e8) · [Baseline tokens](https://m3.material.io/components/floating-action-button/specs#07f27459-d782-448e-be1e-eafc92794aff)
- Both versions showed a focus ring after pointer input. Keyboard or assistive focus now shows the 3 dp Secondary ring with a 2 dp gap. Forced Colors use the host CanvasText for the ring. The main action now follows the Gallery header in the focus order. Both versions show a label on hover or keyboard focus. Moving the pointer away closes the tooltip after a pointer activation. [Focus priority](https://m3.material.io/components/floating-action-button/accessibility#c9dfe413-7661-43f5-988b-bce6da2bc47e) · [Icon and tooltip](https://m3.material.io/components/floating-action-button/guidelines#91ea3c36-2718-4298-ae82-8701a2dfbbec)
- The main action can be hidden when unavailable. The legacy disabled view and the Expressive disabled setting demonstrate the Surface compatibility appearance. The Baseline system-color draft used a 40 dp native button inside a 48 dp box. Its revised interactive example uses the full 48 dp hit area. The elevation sheet now shows the correct state layers, ring and enabled press behavior. [Availability and contrast](https://m3.material.io/components/floating-action-button/accessibility#0e0938c4-48a1-4fd6-a962-d54dd353d2f0)

## Verification

Chrome 158 ran the release Gallery with Apple Metal WebGPU. Ten browser cases passed 622 checks. They covered both builders, the size and color variants, keyboard and assistive focus, pointer input, restricted press growth, reduced motion, tooltips, unavailable actions and forced colors. The tested WASM SHA-256 was `e69071a3c0f4b052d7804f980f353bee3f3c49c48702bd578aad923698d32d71`.

In both builders, the first Tab after the header reached the primary action. Mouse and emulated touch left the logical focus available and cleared the keyboard stroke. Explicit assistive focus restored it. The Baseline ripple reached the near sample at 46 ms and the far sample by 300 ms. In the same Dark RTL view, the Baseline glyph occupied 23 × 25 device pixels at both 100% and 200% text. The Expressive glyph occupied 28 × 28 at both text sizes.

Separate Chrome probes captured 53 appearance and input frames and 20 timing and text-size frames. Apple M1 Max Metal rendered 90 Gallery variant frames and 24 separate modality frames. Four additional native frames verified activation through a target issued by the running accessibility tree. Chrome supplied touch emulation and Forced Colors. Physical touch and spoken assistive output did not run.

The downloaded Baseline elevation and system-contrast examples passed 64 and 67 browser checks. The checks used 15 widths from 240 to 1,280 CSS px and covered real keyboard and pointer input, emulated touch, the Small target's edges and light and dark host colors. Both downloaded previews reproduced byte for byte.

The macOS workspace check passed provenance, formatting, Clippy, 1,963 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 separate Apple M1 Max Metal tests passed.

## Stitch readback

The project shows one single-icon FAB board with 31 captures from the tested Gallery. Chromium checked the board and its 15 detail links at 1,280, 390 and 320 CSS px. The original detail instances stay hidden on the canvas and return their files by ID.

Stitch returned the submitted HTML and PNG for all 16 original IDs. Chromium reproduced all 16 downloaded PNGs byte for byte from their HTML. The overview and 13 image-based detail pages use captures from the tested build. The two interactive detail pages were tested from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `dc388abc112cfcbd836b68e17106b58e77ab22f4d46ee53daec2091a85e40d92` | `100de6ecd5bf047787f7cd171ec6158a63b4ec951e964be3c33e6441701a201b` |
| primary | `c70fd5f48da90fafecdc919d18abffe952d139f1d5074771d7f67c596215dd3d` | `60d738571411104c8ce7e3ef565e46faa6f9f957a5913efa543bbd65dfc710e9` |
| secondary | `0191d87e2e428eb4cfd1fca7b304b9b98fa16155e29f8cd71ec818332ce10fe1` | `d7b359a3851f3510a1391265cb36b5d8988f9eb57ae0ac50be5f40535041c23d` |
| tertiary | `952fb59adc1cf32d4976f664385698d8595014cb938085546320eef307f156e4` | `e7bb108e1523ccf885873829e2dda6c50561916cfa422c34292d601bbf0060fa` |
| tonal-primary | `407b96b14031b196a0a3f5bc4a7a8188bcdaa81e2c670c0353f244e44deabd64` | `450d2724895dba4b4e47f238164788f7fde03c785569a0f1d2a0175a4c403a5e` |
| tonal-secondary | `0592f1490175f8b28b6cc463be1cf2e36166abc2708c30cb5bda6ef5a675acdb` | `30ab826d777b7d313934c803306131bcfa84b7961541824819f99a8104dcd54a` |
| tonal-tertiary | `7d802a3bc28bdfd602a537db2686d96084394a55f4ee6dafb36bb385b537c109` | `ce354436da9ba05e4d10db5bc66b028847c8542161504676543ad63c1abc6033` |
| baseline-disabled | `a9af22387425b596e68e1b5dfe0e8966e768202122cf1ee654eeb8c6556ee316` | `600ab26c42c80ac064bdb6a391bd5fd5daa466da41e497466f479be69d61b0c6` |
| baseline-large | `015dd28557cbc14f5cfcc78740db228ff777ece1cd624b1d187b86703d9b7829` | `c111858ab986923eb109ef03b595581830dd1a868b1cb0dc85064c8c6fc0387b` |
| baseline-regular | `1b2060ccbc1353aa6c396723a7c81add635b29fb2a128b43164095a5f168bc86` | `ff7b4f15b4552c5cd9a28bc0f52fa81e57efbf8461a92736e2a7d5c4140791d1` |
| baseline-secondary | `2a61c3b9040b491c558088cfc98565d84c18c8c8db067fb0b0293eae662d256b` | `bcfaf733ba96ce1a11aa40e9d99dce644958796273a659b67ed553cba99d759b` |
| baseline-small | `645f894100c547033abd4e1b7399d5b13bd19f5ddd51ad9bab175aaf09ed87dc` | `6d676d5e6e53a11ed84fa8420aade967360db9a98c5271b4cc0afb9d786ec0c7` |
| baseline-surface | `b1b166b7ff4ccc923fac1125ca8f2b2aa20fca15e87107129893ffc627eaad1e` | `49a867360cc635f86a6a321a61688f0c5b888caf90e33a12d3dee8d457de92d4` |
| lowered | `113c5d61b0f9c5c68d6e79f749069d8c3c8e61c6e2a4b454607b14f08dc1fbef` | `7c326cadbf4d2a99dd704b9a4fe50c50b5903cd71caf0e21f94683422962d26e` |
| baseline-elevation | `775662263013d8d69d1727320b269ea3d158886fc08cb57a1e3ab0c5dfd73eef` | `a7222d9a692f940caf8699173c6db67e2836253711ed8ba7e4c65c918665878a` |
| system-contrast | `26a97d4178a7c8681d997a566ad13a6d0745a67af9cdaf4536619725d06a8a7b` | `a87f9b16850185f17921974d0d63d5f238e90985746e0fdc1887b0a3aeba3da4` |

</details>

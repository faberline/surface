# Navigation rail

Material 3 Baseline has an 80 dp rail. Expressive uses a 96 dp
collapsed rail or a 220–360 dp expanded rail. An expanded rail can
sit alongside the page or open in a modal with a scrim.
[Google overview](https://m3.material.io/components/navigation-rail/overview) ·
[Google specifications](https://m3.material.io/components/navigation-rail/specs)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477894863) | Baseline, Expressive collapsed and expanded, modal, badges, and adaptive modes. |
| [Adaptive rail](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922533844) | The leading rail at 840 dp and independent rail or page scrolling. |
| [Badges](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922531107) | Collapsed and expanded positioning, large type, and acknowledged status. |
| [Wide inline](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922532466) | The page reflows when the rail expands. The named destinations stay available. |
| [Wide modal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8728502830922533825) | Modal focus, dismissal, and the retained or standalone rail. |
| [Adaptive badges](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654341549) | Selection, status, and focus survive the switch from a bottom bar to a rail. |
| [System colors and touch](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=9066606603697693886) | The standalone keyboard and touch reference with host colors. |

## Findings

- Baseline destinations used a 56 × 64 dp hit area inside the
  80 dp rail. The vector builder now uses an 80 × 56 dp area at
  normal text size. It grows for wrapped labels. Its indicator
  is 56 × 32 dp with a label and 56 × 56 dp with the icon alone.
  The accessible name is supplied independently of the label.
  [Baseline measurements](https://m3.material.io/components/navigation-rail/specs#71a346a8-a001-4e86-a8de-92eaf642dc6d) ·
  [AndroidX layout](https://github.com/androidx/androidx/blob/268d841a45644cadf438fc335c793869728449ec/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/NavigationRail.kt#L747-L773)
- The rail used one Tab stop. Tab now visits each enabled
  destination. Up and Down also move focus. Enter and Space
  select the destination. The keyboard and assistive outline
  marks the entire target. In the old Gallery, the outline
  still appeared after a pointer click and exit.
  [Keyboard focus](https://m3.material.io/components/navigation-rail/accessibility#daf53388-d7f7-4c38-9d2a-3f64abab9b13)
- Baseline hover used two painted layers. Both versions now
  use one indicator layer at 8%, 10% and 10% for hover,
  focus and press. Baseline uses On Surface. Expressive uses
  On Secondary Container. Baseline also uses a bold selected
  label and On Surface ink for an inactive destination during
  interaction. [Baseline states](https://m3.material.io/components/navigation-rail/specs#0ed0a9d1-0b8d-4b8f-92f7-19284415bb19) ·
  [Expressive states](https://m3.material.io/components/navigation-rail/specs#c2fbd80a-5298-49e5-b03e-c51c50dc86a6)
- The Gallery used the same icon shape before and after
  selection. The rail samples now use the selected artwork.
  The Expressive Gallery used to reveal the whole indicator
  on the first frame. The retained selection animation now
  expands only the fill from the center of the icon. The full
  destination still accepts input during the animation.
  [Selected artwork](https://m3.material.io/components/navigation-rail/accessibility#166e4796-6d15-487a-98a8-40414fbadfd8) ·
  [Selection motion](https://m3.material.io/components/navigation-rail/guidelines#8948a184-9a01-47d9-900d-e7f277a807d0)
- The adaptive rail uses the host palette in forced colors.
  It fills the complete selected indicator on the first frame
  so the host's selected text and icon always have their
  matching background. Badges use the corresponding host pair.
- The expanded badge sits near the label as in the Google
  example. The application gives the destination the full
  unread count in its accessible name. [Badge placement](https://m3.material.io/components/navigation-rail/guidelines#9d866fc5-e27b-4b3d-aaca-7b8df55bb6cb)

## Verification

- Chrome passed 15 Gallery steps and 1,370 checks. The
  WebAssembly binary had SHA-256
  `bea2c250af218bb17ad49e1c60b4989216f9322a8defb4a385abb98e1fb5b732`.
  The checks covered current page, the modal's focus loop and
  dismissal, short viewports, and the transition between bar
  and rail at 840 dp.
- Independent Chrome runs captured 46 interaction states,
  45 animation and touch frames, four badge layouts and 24
  forced-color frames. All four edges matched the expected
  focus color in 11 keyboard and assistive cases. The badge
  tests included 200% text and right-to-left layout. Touch ran
  through Chrome input emulation.
- Apple M1 Max Metal produced 33 native Gallery frames for
  ten profiles. A separate native capture confirmed the
  56 × 56 dp icon-only indicator. Physical touch hardware and
  spoken screen reader output did not run.
- `sh scripts/check.sh` passed provenance, format, Clippy,
  1,974 Rust tests and three WebAssembly checks. The workspace
  run skipped 24 tests. The dedicated M1 Max Metal run passed
  21 tests. The Gallery's multiline editor regression also
  passed five runs with a 2,032 KiB ARM64 test stack.
- The standalone reference passed 145 Chrome checks after
  readback at 17 widths from 320 to 1280 CSS px. The checks
  exercised 200% text, right-to-left layout, forced colors,
  pointer cancellation, simulated touch drag, and focus return
  to the control that opened the modal. Independent Chromium
  rendering reproduced the 1280 × 2615 preview byte for byte.

## Stitch readback

The family has one visible overview with 20 Chrome captures
and one native icon-only capture. It links to all six original
detail IDs. Its content fits at 1280, 390 and 320 CSS px.
Mouse and Enter activated the links in Chromium. The test
recorded their destinations on the downloaded page.

All seven original IDs returned the submitted HTML and PNG.
Chromium reproduced the previews. The five Gallery details
contain seven fresh screenshots at the original dimensions.
The wide-inline RTL screenshot retains the original viewport
crop. The wide-modal detail shows the full two-line focused
label at 200% size.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `9f179b77a1426ef1f1d35dd0e9e03f66ac5d56482ef584f00b67ff6aff4f7963` | `ba54831f9cc509d2a4a6bdacb4ed1d973b6b224f1e2e1de6be309af9ad650ca5` |
| Adaptive rail | `dd101db186d9e2c467af5ece858de4d70be648997eae48e401e77517975acf31` | `0ae49a87b352c6ea5c02b99c6510ce03d65e3ae45bf45e808699e7cecdf4c07e` |
| Badges | `330f2b13d1c011ed4e1e6d66c2328a16f4ee326a684ab071612bbaba79780b94` | `1071aefb3db1523008d5b20c1ccbe1e938c32f791264848d1fbc951b376af49c` |
| Wide inline | `0225de78dfb6649cc72b89e907356406357d63ceb534f8dc5860e073f4699138` | `8419a5e792d512d920362637ac6c746c6ede14d7936194acb4d850acbe9d8f81` |
| Wide modal | `f7c7fbf80187631b3d558fc0e281155b34b7db512b87f4772d68dfa406057e14` | `8c5ffceb6616245cd8ec95d43bd2650e631c26decfd2d7034b158ea304f597ce` |
| Adaptive badges | `c7e856cb4ceb952bde1434227ccbbbc8644a2466d64435a5dcf80b0b3d73b72b` | `36e096def2218f991681c30731049e248276997fca974fe3e63f7756068c7854` |
| System colors and touch | `2f0fa12574602fa90fc5a64daf7ebd4994b0159709fc6799653cdf4ce6f744f6` | `36816420c0e47929bc6a15abce27224e332a5978bb83764032f1566efda04166` |

</details>

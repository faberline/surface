# Navigation bar

Material 3 Baseline uses an 80 dp bar with a 64 × 32 dp indicator.
Expressive recommends a shorter flexible bar. It uses vertical items
on compact windows and horizontal items on medium windows. Surface
switches from vertical to horizontal at 600 dp, then to a rail at
840 dp in the adaptive scaffold. [Google overview](https://m3.material.io/components/navigation-bar/overview) ·
[Google specifications](https://m3.material.io/components/navigation-bar/specs) ·
[Adaptive guidance](https://m3.material.io/components/navigation-bar/guidelines)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853880355) | Baseline, Expressive Compact and Medium, selected, hover, pressed, disabled, keyboard, RTL, badges and host colors. |
| [Adaptive Compact](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796999820) | The compact bottom bar and the selected page. |
| [Adaptive Medium](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796997793) | The horizontal bottom bar and the same page through reflow. |
| [Badges](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796999862) | Dot, count, directional placement and full accessible names. |
| [Flexible bar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796997835) | Vertical Compact destinations and large text in RTL. |
| [Horizontal bar](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796999904) | Centered Medium items with the icon and label in one indicator. |
| [System colors and motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12168481401504143072) | Keyboard and pointer interaction, Reduce Motion, badges and host colors. |

## Findings

- Baseline, Compact and Medium used to keep the keyboard stroke and
  focus fill after a pointer activation. Pointer focus still reaches
  the destination. The visible stroke and focus fill now follow
  keyboard and assistive focus. The press ripple stays in the indicator.
  Baseline now lets Tab visit each enabled destination. Space or Enter
  activates it. The earlier roving-focus builders keep their existing
  arrow-key behavior. [Input feedback and Tab order](https://m3.material.io/components/navigation-bar/accessibility)
- The Baseline indicator was 14 dp below the top. The selected label
  used the same medium weight as its neighbors. The revised destination
  uses a 12 dp top inset, a 4 dp gap, and a 16 dp bottom inset at the
  standard size. Its selected label is bold. The bar can grow for
  wrapped labels. The Actions sample uses a filled or outlined
  destination icon and exposes the current page. [Baseline measurements](https://m3.material.io/components/navigation-bar/specs#8021e284-9f44-4ca8-859b-cc11635a86f3) ·
  [Selection cues](https://m3.material.io/components/navigation-bar/accessibility)
- Baseline hover used to tint the whole destination. Medium also drew
  two state layers inside the indicator. Baseline now paints one
  On Surface layer in the indicator, and its inactive icon and label
  use On Surface during interaction. Expressive keeps one On Secondary
  Container state layer. Both flexible bars use their surface color
  without a cast shadow. [Google specifications](https://m3.material.io/components/navigation-bar/specs) ·
  [Elevation guidance](https://m3.material.io/components/navigation-bar/overview#7e700efb-e87a-41cf-b8fa-b7a99546ff02) ·
  [AndroidX flexible navigation bar](https://android.googlesource.com/platform/frameworks/support/+/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/ShortNavigationBar.kt#124)
- The Compact bar used to disappear with five destinations at 260 dp.
  It now keeps all five 52 dp targets. A nominal 56 dp indicator
  fits inside its target. Reselecting the current destination in
  the Gallery returns the page to the top. [Touch and adaptation](https://m3.material.io/components/navigation-bar/guidelines) ·
  [Reselection](https://m3.material.io/components/navigation-bar/guidelines#d034f3cf-f81d-4484-9c3c-8f107aa5a021)
- The original standalone sheet had visual destinations without working
  activation. Its narrow canvas overflowed and its forced palette
  did not show selection. The updated reference supports activation,
  cancellation, keyboard focus, RTL badges and host colors.

## Verification

- Chrome ran 18 Gallery browser steps with 2,302 passing checks. The
  WebAssembly binary had SHA-256
  `b00cd0f4b7b25cefd1bfd53f65015b04f28e8b8d4c9f74fdabfb83167e921a8b`.
- Chrome captured 67 Gallery states and 18 states from pointer, simulated
  touch, cancellation and timed press. The checks covered Tab, Shift+Tab,
  Enter, Space, projected accessibility focus, disabled destinations, light
  and dark themes, Forced Colors and reduced motion. At 240, 260 and 320 dp,
  all five destinations fit with 200% Chinese text and right-to-left order.
  The 240 dp viewport kept a 48 dp target for each destination.
- Chrome verified the current page across the 599/600 dp and 839/840 dp
  boundaries. The 840 dp check covered the transition to the rail.
  Seven checks reselected the active bottom destination and scrolled to the
  top. The adaptive demos also kept the current draft.
- On Apple M1 Max Metal, the native Gallery produced 36 frames. A native
  runtime probe produced another 45 frames and checked keyboard, pointer,
  projected accessibility focus and injected host colors. Physical touch
  hardware and spoken screen reader output did not run.
- The standalone system-colors sheet passed 268 checks at 17 widths.
  The checks covered activation, touch cancellation, disabled destinations,
  badge placement, focus, reduced motion and host colors.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 1,971 Rust
  tests and all three WebAssembly checks. The workspace run skipped 24
  tests. The dedicated GPU run passed 21 tests on Apple M1 Max Metal.
  The Gallery multiline regression also passed five runs on an ARM64
  test thread with a 2,032 KiB stack.

## Stitch readback

The project shows one Navigation bar board with 23 Gallery captures.
The six original details are hidden from the main canvas. The board
links to all six original IDs. Its HTML and images fit at 1280, 390 and
320 CSS px. Mouse and Enter activated the detail links in Chromium.
The test recorded the destinations. The signed-in Stitch web view
did not run.

All seven original IDs returned the submitted HTML and PNG. Chromium
reproduced all seven previews. The five retained Gallery pages use
six complete images from the verified browser build. The standalone
detail also passed its 268 interaction and layout checks after readback.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `df4fc0dcc18f8339af16203aebd04387fc3055cd4cb35a25f00a09f1c1c04036` | `7fa81d19a7a5e52aa081ed61a4964f3c894a0b6c9412a1ce089c498e24d06850` |
| Adaptive Compact | `512cdeecd19824baef40b79a054f216a602c55d7e5ebe100789856afe8623e89` | `7f0b71f427fd2e5441090ae52f15c2b9f52f0992c95855db3bc25ef5cc7f5893` |
| Adaptive Medium | `db8ea57ba04a4bbd93c3ab16f8b83e05c991e77f1071a5563d627f155acc4511` | `95ac22d1850683c88568e04f249488c0a2a9b275acb6fdd273074c97de31f386` |
| Badges | `e197a105e2cf90508713c84cd89ed5e0bc03af86e8bd460d5aaa8f902c1ddd44` | `6902117ced3585e844a848979da6cfcf8951bb867d9fb92ae83c26805248e2cf` |
| Flexible bar | `50998e82c591bc11f0b0e6b583b3598c8076b618e115bf3b7269eb22f13b4b7c` | `aeab85ccb8480bece0cc6eb21240f30709727b2c1a892b5b358a92450d70cc05` |
| Horizontal bar | `b19d0b3b6301ae4e86f22c48a380be6e45017108218ffd314a93b3dc5c0c5661` | `e990f315881ffd91f1989088d414260d37cb737055e30fde8ed6c86c7eff9295` |
| System colors and motion | `e01f862bcc4e64b888248f8afc173f416163f60444d40e7ddbcd0554a3bcaaca` | `b4bc37f8d09ee424304ceffb7268fe51833b0ac7834174d14a91e5a06a4b128c` |

</details>

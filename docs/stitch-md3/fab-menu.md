# FAB Menu

Google introduced the FAB Menu with Material 3 Expressive. Its floating presentation uses a stack of related actions and a Close button. Its Web presentation inherits the Baseline Menu. A menu with action commands executes the chosen command and closes. A menu with stateful choices can show selection. Surface displays action commands in this Gallery. [Official overview](https://m3.material.io/components/fab-menu/overview) · [Web presentation](https://m3.material.io/components/fab-menu/specs#5660b4d7-53be-421e-a4a4-ffd0345da80f) · [Menu selection](https://m3.material.io/components/menus/guidelines#041f5eac-4070-467c-910f-3589b001828c)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649411548) | Floating and Web forms, anchor sizes, three palettes, command feedback, compact layouts and host colors. |
| [Floating](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963485300) | The shared top trailing anchor, pill stack and Close button. |
| [Web anchored](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433070639963486161) | The 4 dp popup gap and Baseline Menu with command rows. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15426669327625940144) | An interactive example for both presentations, including disabled commands, focus and narrow screens. |

## Findings

- The Regular, Medium and Large FABs share a 56 dp circular Close button with a 20 dp icon. The standard floating pills are 56 dp high, use 24 dp icons and 24 dp end padding, and leave 8 dp between icon and label. The pills use Title Medium, with Surface's shared CJK font. The gaps are 4 dp between pills and 8 dp before Close. The three palettes use a solid Close color and container colors for the pills. The edge margin increases from 16 dp to 24 dp in large windows. [Measurements](https://m3.material.io/components/fab-menu/specs#3e0af749-1923-443c-854b-65d725745ac9) · [Published tokens](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.1a076cec8bc202c2.json)
- Pointer input originally showed the keyboard focus outline and focus color on triggers and floating actions. Input now keeps the logical focus while keyboard and assistive focus show the outline. Floating action ink uses 8%, 10% and 10% for hover, focus and press. Press ink spreads from the contact point within the pill. Keyboard traversal starts at Close and visits the floating items from top to bottom. [Item states](https://m3.material.io/components/fab-menu/specs#0e5b4a0d-259d-4d2b-a3ad-a2d67b62f6bb) · [Initial focus](https://m3.material.io/components/fab-menu/accessibility#0b180503-4768-42c7-9c04-bab1f85693a9)
- The original scroll clip stopped above Close. In a short window, the list now extends behind the stationary Close button. Close paints above the pills and takes input where the bounds overlap. Focus and accessibility reveal use the area above Close. The reveal inset stays out of saved DOM snapshots. The last item can clear Close at the end of the scroll. [Compact scrolling](https://m3.material.io/components/fab-menu/accessibility#554b2e3f-a9c6-4947-b9f0-432f47a5ac05)
- The Web trigger now keeps its pressed appearance while its menu is open and names the menu it opens. The first command gains focus. The normal focused row uses the theme's Secondary ink so it is visible in both themes. Arrows and assistive focus can reach a disabled command. Activation leaves it disabled and keeps the menu open. A touch press paints a bounded ripple on an enabled item. Escape restores focus to the trigger. Tab closes the menu and moves on. [Trigger and motion](https://m3.material.io/components/menus/guidelines#2617b13b-d87e-4802-92ca-53d9ae574673) · [Disabled items](https://m3.material.io/components/menus/accessibility#12ec4843-7e78-4d3c-99a9-9ec2a1396e06)

The original system-color page used static focus styles and overflowed at 320 and 900 CSS px. The revised examples operate with a mouse, touch and keyboard. They keep the host color roles and support the same dismissal and focus rules as the Gallery.

## Verification

Chrome 158 ran the release Gallery with Apple Metal WebGPU. Eight browser cases passed 945 checks. They covered both presentations, trigger sizes, palettes, keyboard and assistive focus, disabled commands, emulated touch, ripple cancellation, reduced motion and 320 dp right-to-left layout at 200% text. The tested WASM SHA-256 was `5bbf37346982844f71118a1d422c20867f49ff16756733ba5121527433e3d1a4`.

Seventy-two rapid pairs of browser accessibility focus requests reached the intended disabled command without activating it. The Rust regression verifies two targets issued from one rendered frame. The dark Web focus outline measured 6.36:1 against its row after the change, up from 1.19:1 in the original. In the compact floating view, a scrolled pill covered the Close button's coordinates. Close still received the pointer and the last keyboard focus outline cleared the button.

Separate Chrome probes captured 91 states. The 46 ms press changed the sample near the touch point while the far sample kept its base color. The 300 ms press reached both samples. The ink stayed inside the rounded outline and cleared on cancellation. Apple M1 Max Metal rendered 60 Gallery variant frames and 20 additional focus frames. Chrome supplied emulated touch and Forced Colors. Physical touch and spoken assistive output did not run.

The downloaded system-color example passed 130 checks at 15 viewport widths from 240 to 1,280 CSS px. The checks covered light and dark forced colors, enlarged RTL text, the overlapping Close button, seven emulated-touch cases, disabled commands and focus restoration after dismissal.

The macOS workspace check passed provenance, formatting, Clippy, 1,962 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 separate Apple M1 Max Metal tests passed.

## Stitch readback

The project shows one FAB Menu board with 24 captures from the tested Gallery. Chromium checked the board and three detail links at 1,280, 390 and 320 CSS px. Three hidden instances still return their original detail resources by ID.

All four original IDs returned the submitted HTML and PNG bytes. Re-rendering the downloaded HTML reproduced each PNG. Two detail pages embed complete Gallery frames from the tested build. The interactive system-color example reproduced the 1,280 × 1,380 preview.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `f859f9747c3b2e774f8cea7bbaa0d2209ed838a8a045001ee4cfa74ebfa2e805` | `f36b9357f0691d71249efccba611fef8752e0679949930ed615397495a4c5260` |
| floating | `ab957f91f1fc18e15bb44f1693277c7d871f6717133cf591a9dd89b0f944b5d8` | `a16b05bcd61a74524e681c7ddd2296f3ae3378f6b32dc404d6088286e5e96fac` |
| web-anchored | `d2f03637407588c3461c964d97acb991a82934465c1dc6c82b6da0309bdf2076` | `c025cd9489d0f4d156f49fff3221bc9cf2cb9877862ac1c5c6a3b7d120aa883e` |
| system-colors | `d6623c6f5dbad4569bfbdadd451a7e09062067ec3e51c3af2f8b327a7afb2714` | `eb490dc2807d09a197e3ff120c0e8e66781c6bc8427eb9cb3a2585a3e61a8e45` |

</details>

# Tooltips

Plain tooltips briefly describe an element and keep focus on its owner. Rich tooltips add supporting text and can include a headline and text actions. A rich tooltip with actions is a nonmodal dialog in Surface, so its actions can receive focus without trapping it. [Specifications](https://m3.material.io/components/tooltips/specs) · [Guidelines](https://m3.material.io/components/tooltips/guidelines) · [Accessibility](https://m3.material.io/components/tooltips/accessibility) · [WAI-ARIA Tooltip pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tooltip/)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168370394) | Plain, rich, persistent, compact and interaction examples. |
| [Plain](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710425471) | A passive description with hover, keyboard focus and touch. |
| [Rich](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17849032349008834808) | Supporting text, a text action, nonmodal focus and placement. |
| [Persistent rich](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10768174571586146238) | An interactive example for explicit activation, dismissal, focus return and narrow layout. |


## Findings

- Hovering still waits 500 ms in Surface. Leaving both the owner and tooltip now starts a 1,500 ms delay. Reentry cancels the delay, and the next tooltip replaces the old one as soon as it opens. Escape closes the tooltip immediately. Focus opens a nonpersistent tooltip directly. The persistent rich example opens by click, short tap, or keyboard activation. Releasing a long press leaves it closed. [Material 3 behavior](https://m3.material.io/components/tooltips/guidelines#16f9077d-6d01-4a63-8422-c94c5d6f362f)
- The rich Gallery example uses a Primary text action in Label Large. Its label aligns with the title and supporting text. The action has at least a 48 dp target in each direction. Its action follows the supporting text with a 12 dp gap. A title has a 4 dp gap above the body. The title or first body line starts after 12 dp of top padding. The action example keeps 16 dp side padding and 8 dp at the bottom. [Rich tooltip measurements](https://m3.material.io/components/tooltips/specs#b79add58-f9ef-4800-b839-9e5019538100) · [Text actions](https://m3.material.io/components/tooltips/guidelines#039d51d4-06ad-4fc5-9247-e7d65c8966bb)
- The Gallery places plain tooltips above and rich tooltips below when room allows. A tooltip flips if the preferred side is full. If both sides are constrained, the body uses the larger side with a 4 dp gap from the owner. An actionable tooltip stays out of the focus order if there is too little room for a 48 dp target. The plain maximum width uses the current 320 dp token. Google specifies a 56 dp maximum height for a plain tooltip. Surface permits the measured text height when space allows so longer or scaled text remains readable. [Placement](https://m3.material.io/components/tooltips/guidelines#3165a3ad-fe81-4988-aa17-06d1860f96ab) · [Current Google token data](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.37697297db0555a6.json)

- The standalone persistent example originally showed six popups as soon as the page loaded. It now keeps at most one interactive tooltip open. It supports hover and long press for plain tooltips, and explicit activation for persistent tooltips. Escape restores focus to the owner after an action had focus. [Material 3 behavior](https://m3.material.io/components/tooltips/guidelines#16f9077d-6d01-4a63-8422-c94c5d6f362f)

## Verification

Chrome 158 ran the release Gallery with WebGPU on Apple Metal. Eight cases passed 489 checks. Before the change, the tooltip disappeared as soon as the pointer left the target region. The final tooltip stayed visible at 1,499 ms and dismissed at 1,500 ms. Moving into the popup canceled the countdown. The focus and description tests retained the correct owner, and the motion tests verified entrance, exit, reversal and Reduce Motion. The tested WASM SHA-256 was `e0c349769f023511f9e1ef9c05769ca4c5b4d58b2a20eaefa0d6315478cb71ee`.

The capture pass took 20 browser images and five additional views. It measured no difference between the logical text start of the title and action in all four light, dark, left-to-right and right-to-left profiles. In the 320 dp dark example at 200% text, Tab reached the persistent tooltip's action and focus returned after activation. The constrained viewport sweep checked 15 heights. The tooltip did not announce itself as expanded or offer focus when its action would be hidden.

Chrome delivered touch events for both tooltip kinds. A plain tooltip opened during a 500 ms hold. A persistent rich tooltip stayed closed during and after a 1,200 ms hold, and opened after a 90 ms tap. Native headless Metal rendered 32 frames in four light or dark profiles. It included keyboard and mixed input, compact right-to-left layout, and 200% text. Physical device touch and spoken assistive output were outside these runs.

Chromium tested the downloaded interactive Stitch example in nine viewport widths. It verified the six example controls, one open tooltip at a time, keyboard and pointer activation, timeout and reentry, outside dismissal, focus return, caret placement, and forced colors.

The macOS workspace check passed provenance, formatting, Clippy, 1,953 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 GPU tests passed separately on Apple M1 Max Metal.

## Stitch readback

The project shows one Tooltips board. Its 14 Gallery crops cover appearance, fit, input and motion. Chromium checked 1,280, 390 and 320 CSS px. The three detail instances are hidden and still return the original resources by ID. The other 328 canvas instances kept their places and properties.

All four original IDs returned the submitted HTML and PNG byte for byte. Re-rendering the downloaded HTML reproduced the exact PNGs. The two Gallery detail pages contain six crops from the tested build. The standalone page kept the original 1280 × 1400 preview dimensions and passed interaction tests after download.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `7800dfbd53e36b1e0701df34b484ff510d914198d60671a80190dd249f9fac47` | `e8eaa47c5a98257c3e507ac6640a9350e01168d709ca0d6ab61edb42b55c482c` |
| plain | `92a77d8539dd9c5dfaaafcf835d06b7b899e31ddc66033484b9b58249e1b344d` | `30c593caeb23c58216d1823d8bd860cfafb5b87c8d95ce9b25b966e35eac5967` |
| rich | `eaea53e99d7262572a2a61a57835c1f7cf301b226d609af9226bb4c969eef884` | `da9c4c197fdd4e5a07af04216149f25a94c19eb4e3cc907280e12402734a13cd` |
| persistent-rich | `a517b503f9eb01ce02a07426a51b91138b7223a3d718a63e63a65f0f873c1c5e` | `9696fcc949525cbb429c3829fdfe0f64adc9a210de2a906e37a5da63b1c6ca5b` |

</details>

# Time pickers

The audit covered all ten time-picker screens in [Surface MD3](https://stitch.withgoogle.com/projects/6811023535439388917). The overview uses the same 12-hour Baseline capture as the horizontal dial. The nine Gallery screens contain 13 image placements and 12 distinct captures. The last screen is an interactive system-color example.

| Stitch screen | States examined |
| --- | --- |
| [Overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12323685678853878928) | Baseline horizontal dial with a selected hour and AM/PM. |
| [Baseline horizontal dial](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812475240) | 12- and 24-hour clocks, visible heading, period controls, keyboard mode. |
| [Baseline vertical dial](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812475415) | One ring for 12 hours. The 24-hour clock has 00–11 on the outer ring and 12–23 on the inner ring. |
| [Baseline input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15636025179812475590) | Light 12-hour and dark 24-hour entry with field hints. |
| [Expressive dial](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796997667) | Light portrait and dark landscape dials, hour selection and the switch to text input. |
| [Inline input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796999736) | Direct entry with separate hour and minute fields and 12-hour period selection. |
| [Inline scroll](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796997709) | Neighboring and selected values, AM/PM and the direct-entry button. |
| [Modal input](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796999778) | Localized text input, field hints, focus and actions. |
| [Modal scroll](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15247508630796997751) | A dark, right-to-left wheel with Japanese text at 200%. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=16576616281844384909) | Eight examples cover Baseline and Expressive, both clock formats, errors, disabled controls, right-to-left entry and host contrast colors. |

## Design findings

Google's Expressive update removed the visible “Select time” label. In the old Gallery this label occupied 28 dp in modal Input, both dial orientations, and the Input view reached from Dial or Scroll. The Baseline examples displayed their 16 dp heading. Expressive now keeps the dialog's accessible name and uses the freed space for the fields. [Google's list of changes](https://m3.material.io/components/time-pickers/#5c8e0414-7ea7-40ca-a5d8-6c122ca213c3)

The old light Expressive dial filled the active field with `#E9DDFF` and painted its digits `#201047`. The active field now uses the lowest surface container, with primary digits and a 2 dp primary outline. Focused direct entry uses the same primary emphasis. AM/PM retain their selected and unselected colors. A held period button changes shape and a cancelled press restores its resting shape. [Google's dial and input color roles](https://m3.material.io/components/time-pickers/specs/#e1dd4084-e5ff-45e3-8932-42ea605549b4) · [Interaction states](https://m3.material.io/components/time-pickers/specs/#1bf204f6-82ce-4101-91bf-5784eafbd41d)

The old Scroll drew two lines across each wheel and gave all three numbers the same color. The normal wheel now uses On surface for the selected value and Outline for its neighbors. The 12-hour inline example stacks AM, PM and the keyboard button beside the numbers. At normal text size, each neighboring value has a 48 dp tap target and the selected value has 52 dp. The modal wheel occupies 148 dp to preserve those targets. [Scroll color roles](https://m3.material.io/components/time-pickers/specs/#e966fec4-1178-487b-a250-0238d203d304) · [Inline arrangement](https://m3.material.io/components/time-pickers/specs/#df4c8401-5090-480e-be34-d97e49cbf424) · [Touch targets](https://m3.material.io/components/time-pickers/accessibility/#11910b76-0544-4265-96d4-dd120873bc2b)

At normal text size the Expressive dial uses 100 × 120 dp fields in 12-hour mode. The portrait 24-hour fields are 132 dp wide. The portrait dial measures 304 × 472 dp. A roomy landscape dial measures 572 × 376 dp. A short landscape window reduces the footer gap to keep the full 256 dp clock face. Caller-supplied input hints and errors can add height to a modal. [Vertical dial](https://m3.material.io/components/time-pickers/specs/#f2ce126b-9675-43a7-9314-b62eec57e2bd) · [Horizontal dial](https://m3.material.io/components/time-pickers/specs/#9321bf23-6b12-44e7-b1b1-058e4b0338fa) · [Modal input](https://m3.material.io/components/time-pickers/specs/#98b3a7df-fe8a-4ee4-89ec-2966b1aaf74b)

## Interaction and rendering

The native Gallery ran headless on macOS Metal at 960 × 1000 dp. Eight modal states retained their localized accessible names. Cancel restored focus to all five openers. The 12-hour Expressive input measured 304 × 220 dp with the Gallery's field hints. The control without hints measured 304 × 200 dp in the layout test. The equivalent 24-hour input measured 240 × 200 dp.

A Chrome replay found that the keyboard focus outline covered the entire active stroke. The corrected light input shows a 2 dp outer focus stroke, a 2 dp gap and a 2 dp inner primary stroke. Each digit, its caret and the input method's composition underline use the same horizontal alignment. In the scroll picker, a click near the bottom of the moving 07 row previously chose 08. Painting and hit testing now use the same rounded row bounds. Runtime tests exercise both sides of the boundary while the wheel moves in either direction.

The original system-color sheet lost its selected colors when Chromium forced the user's palette. The revised sheet uses the host's field, button, selection and disabled colors. Tests on the HTML downloaded after upload activated all 24 hour positions and all 60 minute positions. They also exercised keyboard entry, AM/PM, drag, error correction, Cancel and Save. Six wheels retained a contiguous 52 px middle target between two 48 px neighboring targets. The Chromium run reported zero page errors. At 1280 × 3147 px the downloaded HTML rendered the exact downloaded PNG.

Chrome 158 ran the release Gallery through WebGPU on Apple Metal. All 30 time-picker cases passed, with 2,130 checks. Additional pixel checks covered 12 focus and period examples, 16 field focus changes, 18 holds and cancellations, and five scroll layouts. Touch input used Chrome's device emulation. Trusted mouse clicks while the wheel was moving selected 07 at both its first and last visible pixel. The release WASM SHA-256 was `892badc6172b69322af0d6b4d1268d9350c225fa83704be92d7d2a87ae312606`.

The six Baseline captures matched the pre-change Gallery pixel for pixel. All six Expressive captures changed.

On macOS, `sh scripts/check.sh` passed provenance, formatting, Clippy, 1,939 tests, and the WASM checks. That run skipped 24 tests. A separate `sh scripts/check-gpu.sh` run passed all 21 GPU tests on an Apple M1 Max using Metal.

## Stitch readback

All ten original IDs returned the submitted HTML and PNG bytes. Re-rendering each downloaded HTML reproduced its downloaded PNG byte for byte. Each of the 13 embedded images matched its release Gallery capture.

<details>
<summary>SHA-256 of the files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| baseline-dial-horizontal | `4b0267fac30384e28615471f003b6453afc1ca03e821e8d90070132227b50dde` | `7e5f9d3aa2c750d2ab5b98cd6e517ed083a9cbd4cf0ccb4f4bd2348bd107ed13` |
| baseline-dial-vertical | `f56f16d5884b99c025ef6f0837223f77ae31674827a8305b9b550f212dd3d971` | `7e5e4e7e068d5598e062baea469a270e9c834a8fa9c5e82b077adc29b3f49b38` |
| baseline-input | `c7d4a26f33a78c9d4c9d9153d413d39e0ade1114c15a01085d948579305205e7` | `a01f1715c49336fb2f6a847bc2bfa6dcdda399d0177d18ce18c2737e2d021974` |
| expressive-dial | `1912300583d72d43e4e56763856c34c740e55475afd6d7abb7678d209ea63d74` | `581693aec16ddb637d0341d642ba0f55e2e303fac0e14ebaf6c4430a55091b87` |
| inline-input | `e560dee341a1d677bf25d46eb97cb6c20a6b6787d92b714250ec3b58cd4009dd` | `dc596d35514e7a1b0193be55ca2ef77cdf58e5f359b48afcdb7688c87cd1ec7c` |
| inline-scroll | `a94f512aebfb228e1290cbc85ffb9901c514e1644ab1f0b3ba86cfad7a458fb8` | `b2190c1732365a49ceb4cc096368a29ff1338f7e1a4ede36e8471da7ea06c0cf` |
| modal-input | `83c263dc689a76787f540afd449c2e23c3b0183f9a9ba19fce702b6657643848` | `59070d8608992bde6ef33adf3e06b04560e89e39056db101191b9a8e4362a543` |
| modal-scroll | `6ea8aa846da238d8e87f9c02e8363fbe120834d523d0cdda65d0e336eec3dad3` | `2400f7fde017183775d8d00a925d66c0b541e112482a631fd7189ff4f6d85262` |
| overview | `413eb1d56db6415422eec3379d77c3602532a5917100203969899d48899b6052` | `6b6ab1328bce3a8ad957f62f6a896a0acae4131effdb4edc1016c8628d5b3dca` |
| system-colors | `8d3532f128a7be682ef963fed1fcc1d95b11ce75f28f6243cffe8728c32698d1` | `66ed6a70c030cd47eacbbf43b5551bcf1ff9fc72c6a60f2697b13f199060fdd7` |

</details>

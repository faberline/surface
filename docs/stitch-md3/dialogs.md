# Dialogs

Material 3 defines Basic and Full-screen dialogs. An alert is a
Basic dialog for an important message or a decision. The current
component tokens cover both layouts.
[Material 3 variants](https://m3.material.io/components/dialogs/overview#e3ee7d3e-108d-44ae-80fb-5fd2ce92752d) ·
[Current tokens](https://m3.material.io/components/dialogs/specs#8e0c5daf-d82a-4963-8759-94769997de9f)

Basic uses Surface Container High, level 3 elevation and 28 dp
corners. Its usual width is 280 to 560 dp. The title uses Headline
Small. The supporting text uses Body Medium at the logical start.
An optional 24 dp icon centers with the title. The scrim uses a
32% tint.
[Basic measurements](https://m3.material.io/components/dialogs/specs#6771d107-624e-47cc-b6d8-2b7b620ba2f1) ·
[AndroidX alignment](https://android.googlesource.com/platform/frameworks/support/+/66ea9cc404a424fed77dbc050d7e6d3143ec8a6f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/AlertDialog.kt#317) ·
[Scrim token](https://android.googlesource.com/platform/frameworks/support/+/66ea9cc404a424fed77dbc050d7e6d3143ec8a6f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/tokens/ScrimTokens.kt#27)

Full-screen uses Surface and square corners. The standard header
is 56 dp tall. It uses Title Large, a leading 24 dp Close icon and
a trailing text action. The current tokens specify Surface Container
and level 2 elevation when content scrolls under the header.
Surface follows the published tokens for the header color and
height, which differ from the illustration.
[Full-screen measurements](https://m3.material.io/components/dialogs/specs#d6e47a60-fef5-4880-8885-58db05022226) ·
[Current tokens](https://m3.material.io/components/dialogs/specs#8e0c5daf-d82a-4963-8759-94769997de9f)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603662037) | Basic, Alert, and Full-screen in both directions. |
| [Basic](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757759563) | Pinned heading, scrolling content and text actions. |
| [Alert](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757755982) | Urgent message and required acknowledgment. |
| [Edit](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757759048) | Draft and discard confirmation across sizes. |
| [Full-screen](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201036587) | Header controls and scroll states. |
| [FAB transform](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=12007494129201034022) | Entry and exit from the floating action button. |
| [System colors, wide](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18072482578913012301) | Named groups, keyboard, input and system color roles. |
| [System colors, compact](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=16981460745906628681) | 320 dp, dark RTL and 200% text, with nested confirmation. |

## Findings

- The original buttons kept a focus stroke after pointer use.
  Moving over empty dialog space could tint both actions. The
  revised text actions use separate 40 dp faces within targets
  at least 48 dp high. Hover, focus and held paint use 8%, 10%
  and 10%. The keyboard focus outline is 3 dp with a 2 dp gap.
  A short Basic dialog allows 24 dp from the supporting text
  to the face and 24 dp from the face to the panel edge.
  [Action measurements](https://m3.material.io/components/dialogs/specs#7dbad5e0-f001-4eae-a536-694aeca90ba6) ·
  [State tokens](https://m3.material.io/components/dialogs/specs#8e0c5daf-d82a-4963-8759-94769997de9f)
- Touch could not scroll dialog content. Both layouts now allow
  vertical touch scrolling while the headings and actions stay
  in place. The Full-screen header changes color and elevation
  when the body leaves the top.
  [Scrollable dialog guidance](https://m3.material.io/components/dialogs/guidelines#de17dbd2-7ecf-459e-af95-0f7132a55e40)
- The Gallery stacked two Basic dialogs when a wide editor
  had unsaved changes. The wide confirmation now replaces the
  editor on screen. Continue Editing restores the draft and
  text selection. The compact Full-screen editor can present
  the confirmation above its content. The confirmation exposes
  an alert dialog and starts on Continue Editing.
  [Layering](https://m3.material.io/components/dialogs/guidelines#63783a40-cb25-46d4-9cd6-6f6ed43e4650) ·
  [Alert semantics](https://material-web.dev/components/dialog/#alerts)

## Verification

- Chrome WebGPU passed nine stages and 1,189 checks. An
  independent replay captured 182 frames. They cover keyboard
  focus, pointer and emulated touch, pressed and canceled
  actions, system colors, Reduce Motion, narrow RTL at 200%
  text, and draft and text selection across the 600 dp change.
  The verified Wasm artifact is
  `3b3cf3bba35c418a4c04e58c0a954ebc38b0b21b97e2086cb4b89ea47ca73605`.
- Apple M1 Max Metal replayed 78 Gallery frames, 48 direct
  input states and eight scroll states. Two component fixtures
  verified disabled Save and valid caller IDs. The verified
  Gallery binary is
  `573e66f115e7faf16ff90cc1dcd8504a90b905bc5851b43127d4b779ff29ec89`.
  Physical touch and spoken screen-reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,996 Rust tests and three Wasm checks. It skipped 24 tests.
  The physical Metal suite passed 21 tests. The bounded
  2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original overview presents 24 exact crops. Twenty-three
come from the Gallery. The disabled Save crop comes from a
native component fixture. Chromium independently reproduced
the downloaded 2,560 × 7,268 PNG. The seven original details
worked through their links with mouse and Enter at 320, 390
and 1,280 CSS px.

The five Gallery details use refreshed frames inside their
original image slots. The original screen and print layouts
passed 30 configurations and 20 hover checks. The pixels
outside the image slots match when the same browser draws
the old and new HTML.

The two original system-color details now use working modal
controls with focus trapping and draft restoration. Their
downloaded HTML passed 1,650 checks, six accessibility profiles
and eight exact action-spacing checks. Chromium reproduced
both downloaded PNGs at their original dimensions.

The canvas shows one Dialogs overview. All seven hidden details
remain reachable by the original links. Each detail matched its
HTML and PNG again after the visibility change.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `6233465579603662037` | `2bfb97d86c044e5670abaabe97d16b74e456ac7cfef08587f4b4621cf46a1db0` | `2bb637da8d2759816eea79a02794439e341d81aa13ccc55384df50f374b2f48d` |
| `6368523832757759563` | `9c56764a7e0f4a49e8ce01f3d38ce9fe634e02824b653895affb61c9fc23f680` | `2e23277351399aa3570ad1f29377aa567a365dc271f0a3b02836535cd5447df7` |
| `6368523832757755982` | `7ab3a39c609f5140e0d3920d4c4560c02e25927b919ce6133a6c57405e575b98` | `b0ebd800d7a2f884df0a1f9a8b30c6be0222464d65a66fb53d29b1e89830252a` |
| `6368523832757759048` | `e24cb93eaf287b870ad8c8deed2d1a723f36e2f67573dd9c916be24edcac5b1c` | `a323bb4824de07c4b4a389b590d666d1104e7dbb9f09fe04849d097f74670951` |
| `12007494129201036587` | `e897ac8f37bf6a611667d75e88d452a95b84a077cbf10545fb41363bb261c65d` | `827e16ae5f948bd5de70af0e33171d8c3d4c545997eb14d933eecf6407efc04d` |
| `12007494129201034022` | `3d70709c2a642a446f6fdbba47d0e9d77700385dd459e254e1b50667e357f2cc` | `1479c5ac3d6e40097807c4e710edacb71cf3682a46b727ff82a88406f458ca41` |
| `18072482578913012301` | `da98845d09acf53e95838c0a4358e0bb6e914bbe2c9574db0b1b3ef4f2a98b06` | `e2491d8959de90c72c9308d3e360dddcc89ea709d8dcb2fecefd253e37dab577` |
| `16981460745906628681` | `48128fdee64d22c29094b2864d4f502f41788eb4327a52b09696e212cc321e76` | `e202f93bc6e5918dfb8659aef746dbf9696ae8d8b3a7c804f3029fd8424f14a2` |

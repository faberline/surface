# Segmented buttons

Google defines the outlined segmented button in Material 3 Baseline. For Expressive, Google recommends a connected button group. Surface documents that replacement in the button-group audit. [Google version note](https://m3.material.io/components/segmented-buttons/overview#1bfde470-8e60-44c2-8901-c44445a1eed9) · [Connected button groups](button-groups.md)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15962288883649410253) | Required and clearable single selection, multiple selection, focus, press and compact layout. |
| [Baseline Gallery](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8486065319425576816) | The original outlined Baseline control with refreshed Gallery captures. |
| [System colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6433731825324787378) | An operating reference for keyboard, pointer and touch input in normal and system colors. |

## Findings

- The control uses two to five equal-width segments in one row. A normal face is 40 dp high, with at least a 48 × 48 dp target. The outline and seams are 1 dp. Content has 12 dp side insets and 8 dp between icon and label. Large labels can wrap inside a segment. When the targets cannot fit, the row scrolls and reveals the focused item. [Measurements](https://m3.material.io/components/segmented-buttons/specs#815b5481-944a-43fd-846f-a6a2dda7c513) · [One-row guidance](https://m3.material.io/components/segmented-buttons/guidelines#721de57e-31be-4903-821c-f9656f219736)
- The old Gallery drew keyboard focus after a pointer or touch activation. The 3 dp Secondary stroke now appears for keyboard and explicit assistive focus, with a 2 dp gap. The inner-facing outer corners have a 5 dp radius. The stroke paints above neighboring segments inside the same group. This keeps it visible when a dialog contains the group. [Unselected state illustration](https://m3.material.io/components/segmented-buttons/specs#04394ce4-5c14-430b-83fb-d231e6fff0a2) · [Placement inside dialogs](https://m3.material.io/components/segmented-buttons/guidelines#5debf5de-727d-4ec1-9ac0-ccff9d924e3a)
- Hover, focus and press use 8%, 10% and 10%. An already selected required radio now shows a contact-origin ripple and sends no selection message. A selected item that becomes disabled keeps the Secondary Container fill in ordinary colors. Its glyph and outline use the muted inks. Forced Colors uses the host Canvas, Highlight and GrayText roles. [Google tokens](https://m3.material.io/components/segmented-buttons/specs#67620801-b283-42fa-8e0c-f5fd81726eb4) · [Android selected ripple](https://android.googlesource.com/platform/frameworks/support/+/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Surface.kt#387) · [Android disabled selected fill](https://android.googlesource.com/platform/frameworks/support/+/f40868662ced629bbdf35a988e5a9d3a9606b76f/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/SegmentedButton.kt#558)
- The Gallery view selector uses three distinct icons and stable spoken names. Every segment within a group uses the same label type. The core Gallery now presents its single choice as a radio group and its Actions example as controlled checkboxes. The original Actions example showed a 38 × 40 dp middle target and never changed its selected state. Tab starts at the first enabled segment in reading order. Arrows move focus. Space or Enter applies the choice. [Label types](https://m3.material.io/components/segmented-buttons/guidelines#841ae241-66b2-4ff7-ad82-c68b7cda8cb1) · [Initial focus](https://m3.material.io/components/segmented-buttons/accessibility#1b1b684c-4457-4c08-aaa1-aaf2f09d8087) · [Names and roles](https://m3.material.io/components/segmented-buttons/accessibility#46f6a092-a863-46d1-9a3a-d7b819a4ad06)
- The original system-color sheet treated all 18 enabled segments as separate tab stops. Clicking and keyboard input left the selection unchanged. At 320 CSS px, the document expanded to 419 px. Its fixed colors also erased the selected-state difference in Forced Colors. The revised reference has operating selection, first-item entry, disabled and cancellation behavior, and horizontal scrolling for long RTL labels at 200% text. [Keyboard actions](https://m3.material.io/components/segmented-buttons/accessibility#f31700cb-0828-4b4c-999f-28b73a8e3b3a) · [Contrast and selection cues](https://m3.material.io/components/segmented-buttons/accessibility#41c099ce-a57c-4b5b-a1c8-cd7a6a0ce9df)

## Verification

Chrome 158 WebGPU passed seven Gallery cases and 748 checks. The cases covered normal and host colors, radio and checkbox semantics, pointer feedback, touch cancellation, pressed targets, and right-to-left scrolling at 320 dp and 200% text. The tested WASM SHA-256 was `fc140cd2370e0c1b7c2defb5d043ce64d406fdc0c5ee5e59e3908c4586d9df40`.

Independent Chrome probes captured 44 control states, 24 timing states, and 22 compact and system-color views. At 25 ms the near sample changed and the far sample kept its rest color on the already selected required segment. By 310 ms both samples showed press ink. Cancellation restored the original face. An additional four frames confirmed that mouse, keyboard and emulated touch preserve the required choice without invoking another action. The Gallery summary examples were also checked at 320 and 1,100 dp.

Apple M1 Max Metal rendered 50 Gallery frames and 30 input states. Four separate Metal frames verified that enabled and disabled selected items use the same fill in both light and dark. The disabled item had no accessibility activation target. The native checks used injected host colors. Chrome supplied emulated touch and Forced Colors. Physical touch and spoken assistive output did not run.

The downloaded system-color example passed 99 Chromium checks at 15 widths from 240 to 1,280 CSS px. The tests exercised keyboard selection, pointer and touch cancellation, focus order and horizontal scrolling. Chromium reproduced the downloaded 1,280 × 1,200 preview byte for byte.

The macOS workspace check passed provenance, formatting, Clippy, 1,967 Rust tests and three WASM checks. The default run skipped 24 tests. All 21 separate Apple M1 Max Metal tests passed. The previous multiline Gallery regression passed five runs on ARM64 with a 2,032 KiB thread stack.

## Stitch readback

The project shows one Segmented buttons board with 15 captures from the tested Gallery. Chromium checked the board and both detail links at 1,280, 390 and 320 CSS px. Two hidden instances still return their original files by ID.

All three original IDs returned the submitted HTML and PNG bytes. Chromium independently reproduced the three PNGs. The Baseline Gallery detail includes the complete 1,920 × 1,848 frame from the tested Gallery.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `e3c96918375e3acb038d9f33e9cbb7929621fd41b26f5bb07f77dc6913e4f50f` | `b97caab57465995ff6f472de4517a3b17196eb9a1ae0e8356f761eb913b88a92` |
| standard | `74ad5154fef52a222337fc407b247b4e44053f4f7d36c6320b592856e3bcde84` | `03de45123b24a99001baa6bd10e88008ec0d571d6fbe1d9ec4bc4d4d9a73bd8f` |
| system-colors | `e66f8323afdb051e4aceb750f2990a59240153ab9881fe5106abadbc6869d904` | `e0dde20e1c27a608a1a1f05bb1128dc45f1f66186d62d0c44a71a569540c2844` |

</details>

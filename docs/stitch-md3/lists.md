# Lists

Baseline Standard rows use 24 dp icons, 16 dp between slots,
and 8 dp vertical padding for one or two lines. Three-line
rows use 12 dp vertical padding. Surface keeps the 24 dp
trailing inset from the Baseline table. The one-, two-, and
three-line minimums are 56, 72, and 88 dp. Rows can grow with
their contents.
[Baseline measurements](https://m3.material.io/components/lists/specs#1e472217-a22a-4e1f-adda-5f7f1e0ad779)

Expressive Standard uses 4 dp resting corners. Expressive
Segmented adds a 2 dp gap and 16 dp group-end corners.
Both use 20 dp icons, 12 dp between slots, and 10 dp vertical
padding. Interactive corners reach 12 dp on hover and 16 dp
on press or keyboard focus. Selected corners stay 16 dp.
[Expressive measurements](https://m3.material.io/components/lists/specs#35e1b570-1ad0-45ed-9741-56552efffa79) ·
[Shape](https://m3.material.io/components/lists/specs#6e157edf-0603-4d4d-bcd4-75b5b7e3d152)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161595162) | Baseline and Expressive variants, states, and compact layouts. |
| [Multiple actions](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757758533) | Named primary and secondary actions with individual targets. |
| [Baseline Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757758018) | Square resting rows and Baseline spacing. |
| [Expansion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757757503) | Header, inline children, disabled state, and focus return. |
| [Media](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757756988) | Leading artwork, supporting copy, and compact layout. |
| [Multiple selection](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757756473) | Independent checkbox state and host colors. |
| [Reorder](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757755958) | Drag handle, separate move buttons, and fixed rows. |
| [Expressive Segmented](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6368523832757759539) | Group shapes, row gaps, and selected states. |
| [Expressive Standard](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196721407) | Contiguous rows and interaction shapes. |
| [Interactive states](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18403364732319581628) | Standalone keyboard, selection, press, and reorder samples. |

## Findings

- Mouse and touch release used to leave a keyboard focus ring.
  Rows and separate row actions now keep logical focus while
  limiting that ring to keyboard focus. Touch receives press
  feedback and releases into the resting shape. A mouse can
  still hover on a row. The focus ring uses a 3 dp Secondary
  stroke drawn inside the row. Baseline keeps a square fill
  with a rounded focus stroke, as in Google's state artwork.
  [Interaction states](https://m3.material.io/components/lists/specs#d90d8709-6ff6-4097-96f7-684f3cabc348)
- Right and Down now move to the next enabled row. Left and Up
  move to the previous one. The group wraps at its ends. Tab
  still enters at the selected row when that row is available.
  Arrow keys move focus. Enter and Space activate.
  [Keyboard](https://m3.material.io/components/lists/accessibility#9bbd55a5-6bdf-45e4-bd37-361167566615)
- Selected labels keep OnSecondaryContainer. The active Google
  Common tokens use OnSurface for state layers and decorative
  icons during hover, focus, and press. Disabled selected rows
  use 38% OnSurface in both single and multiple selection.
  Google's example artwork and platform selectors resolve
  some disabled and active colors differently. Surface follows
  the active Common tokens for these roles. Checkboxes keep
  their own glyph colors. Forced Colors uses the host's resolved
  Highlight, Button, and Canvas pairs for selection lists.
  Multiple-action, expansion, and reorder lists now also use
  the system's GrayText for disabled labels and icons.
  [Selected states](https://m3.material.io/components/lists/specs#14ecf5d9-8c2f-4cd9-81b8-98e1333e4708) ·
  [Google active tokens](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.6c818a16475113bd.json)
- Right-to-left copy now aligns each wrapped line to the right,
  including the final short line. At 320 × 240 with 200% text,
  the old Gallery pushed the list below the viewport. Compact
  or short layouts now put the title, controls, rows, and footer
  inside one touch-scroll region. Wider and taller layouts keep
  the controls and footer in place while the rows scroll.

## Verification

- Chrome WebGPU passed 42 stages and 4,135 checks. The
  separate browser replay captured 106 frames. It covered
  four-arrow navigation, held and canceled input, reduced
  motion, disabled actions, and touch-scrolling to the last row
  at 320 × 240 with 200% text. The verified Wasm artifact is
  `50eeaff6e99195c66a38222ba601e984a181036537985a612022b81180d31349`.
- macOS on Apple M1 Max rendered 81 Gallery frames and 36 direct
  input frames in Metal. Four additional cases compared disabled
  selected single and multiple rows. Chrome and Metal each
  matched eight disabled regions to GrayText across light and
  dark system palettes. The verified native binary is
  `b73aa7c082c217ea19b91f790ab06d2b6379bcbd9ef600f531433a9dd5ddd004`.
  Touch used Chrome's input protocol and direct Surface Runtime
  events. Physical touch and spoken screen-reader output did
  not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,999 Rust tests, and three Wasm checks. It skipped 24 tests.
  The physical Metal suite passed all 21 offscreen tests.
  The bounded 2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The old details shrank the 960 dp Gallery into the narrow
page. At 320 CSS px, a 16 dp label showed at about 4.3 CSS px.
Each Gallery detail now uses a current wide capture and its
own dark RTL capture at 200% text for narrower screens.
Chromium checked 72 configurations and 984 conditions across
the eight details. It compared 24 complete 640 × 1,640
compact renders against their Gallery source pixels.

The standalone state page previously showed static examples.
Its original ID now has keyboard and pointer selection,
independent actions, inline expansion, and reorder examples.
It keeps the existing static state reference. Chromium
checked 1,518 conditions across 32 configurations, including
keyboard focus, touch cancel, drag, reduced motion, and
selected and disabled colors. Two independent renders of
the original-ID readback matched the downloaded PNG.

The original overview contains 25 crops from the final
Gallery builds. Each crop exactly matches its source.
All nine detail links and both Google links worked with
mouse and Enter at 320, 390, and 1,280 CSS px. Chromium
reproduced the downloaded 2,560 × 5,692 preview.

The canvas shows one Lists overview. The nine details remain
available through their original links. Their HTML and PNG
matched again after hiding them from the canvas.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `10474328130161595162` | `6404cb47df335f9e0e09435619ba1dd43d505f42a473d52d4e10a6ee2dc03261` | `c104e765cef308e88112536307a315ccc2922ff430050934c32237dc547e06ed` |
| `18403364732319581628` | `c6c397be9fea96bec447bc48821fb3a843e79836c329970be3cfaf1bb72155a7` | `3434829cd4dd22df2774df24e97e3e7b31068953480a66d04b136edf692cb68a` |
| `2716214321196721407` | `13af54961ba35c9e3c2b0e58239e78dc64197d5899676332e393910949d94024` | `51b7e128454fb2efde253f00af4f3ca9b5171807b588053b6d91db813d7aa03c` |
| `6368523832757755958` | `e42131c2dcf94ccf2100f893a64206c8bb9f0d72977bf04c80e6a03fb6f4afd9` | `e69743c541be9c916b47a15f8ff2eea5deba44f89ef5e5147e106ab77a6ed043` |
| `6368523832757756473` | `ba965bf843a508dd95296f0ced9121ee302b75a8cedbe0da89e14008de34c740` | `fc06048ea2a7354911afbe716397d8a50c48aa9e6048e25fb6045380018618e5` |
| `6368523832757756988` | `d803e74c54c3f89e32b23342729658eea761c0c644fac41175192daaa19e4523` | `74f4d0a12a3a6147f2ac4ff37d2a9ef20560fd049dc1411ff33f68eee44a9b86` |
| `6368523832757757503` | `a804236afd4bffe06010c0d62c12e062aceafdf60989002c6ed56f0e801f6c6f` | `3b73f55b6d9c482ad2d51faf99ae3a61c544a3b5791e3192a0789b4e1278c87e` |
| `6368523832757758018` | `6ec5aee54f44d88a5a51e172fe422e8fb7e202f15f5b073737bc03a024cbd9fb` | `2ce9c44316f4e843e12b5e30192329fa3666f5f8b287654c37026da1e2da9436` |
| `6368523832757758533` | `7a3c45b45d5ef8b696fa73c7d27198cb7196f31ef22ac59300e84696245de9b5` | `2741f5407de9078c51cc5d8c1fc4589d8c61fea61446ceb09fe111c5625698e8` |
| `6368523832757759539` | `c1df5f0611abdb9af8a02375e45d12fb351aabeac391c5e43c846e214668b040` | `0dac732818c6dbd26dfb523d28bad872c98c3f981a910ec5408a917ea98f2034` |

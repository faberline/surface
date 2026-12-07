# Menus

Baseline command menus use a Surface Container backing, 4 dp
container corners, and level 2 elevation. A command has a
48 dp minimum height, 12 dp side padding and slot spacing,
and 24 dp icons. Baseline dividers use a 1 dp line with 8 dp
of space above and below.
[Baseline measurements](https://m3.material.io/components/menus/specs#500d5b66-9b09-4f2a-b900-80103ebf4cb9)

Expressive Standard uses Surface Container Low. Vibrant uses
Tertiary Container. Both use 44 dp faces inside targets at
least 48 dp high and 20 dp icons. The face has 12 dp side
insets, with another 4 dp at the group edge. Surface uses the
12 dp slot spacing for precise pointing. Groups use 2 dp
gaps when they fit and dividers when they scroll.
[Expressive measurements](https://m3.material.io/components/menus/specs#ac633cbc-9032-43ce-afab-2c88428bbdd3) ·
[Scrolling groups](https://m3.material.io/components/menus/guidelines#f42850b1-b331-4376-aedf-98a52fe51bdf)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10474328130161596695) | Baseline and Expressive variants, short layouts, states, and system colors. |
| [Baseline commands](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196724046) | Anchored commands, disabled items, and separators. |
| [Baseline submenu](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196722195) | Child placement, logical arrow keys, and layered focus return. |
| [Standard grouped](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196720344) | Grouped surfaces, spacing, and scroll behavior. |
| [Vibrant grouped](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196722589) | Tertiary surface and input feedback. |
| [Standard choice](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196723652) | Named single and multiple choices. |
| [Vibrant choice](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2716214321196721801) | Checked, disabled, and touch states. |
| [Wide system colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17173470399754923493) | Interactive menus and host color roles. |
| [Compact system colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=9093501648883752977) | Dark RTL at 200% text, keyboard, and host color roles. |

## Findings

- Up and Down now open a closed menu and focus its first
  item. A matching letter moves focus within the active menu.
  Disabled items stay focusable and ignore activation. Logical
  horizontal arrows and Escape retain focus return by menu
  layer. Tab continues to the page.
  [Google keyboard behavior](https://m3.material.io/components/menus/accessibility#b8b56397-1409-44a3-bafe-553c49a58756)
- The trigger keeps its pressed layer while the menu is open.
  Rows start a bounded ripple at the pointer or finger contact.
  Reduced Motion uses the static pressed layer. Mouse and touch
  leave the logical focus in place without showing the keyboard
  ring. Hover paint responds to the mouse.
  [Trigger state](https://m3.material.io/components/menus/guidelines#2617b13b-d87e-4802-92ca-53d9ae574673) ·
  [Press feedback](https://m3.material.io/components/menus/guidelines#326324c2-27ff-46e9-9625-98550766462f)
- At 320 × 240 with 200% text, the old upper trigger could
  sit below the viewport. In a short view the trigger stays
  visible at the chosen edge. Settings scroll by touch in a
  separate region. Taller previews also support touch on the
  existing page scroller when their content overflows. In both
  menu styles, a touch drag within the menu scrolls the rows
  and preserves the current choice.
- Expressive labels use Label Large. Supporting copy uses Body
  Small and trailing labels use Label Large. Surface follows
  the current Google token table. The pinned AndroidX
  implementation uses different text roles.
  [Google tokens](https://m3.material.io/_dsm/data/dsdb-m3/2026-12-01_23-50-07/TOKEN_TABLE.385a28e5d3bb3dd0.json) ·
  [AndroidX Menu.kt](https://android.googlesource.com/platform/frameworks/support/+/0aa28429b8b486de55bf7538540b1161c90caf2b/compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/Menu.kt)
- A row with an open child uses its ordinary 8% active layer.
  A checked item keeps its selection colors. Vibrant leading
  and trailing icons use Tertiary during hover, keyboard focus,
  and press on an enabled unchecked row. In a pair of continuous
  panels, the panel under the pointer uses 16 dp corners and
  the other uses 8 dp. When the pointer leaves the rows, focus
  determines the active panel.
  [Expressive states](https://m3.material.io/components/menus/specs#0400db52-2d34-4453-89b0-f8b3fab5788e)

## Verification

- Chrome WebGPU passed 16 stages and 1,313 checks. A separate
  replay captured 149 frames. All five Gallery routes allowed
  touch access to the complete action at 320 × 240 and
  320 × 500 in dark RTL with 200% text. All five also showed
  the full 48 dp action at 599 and 600 dp of width. The
  verified Wasm artifact is
  `55183b1ba307c17aa37f0237dacf520d812e83882f33a2a4286018dea048ecfe`.
- Apple M1 Max Metal rendered 110 Gallery frames and 40 direct
  input frames. Four short popup sweeps moved the rows, and
  five 320 × 500 page sweeps reached the outside action without
  activating it. All 21 physical offscreen GPU tests passed.
  The verified native binary is
  `9ec76e12fc100c5b92f07e8660a3a7a7637fa631c77f89fe6efd2ed659bc80ec`.
  Touch used Chrome's input protocol and direct Surface Runtime
  events. Physical touch and spoken screen-reader output did
  not run.
- The 2,032 KiB ARM64 editor test detected higher stack use
  after the menu paint change. Surface now allocates optional
  rounded clip data separately from the common node. The same
  bounded test passed five times with this storage change.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  2,003 Rust tests, and three Wasm checks. It skipped 24 tests.

## Stitch readback

The two system-color details had menu roles and controls in
their HTML. The old controls left the state unchanged after
keyboard, pointer, and touch input. The updated examples open,
navigate, select, cancel, and dismiss. They also read the host
colors and preserve the static motion and state references.

The HTML and PNG returned under both original IDs matched the
approved files. Separate Chromium renders reproduced the PNGs
at their original 1,080 × 1,356 and 320 × 1,475 sizes.
The readbacks passed 6,252 checks across 46 configurations.

The six Gallery details use current wide captures and separate
320 CSS px captures for dark RTL at 200% text. Chromium
checked 54 configurations and 738 conditions. All 18
device-scale 2 renders matched the entire corresponding
640 × 1,640 compact source image.

The original overview shows 23 exact Gallery crops. Chromium
reproduced the downloaded 2,560 × 5,392 preview. All eight
detail links and two Google links worked with a mouse and
Enter at 320, 390, and 1,280 CSS px.

After the ARM64 stack fix, fresh Gallery renders matched all
23 published crops and every wide and compact Gallery image
in the details.

The canvas shows one Menus overview. The eight details remain
available through their original links. Their HTML and PNG
matched again after hiding them from the canvas.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `10474328130161596695` | `72855e53cde292f360cb6a71e567a58702956aa3d2a501438b6a90c54d1b45f4` | `7710caecc49a105ebbfcfb2f9fa861f3069bb19559a52338e88f935042228b11` |
| `17173470399754923493` | `0ee8bb9fd80080539acc9d3b38cc26368d64104dd543332e45b2f77f21d39141` | `36b86e88746b1b2bfd6b7de1849965e56e4de23e13d0d864b962f82511e8c164` |
| `2716214321196720344` | `4e8e2502d72c077726db73bee00678c90eb555f9410f7b0c795a55bf0d64950a` | `6a181f2ae9c9ae1f6b3bf86fc8087a3871a0b281d7f3751b490b762e263953d3` |
| `2716214321196721801` | `28680a372684f84843ee2832e4f7cbfebc7f58ce8fbd99c777bc92c0b67dd96b` | `04959263a3fa9b5c4f62c92dd3eafb3c05f7e3912e203afac3db694b3a72e6f3` |
| `2716214321196722195` | `f40677a6b9e2e06dd54f25ca724a02dcf7770cc1901c4f5ec34b0837d3a88610` | `cd75e0383a8d5a031c8a31459b5b348c60efedd205d8dc8580185b3b44178514` |
| `2716214321196722589` | `bd7f078b2417d08dbded433814cddb9e7d8ee5fe2b4b7fb66ae86fde5e83a4c8` | `18ccb8b2af235886c0633ff1eaf706accd32294106890550aa7be3a0860bfa50` |
| `2716214321196723652` | `6e109fd4cd3615eea639757935c97ce0a2c94fad8c6a1a11cafa185fa6b8621e` | `7ec8688dad5637efca794d06762b25415930673fe7e260a0c8191e530989fa69` |
| `2716214321196724046` | `fc7f3482cdafdb83816324cf94bbc736e5b1180ecef903e6b005a075a3df8453` | `2c8e95bf0e81975bb32222eaf822c77b007082e88b26f3a27c90c98f8e6a3db1` |
| `9093501648883752977` | `9d71e42e42972b17b481aed4d1e136d8b9509e358e9fed9c44309e73ecd1ce15` | `b33306d41ec78fff037f368e58d82ae165d9222b745ff0bc9bcdc744e90f2ac3` |

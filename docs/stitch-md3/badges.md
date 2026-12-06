# Badges

Google publishes a small dot and a large badge with a number
or short status label. Baseline and Expressive use the same
badge measurements. The dot is 6 × 6 dp. The large badge is
16 dp high at the default text size and has 4 dp of padding
at each text edge. Google shows a 34 dp wide example for
`999+`. The label can grow for the user's type size and
language. The default roles are Error and On Error.
[Google badge overview](https://m3.material.io/components/badges/overview) ·
[Google measurements](https://m3.material.io/components/badges/specs#6dc95e61-5c80-4b78-83f9-8b971af1494a)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477897019) | Dot, count, overflow, label, RTL, larger text, destination activation and motion. |
| [Count](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876394048) | A large badge and its full accessible count. |
| [Dot](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876394291) | A non-interactive dot and the owner's notification name. |
| [Overflow](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876394534) | The visible cap and the complete unread number heard by assistive technology. |
| [Short label](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836346537) | A four-character visual sample, complete name and dismissal. |
| [Motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1271164888824269463) | Attached geometry and the badge fade. |

## Findings

- The standalone Gallery examples measured from the 48 dp
  control. The 24 dp artwork begins 12 dp inside that
  control. The Gallery supplies those insets. The dot
  overlaps the icon's top trailing corner by 6 dp in each
  direction. The large badge overlaps 12 dp horizontally
  and 14 dp vertically. The position mirrors in RTL.
  [Google measurements](https://m3.material.io/components/badges/specs#6dc95e61-5c80-4b78-83f9-8b971af1494a)
- The navigation count used a 4 dp vertical overlap at
  normal text size. It now uses the 14 dp measurement.
  As the text grows, the badge rises to preserve the icon's
  visible shape. At 200% text the vertical overlap is 4 dp.
  In a horizontal navigation bar, the badge keeps the
  4 dp overlap so it ends above the adjacent text.
  A rail can show the badge beside its expanded destination
  label as specified by that component.
  [Google placement](https://m3.material.io/components/badges/guidelines) ·
  [Rail placement](https://m3.material.io/components/navigation-rail/guidelines#9d866fc5-e27b-4b3d-aaca-7b8df55bb6cb)
- Opening the Inbox sample increased its count and left
  the unread status visible. Activating the navigation
  Inbox selected its destination and kept the unread badge
  and name. These actions now clear the badge and the
  unread part of the owner's name. The Gallery has a
  separate control for adding an unread item and showing
  the change from `999` to `999+`.
  [Google destination behavior](https://m3.material.io/components/badges/guidelines#946cac01-7a28-4a01-8188-6d781c945229) ·
  [Google accessibility](https://m3.material.io/components/badges/accessibility)

## Verification

- Chrome WebGPU passed 18 Gallery steps and 1,517 checks on
  WebAssembly binary SHA-256
  `c0b88fe10d9486a8fa6b6563158082f717ba8971d00f0927ecf09371e45f1a9a`.
  The run covered normal and overflow counts, accessible
  names, touch emulation, motion, host colors, and the
  related navigation and app bar examples. At 320 dp with
  right-to-left layout and 200% text, all 602 sampled pixels
  of the main navigation icon stayed visible with a count.
  At 600 dp, two horizontal destinations kept their
  visible labels clear of badge pixels in both reading
  directions and at 100% and 200% text. The browser test
  caught the overlap before the correction.
- Independent replay produced 50 Chrome captures and
  measured icon attachment in both directions. It confirmed
  that the badge and its unread name cleared on activation.
  Pointer and touch cancellation left the original unread count
  visible. The standalone dot and label each exposed one
  static text name. The native binary
  from the same source, SHA-256
  `46316c90b8139f6488bba631666c0328b5cd5d64c2f9f0d1fd63459d080d930a`,
  produced 28 Apple M1 Max Metal Gallery frames and 34 direct
  Metal frames. Four more native captures showed the two
  horizontal labels clear at both text sizes and in both
  reading directions. Physical touch hardware and spoken
  screen reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting,
  Clippy, 1,977 Rust tests and three WebAssembly checks. It
  skipped 24 tests. The dedicated native Metal run passed
  21 tests. The multiline editor regression passed five runs
  on an ARM64 thread with a 2,032 KiB stack.

## Stitch readback

The motion detail now measures badges from the 24 dp icon.
Its time slices use figures. Its separate working controls
use 48 dp targets and clear unread status on activation.
The downloaded HTML passed 404 checks in 26 settings across
17 widths. Chromium reproduced the preview.

The four Gallery details use full frames from the tested build.
They passed 24 screen and print checks. Pixels outside the
replaced images matched the earlier previews. Chromium
reproduced the previews from the downloaded HTML.

The visible overview contains 25 Gallery crops and links to
all five original details. The downloaded overview fit at
1280, 390 and 320 CSS px. The local browser activated each
link with the mouse and Enter. The overview preview reproduced
at 2560 × 4024 pixels. All five details kept their original
IDs and could be retrieved after hiding them on the canvas.
A replay after the horizontal bar correction confirmed all
25 crops and all four embedded full Gallery frames were
pixel-identical to the published images.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `4fe440533b39c4e30d30daa00e3ee612374fd6c5116af2135b5b2123506dc4f7` | `c32dd99a200fa0ed9aaec8b765d1d71839d3b408e0f8e1cbe15380b09c3f42db` |
| Count | `9c79461cf98da6166cb59ee301e32eae6e293dbaaa9af3addcb2be800ba07ba3` | `c07e8ae4c15b91bddbccb2a91c14ee5ff8a40054cb479cb5c4d64ab13a9dfdf8` |
| Dot | `a79baedcc9924b7a0d42b62533353afcc85ef267d81be32a14a4e3dbff003830` | `9f594dbe59caf78d1895d0832944528250e4775a8e70d876ee7ff0a6c5d025fd` |
| Overflow | `5cce1cb7ff39588ad59421dac1a4ae0358f7b7c6535d704c0c93873351bb2515` | `3343950f14e98ab8d329f7e8f43f1533a6ae1afec758204aaa6dd830a8f0e642` |
| Short label | `b4757ae1bf0066551bf9f6ee51f3d6809111215625f84aa92cf98012ecb65b81` | `a621c853c774019c07ee752d2568095edb18849393a576ea49ceab950ea22d28` |
| Motion | `5db4a1e826889f716c6829a61116888b908541b2cb0b394369c0cd747bda0372` | `09206dd422ae7eb4c5d6490f71d45f65f514d342089bd9847cd90a985da601a5` |

</details>

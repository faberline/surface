# Text fields

Google specifies Filled and Outlined text fields. Both support single-line
and multiline input. A resting field starts at 56 dp. The Filled field has
4 dp top corners and a bottom line. The Outlined field has 4 dp corners
and a full outline. Both indicators use 1 dp at rest and 3 dp on focus in
the current artwork. The Text Fields article gives both appearances the
same input behavior.
[Overview](https://m3.material.io/components/text-fields/overview#83ab732c-c40d-4470-8bc0-18e8d014acff) ·
[Filled specifications](https://m3.material.io/components/text-fields/specs#c919fd53-0013-4910-808b-920fef5abc39) ·
[Outlined specifications](https://m3.material.io/components/text-fields/specs#7c5e615a-343d-4ace-ba48-d241693eae16)

Labels stay visible. The label moves above the input on focus or when the
field contains text. The wide Gallery uses short labels. Its deliberately
long labels test the fallback at narrow widths and 200% text. The optional
counter counts committed grapheme clusters, such as a composed character,
and reads the limit with the field description.
[Labels](https://m3.material.io/components/text-fields/guidelines#d65e62c9-97a4-437c-a099-23acea26e68a) ·
[Character counter](https://m3.material.io/components/text-fields/accessibility#9c1d6843-636d-4041-adb9-f4a365a3184f)

## Stitch screens

| Original screen | What it shows |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168367612) | Filled and Outlined, input states, scrolling, and system colors. |
| [Filled](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170882372) | Filled single-line input and its bottom indicator. |
| [Outlined](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170884312) | Outlined single-line input and its floating label. |
| [Filled with adornments](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170882857) | A leading icon, affixes and a named trailing action. |
| [Outlined with adornments](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170884797) | Adornments beside the input and their compact layout. |
| [Filled multiline](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170883342) | An expanding field and a field with a fixed number of visible rows. |
| [Outlined multiline](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170883827) | Multiline text, focus and scrolling. |
| [Filled counter](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170881402) | The count, soft limit and error message. |
| [Outlined counter](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170881887) | Supporting text and the counter in the outlined appearance. |
| [Outlined placeholder](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710425111) | The placeholder in an empty field whose label has moved up. |
| [Filled right-to-left placeholder](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6470496755710427114) | The same relationship in right-to-left layout. |
| [Error indicator qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6126241326677968629) | Working fields, separate clear buttons, alerts, counters and system colors. |

## Findings

- At 320 × 240 dp with right-to-left layout and 200% text, the
  top controls left too little space to reach the bottom field by touch.
  The five gallery panes accept vertical touch scrolling. In a short
  viewport, the title and controls scroll with the fields. The
  placeholder page also scrolls when its content exceeds the viewport.
  [Text area and sizing](https://m3.material.io/components/text-fields/guidelines#fbdaf087-75ca-4434-b3bb-29a7319acdc1)
- The passive trailing error glyph uses Error at rest and on focus. On
  Error Container now marks the hovered, unfocused field. The glyph has
  an accessible name and takes no keyboard stop. A single inline glyph
  measures 24 dp, sits 12 dp from the outer edge and leaves 16 dp by the
  text. The narrow layout can place it with the error message.
  [Filled error states](https://m3.material.io/components/text-fields/specs#f157ea73-f2fd-4d99-aab3-c96bd9c91eec) ·
  [Outlined error states](https://m3.material.io/components/text-fields/specs#fbe66c7f-75ea-4f0d-bce0-7b7a36c735eb) ·
  [Icon measurements](https://m3.material.io/components/text-fields/specs#1ad2798c-ab41-4f0c-9a97-295ab9b37f33)
- The field description includes the current error. The existing
  validation channel now exposes the alert role in Web and native
  accessibility. A stable region publishes each change once. The Web
  role provides assertive urgency and atomic delivery.
  [Error semantics](https://m3.material.io/components/text-fields/accessibility#20694376-8235-4b06-9d0d-94f4e504a612) ·
  [ARIA alert](https://www.w3.org/TR/wai-aria-1.2/#alert)

## Verification

- Chrome WebGPU passed 41 cases and 6,718 checks. It used WebAssembly
  SHA-256 `858eb0df41643dd5878fd6e7685047ce1ad8b864d316cce511644162de219899`.
  The cases cover typing, keyboard focus, selection, placeholder and
  label motion, counter overflow, both field appearances and system
  colors. Four counter cases exposed a single assertive alert in the
  browser accessibility tree and wrote the message once per error
  change. The four Loading cases also passed all 453 checks on the same
  browser build.
- Independent Chrome runs captured 92 frames. Light and dark themes
  painted Error and On Error Container in the expected states for each
  appearance. Trusted emulated touch reached the last field without
  edits in short dark right-to-left views with 200% text.
- Native M1 Max Metal used SHA-256
  `abd29380d22792939c0b93ca587ec3f6d2560ed71b63b41247db7fc0488e4c99`.
  It produced 64 Gallery captures and 48 direct Runtime frames.
  These cover single error icon spacing in both directions,
  all six routes at 320 × 240 and 320 × 500 dp, Chinese text
  commit, and synthetic input composition and cancellation. A fixed-row
  editor used its inner scroll before passing remaining touch movement
  to its parent. Cancel restored the scroll while preserving selection
  and text. Physical touchscreen input, operating-system input methods
  and spoken screen-reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 2,005
  Rust tests and three WebAssembly checks. It skipped 24 tests. The
  separate physical Metal suite passed all 21 tests.
- The initial change exceeded the existing 2,032 KiB ARM64 stack
  check. Moving optional icon work out of the field builder and
  configuring scrolling before adding children reduced that call
  stack. The original test passed five times on the final binary.
  The final Chrome and Metal captures match the reviewed previews.

## Stitch readback

Ten details use new Gallery captures. At 320 CSS px, the details use
real compact captures to keep the labels and fields readable.
Chromium checked 90 profiles with 1,584 assertions and compared 32
rendered image regions with the sources. The working error study
passed 5,272 checks including editing, clearing, focus, counters,
system colors and alert delivery.

The overview shows 29 exact crops from the final Gallery. It fit 1280,
390 and 320 CSS px. Mouse and Enter opened the eleven detail links
and both specification links at each width. The eleven details are
hidden on the canvas and available by their original links. Their HTML
and PNG matched when read again after hiding. Chromium independently
reproduced all twelve previews from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `6f5614635a82460202a40485b0e3eb2b16df2dcdc3ef053f53142a3dc093e25f` | `4355fc35568bc9b934069cb48ce3c1a893a607c6a0abbb5df78039f9f5761e4a` |
| Filled | `c0fb9f26c8aa3c3d63a2e9b60dd6ff69e0ea17d0598e7cfee100707844d65c24` | `4ef997216e8d6928b0d50880a0e9f6f6f314bbb3afccb2b2e07d8940302f82de` |
| Outlined | `60c3a007296c8e1645cbd6fb12931d4507c67cf25fa479e85558be2a3059f862` | `62082ae70b50f6567fa3493123047b24bd09b0ced8210f3530421138d685d6eb` |
| Filled with adornments | `a068c048c2f472a6501db199b422223009627dea04aa323fa235ecee1525506e` | `2321a9d681614363de54169a632bd3ac45605929aed0a36e7721ee3a2b2e1950` |
| Outlined with adornments | `062334cba41a336338a431da7d80205ad53ad0d6132058c980daffbec013bc61` | `80023006b17a7bb4b414b915488dba834b04d4981c527c45e330bbbea5306d15` |
| Filled multiline | `df7e62620d1223cd2ab359caa8230edf1a668a5ed288387b0b5d1cd8ef6f1096` | `b56f9284c5f401093d8b4b76a265f120d313707e1623c7de48bb3e5218c853ac` |
| Outlined multiline | `02577ae956425e73ed4151bd44fd0f474866867722ef71690c7b859eb055434b` | `2c922643d5cfd11798c5b7beb623ce700927a9a744367fb6620b82aca6804a36` |
| Filled counter | `c7262f56f2f7d82485fbb8a7c340d31e4aab05063055f6e94d72d0e4aa466767` | `b6b289fc39049a6072286bb0f4ea752763d0774ff9f48a5f71278c12488f5f23` |
| Outlined counter | `a6acb0991f7534ce3c475511c232e7729332b90d036117ea54b35cf97ff6c86d` | `d4bf6167c5b674ced0da03b2bb0c45fdf7e6276e10faca48a77adc8bda34246f` |
| Outlined placeholder | `0ca946a8f58a65c5fd8e5f91134c02c14e821c6bf60c8dcd70a5f6c6990a7c7d` | `3c52488349cc49cf806ccde8e27a7e3e558bac0a4a145281683a4bcdebafc01b` |
| Filled right-to-left placeholder | `8f2bee4925ffe28a6bdf8c3109d6ae830cbfa92575262f8ea3bc120dca6159b8` | `71cb0429ee6670cc27813825a783a1bd3b67eb54556555eec0242860417c24fe` |
| Error indicator qualification | `52daa90eaab76ed0800af04d37f7453dc4ad8fd159ff08ddca359f1b1674c4fc` | `d47ed1ce928a37d1ee978dec3bd967ae0e1def864a71df20b3186aa4f379f6f2` |

</details>

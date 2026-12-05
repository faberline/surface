# Tabs

Material 3 defines primary tabs for the destinations at the top of a content pane and secondary tabs for related content within it. Both support fixed and scrollable rows. Google's current Tabs page lists these two variants. [Google guidance](https://m3.material.io/components/tabs/guidelines) · [Specifications](https://m3.material.io/components/tabs/specs) · [Accessibility](https://m3.material.io/components/tabs/accessibility)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Tabs family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168368269) | The original overview gathers the styles, layouts and interaction states. |
| [Fixed](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793554730) | Equal cells, two divider and indicator heights, and the selected panels. |
| [Primary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1497380704040539576) | Stacked named icons, the selected label and its rounded indicator. |
| [Secondary](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1497380704040539485) | Text labels, the full-cell indicator and a separate active panel. |
| [Scrollable](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8403679672170885013) | Leading space, horizontal content and host colors. |
| [Count badge](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793552508) | An inline count within the tab's name and pointer target. |
| [Dot badge](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793555667) | A dot beside the primary tab icon. |
| [Icon-only](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1997966182576406055) | Distinct named icons and selected destinations at regular and compact widths. |
| [Page swipe](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793553793) | The destination after a swipe across a fixed bar's content. |
| [Label fitting](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17129684216761963252) | A short label, two-line wrapping, and keyboard controls in a scrollable row. |
| [Native label fitting](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8357144088062328370) | Native snapshots of fixed and narrow right-to-left rows with large text. |
| [Clipped tab accessibility](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=18338176632130930084) | The complete name of an offscreen tab and its reveal when focused and activated. |
| [Divider](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8254924138642855695) | A 1 dp divider runs under both selection indicators in light and dark modes. |
| [Increased contrast](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5414255014090748376) | Focus, selection and disabled tabs in two contrast settings and a narrow layout. |
| [Label tracking](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2475243789688961760) | Title Small spacing and keyboard controls at normal and large text sizes. |

## Findings

- The primary indicator now uses the width of the laid-out content, less 2 dp at each end, with a 24 dp minimum. This includes an inline badge. The 3 dp primary and 2 dp secondary indicators end above a continuous 1 dp divider. The full secondary indicator still matches the cell width. [Google measurements](https://m3.material.io/components/tabs/specs#8709e887-d0ec-42b7-b411-b10cba75d5cb)
- The 3 dp focus outline has rounded corners. The active outline ends above the selection indicator so both remain visible at the same time. The normal 64 dp primary row has room for its stacked icon, label and badge. At large text sizes the row can grow. [Primary states](https://m3.material.io/components/tabs/specs#faaa054b-aa89-4d3e-aac3-e9e67a64a1d3) · [Secondary states](https://m3.material.io/components/tabs/specs#2c09c478-3b2e-45ee-ae23-553e4de1f87a)
- The Gallery uses distinct icons for the named icon-only destinations. Each labeled row uses a consistent icon and label pattern. The dot and count now have separate Stitch crops. The compact accessibility example now shows the Overview tab when its caption says it is visible. [Google guidance on icons](https://m3.material.io/components/tabs/guidelines#3f6a5a17-93b3-4037-81d4-d22eee021ca2)

The two HTML examples for label fitting and tracking now expose the tab, its selected state, and its linked panel to the browser. They support focus movement, activation and horizontal reveal by keyboard. The divider and contrast examples use captures from the tested Gallery. [Google keyboard guidance](https://m3.material.io/components/tabs/accessibility#4146be74-e75f-4aa3-b04c-8ca2ccdf36f9) · [WAI-ARIA Tabs pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/)

## Verification

Chrome 158 ran the release Gallery through WebGPU on Apple Metal. The run passed 16 cases and 1,951 checks. A separate capture pass verified 40 focus, hover, press, cancel and resting states in light and dark themes. It sampled both indicator heights, the focus stroke and the divider as separate pixels. The focused primary example kept a 2 dp gap between the focus stroke and the selection mark. Browser touch used device emulation. The release WASM SHA-256 was `c14af8fd57412da3f47c0685d1b066e53500ffd25468abe3e0d2768a68d1f61f`.

The Chrome run verified manual and automatic activation, the tab and panel names, swipe previews and Reduce Motion. It checked a 64 dp primary row with its badge. The icon-only pixel probe found five distinct destination shapes in each of two rows. At 320 dp in right-to-left layout with 200% text, the focused Overview tab fit fully within the strip after reveal. The native headless Gallery also captured nine states through Metal, including the same compact reveal and localized two-line labels.

Chromium exercised 39 controls across the two interactive Stitch specifications. It checked keyboard activation, focus reveal, disabled tabs, linked panels, narrow layout and forced colors.

The macOS workspace check passed provenance, formatting, Clippy, 1,942 Rust tests and the WASM checks. The default test run skipped 24 tests. The separate Metal check ran and passed all 21 GPU tests on an Apple M1 Max.

## Stitch readback

The project shows one Tabs board. Its 23 images show the representative layouts and states at once, with links to the 14 detail IDs. The board was checked at 1,280, 390 and 320 CSS px. The 14 details retain their original resources and are hidden from the project canvas.

All 15 original screen IDs returned matching HTML and PNG bytes. Re-rendering each downloaded HTML file reproduced its downloaded PNG. All 17 refreshed image positions in the Gallery detail pages matched their capture, including the separate dot and count crops.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| overview | `a432a40142778e79db93b4ceb78296121b280a76486abcf4bae5507648317b40` | `b7c93879f9e2d933fa17b5c48a765f6f008a0f05aac1405a1155a23c820d2f6d` |
| badge-count | `b8db36644074ef75ccf3b38dd268e90c4a856c8ef931bd8dc39c209c01319d9a` | `33a69cbe1bf5fff4a1e544936842d55c5f6dff4da0d434a5c614b2849e34016d` |
| badge-dot | `a88441ec96ec132a5b1c64d805f19345ae8c5868bd05f5cc14558674d9d2b972` | `39a0dc8a5ab8f2cee9bdb02bb7fdb44b6a3767daeed236700b24ec95c99c566c` |
| fixed | `68551049ff30507dd0b4220f4cf68ee657b043f3b705ffb601b7a602ae2218ac` | `d4988b0a29a057ee821827deb640b9275b670c843d5897f2531cbae3bfcfe26d` |
| page-swipe | `08198135eaeafd74ad6efc1ef1a0ed54d7456551eb01a1b23eb195ac36deea17` | `45099de73fa0156c965ca51b4487f46232be2e413413bb19d4dcf9b7589d0462` |
| scrollable | `2f227692a5792653a525aa20431559cea850d67c4ea1c08c3b956364e31f4272` | `35c36e02a29539dee8ed11074b97912691d21e209010327d794ed314bdfeea33` |
| primary | `a8569bb741d05f6c0360f3c134a293fc6fa77355374a6f138a63ea9c9b96bb2c` | `49447861ef5aa3f2e6134b20b62ad601871d2e1d34dcd90d291c2c6c9601174a` |
| secondary | `51594e3ce570ddc24d016cca75581a3ee9ecfb3b7fe0e050b7a9d33711e7e3e4` | `ca69b435de4661d7e25e89108b379783aa57fd8b1e78806d173a8a40631bee4e` |
| icon-only | `dfbe4dafae590c4bc795d5945bb47ca774ff6d2947ab19479d467d9740136027` | `e78a2045961667b5cd343bba0ecbc45143f9d57745bfd3cdfa03fcbdb5841e24` |
| label-fitting | `5a7d4aace274477103bc5a31a2a0bbda557f850907a506178cadb0a47844bbd2` | `3c1d45c4bc388a2786af5d2b070ea22c38137807dd02cfd07e459cfea78e4100` |
| divider-outline-variant | `7a49190437e48a20a615169b859a613c4082db78920184ff189b7359e750eeb0` | `f428165ebe22500ac9ee7aeaefcef1722a398ac6608874fd6c12e6ef8d75d98d` |
| label-fitting-native-preview | `57e9410396f570c81dc748d1592e80e52f6c8b58e2a19d38a11a5b8ad6c10302` | `33c3ae19b912aa7a3094377ea7af5f6e6ecc375561e2033fc35a9e4825aff1bf` |
| clipped-web-accessibility | `86aeaf136034b20d054944331ca95b64d896430d11a9e13f22f5d613bf381a67` | `48e355beab18c64781aba81ec973c2f47533428ee4a0ce965c65cde37d122f14` |
| increased-contrast | `686b3d0ed083de3d62a4e49450a6999e2bfea0ec2efe22c760e548254efbaf5b` | `49e79164f11a016eba7df4f1f3de889d8e592bfd714e5f08b004e374faa5de38` |
| label-tracking | `6cd0519199f7fdff827934c9f46a410b2453430fde29b203f9bfe0aff9fc2717` | `d04ab97de42386b38e2a04abb941a7b5863c511dbe63530eded9dcd9982dfb3e` |

</details>

# Carousel

Google lists Multi-browse, Uncontained, Uncontained with multiple
aspect ratios, Start-aligned Hero, Center-aligned Hero and Full-screen.
The current specification gives the six layouts one set of item tokens.
The desktop guidance describes Previous and Next buttons and optional
pagination below Hero and Full-screen carousels.
[Google overview](https://m3.material.io/components/carousel/overview#2b4fc22f-c70a-412e-bae1-572e71451644) ·
[Item tokens](https://m3.material.io/components/carousel/specs#b1c589dc-352e-41f0-b677-020555a41a9f) ·
[Desktop guidance](https://m3.material.io/foundations/desktop/components#5ddb45a1-80ce-46de-a684-27cb74bc8f82)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603662308) | Six layouts, narrow and wide profiles, navigation and item states. |
| [Multi-browse](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836342881) | Large, medium and small items, margins and rounding. |
| [Uncontained](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836344984) | Equal-size cards and the viewport crop. |
| [Multiple aspect ratios](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836344874) | Variable width, uncropped art geometry and equal gaps. |
| [Start-aligned Hero](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836346867) | Main items, trailing preview and Previous and Next. |
| [Center-aligned Hero](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836344764) | Centered artwork and adjacent peeks. |
| [Full-screen](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13231913550836346757) | Portrait preview, vertical movement and square edges. |
| [Hero controls](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1997966182576404098) | Keyboard focus, endpoints and layout direction. |
| [Emphasized settle](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15480961823199460021) | Time samples, compact layout and Reduce Motion. |
| [Pagination](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7999337687970012780) | Current and disabled dots, focus, touch, keyboard and wrapping. |
| [Rounded artwork](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15142444927642663482) | Rounded masks, photographs, interaction states and the square portrait frame. |

## Findings

- Tab could leave Hero after the first two visible items at 320 dp.
  Tab and Shift+Tab now reveal every enabled item in order. Focus
  moves without activating the item. In the horizontal Gallery
  examples, Up moves to the settings row and Down moves to Show All.
  The portrait preview keeps Up and Down for its vertical items.
  [Keyboard guidance](https://m3.material.io/components/carousel/accessibility#ce3dbf59-37f7-4c6f-8f31-ed37acd7c7fd)
- A vertical wheel could stop at the end of a Full-screen carousel and
  leave the outer page still. The page can now continue scrolling.
  Shift with a vertical wheel scrolls horizontal carousels. Direct
  horizontal input still uses the horizontal delta.
  [Desktop inputs](https://m3.material.io/foundations/desktop/components#8cfef4be-4d50-49b9-81f4-b41d3d574de3)
- The resting item uses Surface. Hover adds elevation level 1. The
  hover, focus and press layers use On Surface at 8%, 10% and 10%.
  The wave starts at the accepted press position. Pressed artwork
  uses a small change in corner radius. The 4 dp change is a Surface
  choice. The keyboard ring uses Secondary with a 3 dp stroke and a
  2 dp gap outside normal items. The full-bleed preview draws the
  ring 2 dp inside its edges so it stays visible. Disabled artwork
  retains 38% opacity over Surface. In Forced Colors, boundaries and
  pagination use host colors, including GrayText when available.
  [State appearances](https://m3.material.io/components/carousel/specs#58ddd310-38b2-4b9c-8460-d9ea1ac1779a) ·
  [Press feedback](https://m3.material.io/components/carousel/accessibility#81ef3eae-d3cc-42f0-9d83-31f0f1a45241)
- In Reduce Motion the item keeps its full size as it crosses the
  viewport. The viewport clips it at the actual edge. A fully visible
  40–47 dp small keyline remains operable. A clipped sliver stays out
  of hit testing. The Gallery labels the Full-screen example as a
  portrait device preview. Each item fills that preview's content.
  [Reduce Motion](https://m3.material.io/components/carousel/accessibility#81a32eb6-6df6-49fd-b0f6-36123fe9e14b) ·
  [Portrait use](https://m3.material.io/components/carousel/guidelines#ae0f1566-a956-4c4b-b153-d50ee20c32e7)

## Verification

- Chrome WebGPU passed all 13 Gallery steps and 988 checks on
  WebAssembly SHA-256
  `98c79633d8ec4ff74e20ee70dcedb84d15dc63c9f89a5503326a99067131b3d8`.
  The steps checked six layouts, wheel input in both axes, keyboard
  traversal and exits, desktop actions, dot wrapping, touch emulation,
  cancellation, Reduce Motion and the 3 dp focus stroke with its 2 dp gap.
  A separate browser replay recorded trusted Shift and wheel events
  moving the track by 210 dp. The same vertical delta without Shift left
  the horizontal position unchanged. The enabled and disabled states
  used the host's colors in light and dark Forced Colors.
- A separate browser replay recorded 84 frames. At a point 0.5 dp
  above the photo, the light background
  changed from RGB 253, 247, 255 to RGB 236, 230, 238 during hover.
  The 45 ms wave affected the area close to the press point. At 300 ms
  its effect reached across the photo. Pointer focus kept the keyboard
  ring hidden. Reduce Motion let fixed-size items reach the viewport
  edge during drag and kept the corners fixed during a press. All 1,764
  sampled disabled-photo pixels matched the 38% artwork blend in normal
  and Forced Colors.
- The shared browser wheel path also passed two existing Gallery flows.
  A multiline text field moved exactly 48 dp on a 48 dp event and gave
  the outer page only the unused distance at its lower edge. The modal
  navigation rail moved 23 dp forward and 11 dp back on those exact
  wheel events and kept the current item selected.
- Apple M1 Max Metal rendered 52 Gallery captures and 27 direct runtime
  frames on native SHA-256
  `3fa6281668ef5ba5dfea45b99c68457bd9d16d0b295818f7f4d47d5ff092c8a6`.
  The replay checked focus, both axes, pointer and injected touch input,
  rollback, and scrolling the parent at the final portrait item.
  Physical touch hardware and spoken screen reader output did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 1,990
  Rust tests and three WebAssembly checks. It skipped 24 tests. The
  separate native Metal suite passed 21 tests. The bounded 2,032 KiB
  ARM64 editor test passed five runs.

## Stitch readback

Seven details embed ten full Gallery frames from the passing Chrome
run. The seven details passed 42 screen and print profile checks.
In same-browser comparisons of the original and revised HTML,
all pixels outside the embedded images matched. Five of the eleven
original image placements matched the earlier replay byte for byte.
The other six showed control color differences of up to 13/255 per
channel. The published details use the passing run's frames.

The pagination study now responds to pointer, touch and keyboard.
The settle study shows the full curve at 320 dp and 200% text. The
rounded artwork study retains its two original NASA photos. The three
studies passed 1,191 checks in 24 profiles across 19 browser widths.

The visible overview contains 25 crops from the tested Gallery.
All crops match the original capture pixels. The board fits 1280,
390 and 320 CSS px. Mouse and Enter opened all 14 links at each
width. The ten original details are hidden on the canvas and retain
their IDs and links. Chromium independently reproduced all eleven
previews from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `729e1b87bd67fa1fdd625a1b764a5392fdaf44e4a8fc739c2d5604b9bd6c7c25` | `ee4b07718e935eb80516ea94c14fa9ad1ec3557c5b41dee675a0180df973cdae` |
| Multi-browse | `5f4a7a1bf2b86502e6a362a3cc20bcfa893ac0d026158e15247905643572b3c1` | `a3975ee5cb4bd1792beef0f9b2c2a80162588b8ea5dcabf8346247612efe3446` |
| Uncontained | `5e8ced911524d9500c46412f6f07d1f01e2b382e8adb4f6a3c08ffc6ca7ad73a` | `24248a38dbcd7f04c77def9d00b46d96418ab2a55fb1f08f40ef0098f1316903` |
| Multiple aspect ratios | `3d679fa5210549343324520ce5a7136393b2d3d9d19ea0976e3141ba876637b2` | `e044a0470caaa06bdfe2b479e8489f684a8df8152a634f6216cdd467b229aa54` |
| Start-aligned Hero | `03414881be431cb340b14f5901c52e206f252a7e856e347d065baf62717219df` | `3d95fedf894def8853a05fedfd4f6f0db6a91551f032f3c9d0a08a5340d0f250` |
| Center-aligned Hero | `b39f12acf2101b0c8cabd3a812f4fd9ad301843c21104386243e88d9cb2c0f0b` | `c116224f9cfc0882039ecdf32798bd0ccf5f8e9517cf841f86cea4bafc941b21` |
| Full-screen | `e39ab74791f1385bc34ba76586649774f92a3fc5ab12f7648d5e65c23735f3c8` | `b0efa568f65b8dd12f160e86f3435b7ae2a7652e42718d91151318e5f62a9a74` |
| Hero controls | `9b37dbd7f6515a99a60ea5e40cb4e824bb7b2330c0061ab6778e1888c24d3e1b` | `4c80e085e8a351fda69426891d47787d6a38c876a2f0ab60d506141bddbcbc9b` |
| Emphasized settle | `699a0fee249aa2f88d7db874857afa459315e9d47675087d238905c0b5c8e9a2` | `15d3e94f13f4b458f62e2fa5ce2e8371617955381521cf17b93ef0575e53eb59` |
| Pagination | `f45703e72d5b77bf7f2969af136a5366c9ba30f38009f67aa28eb0a8b4e0ebf7` | `89709857e8d9d463d5a5cac7cf271ebca98296e2e18b86089c6d03fa1d831ddb` |
| Rounded artwork | `c5865e5a1056361e31f0545e40af14a5bd89b07c0fba5ac05658a6b9ed58e4dd` | `95bc3ec0b056367f6cd0156ab049213ee1eed582f309b31bedd11c7d4c13f373` |

</details>

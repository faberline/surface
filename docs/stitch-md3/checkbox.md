# Checkbox

Google specifies one Material 3 checkbox with unchecked, checked
and indeterminate values. The states include disabled and error.
The 18 dp box has 2 dp corners and a 2 dp outline when unchecked.
The 40 dp state layer sits inside a minimum 48 dp input target.
The label and the box activate the same control. Toggling a mixed
parent selects all enabled children.
[Measurements](https://m3.material.io/components/checkbox/specs#13d0c8e1-1ecb-4f88-bdc5-2619f8de9d94) ·
[State examples](https://m3.material.io/components/checkbox/specs#68b47586-82ce-40c0-8e70-d67b7d844996) ·
[Parent and child values](https://m3.material.io/components/checkbox/accessibility#285a94cd-f6f2-4e03-b4fd-ae462e7f4cea)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6233465579603663583) | Values, error and disabled states, interaction, layout and system colors. |
| [Unchecked](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654345184) | Outline, text and label activation. |
| [Checked](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654344994) | Primary fill, vector check and named state. |
| [Mixed](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654341739) | Mixed dash and the parent action. |
| [Disabled mixed](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654344343) | Disabled text, a readable dash and unavailable input. |
| [Unchecked error](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654342390) | Error outline and linked explanation. |
| [Checked error](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654343692) | Error fill, On Error mark and linked explanation. |
| [Mixed error](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=17819402726654343041) | Error fill, readable dash and linked explanation. |
| [Qualification](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=4821335763360994953) | Parent and child values, input, focus and narrow layout. |
| [Native Forced Colors](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=13845360863178409830) | Canvas, SelectedItem, GrayText and readable marks. |

## Findings

- The dedicated checkbox page uses `checkbox_with_options_and_display_contrast`.
  The Gallery home card also exercises the compatibility `checkbox_with`
  entry point. Its box measured 20 dp and used Primary for the unchecked
  outline.
- A pointer click left the Secondary ring and focus tint visible after
  the pointer moved away. The ring and focus tint now follow keyboard
  and assistive focus. The ring is 3 dp wide with a 2 dp gap outside
  the 40 dp state layer. Both the label and the box keep one input target.
  [State examples](https://m3.material.io/components/checkbox/specs#68b47586-82ce-40c0-8e70-d67b7d844996) ·
  [Label activation](https://m3.material.io/components/checkbox/accessibility#5ace013f-026a-4aed-8540-7a6e48273cdf)
- The earlier press colored the whole circle at once. The shared
  runtime now grows a wave from the press point inside the 40 dp
  circle. An unchecked press uses Primary at 10%. A checked or mixed
  press uses On Surface at 10%. Errors use Error at 10%. Reduce Motion
  uses the steady press layer. The layer uses the mouse hover state so a
  touch release also returns to rest when a host dispatches touch directly.
  [Interaction states](https://m3.material.io/foundations/interaction/states/applying-states) ·
  [State examples](https://m3.material.io/components/checkbox/specs#68b47586-82ce-40c0-8e70-d67b7d844996)
- The Gallery's three error explanations aligned left in right-to-left
  mode. They now align to the reading start on each line. The visibly
  linked explanation and the invalid state keep the error identifiable
  with a system palette.
  [Accessible labels](https://m3.material.io/components/checkbox/accessibility#a8382ee7-5131-4a8b-a120-ce8e640a993b)

## Verification

- Chrome WebGPU passed seven Gallery cases and 689 checks on
  WebAssembly SHA-256
  `b3fd9b66f298e7efa3064335709c703de7dd4e24413f3bdfc1254dd8dca48d68`.
  Tab skipped the disabled mixed value. Space and Enter each sent
  one request. Both touch cancellation and release outside left the
  value intact. The tests checked the three error values, linked help,
  light and dark colors, and the compact RTL layout at 200% text.
- Independent Chrome replays recorded 58 frames. After a pointer
  click, the same checkbox kept its logical focus with no keyboard
  ring or focus tint. A held press first changed the near sample and
  left the far sample at rest. The completed circle covered both. This
  also held for each of the three error values in light and dark themes.
  In the 320 dp dark RTL frame, the last line of the mixed error help
  had 10 dp of right space and 220.5 dp of left space.
- Apple M1 Max Metal rendered 40 Gallery images on native SHA-256
  `ca42faa9cd5b2683197d3e022596d6cdc63a916d9e55e04ef290b31055248d82`.
  Native profiles exercised wide light, compact dark RTL and injected
  light and dark system colors. A further 28 timing samples used the
  direct runtime with mouse and injected touch events. At 400 ms and
  1,100 ms after touch release, the sampled area was back to the
  background color in normal and reduced motion. The value remained
  checked. Chrome emulated touch and Forced Colors. Physical touch
  hardware and live screen reader speech did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy, 1,991
  Rust tests and three WebAssembly checks. It skipped 24 tests. The
  separate native Metal suite passed 21 tests. The bounded 2,032 KiB
  ARM64 editor test passed five runs.

## Stitch readback

The seven Gallery details use their original crops. The full source
images downloaded from those details were byte-for-byte equal to the
final Gallery captures. Between the original and revised HTML, all
rendered pixels outside the embedded crops matched in the same
Chromium build. All 42 screen and print profiles passed.

The qualification and Native Forced Colors studies use operable
checkbox controls. Their parent, child, error and disabled examples
passed 624 interaction and layout checks across 19 widths. In light
and dark Forced Colors, mixed values keep a readable dash. Disabled
controls use GrayText.

The visible overview contains 25 exact Gallery crops. It fit 1280,
390 and 320 CSS px. Mouse and Enter opened each of its 12 links at
all three widths. Each of the nine details retains its original
resource ID and is hidden on the canvas. Their HTML and PNG were
retrieved again after the layout change. Chromium independently
reproduced all ten previews from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `43ac1686152f4a6dd69f4697f1b5cdc6bf26e5efa4e0f0b2739c5c67315c8191` | `726980eb13c0b45383e02ff8a6ee735a2a333b52827b5a526473446f6f0214f2` |
| Unchecked | `b84932f19b0425eaa5c384fcfafac04b72b5e12bad3b760f40d6d062bd039d54` | `58d32ef6d36619502f71aeea01d2d82e0231342b1ad0ddfa4b28c47cc3ba1d2b` |
| Checked | `6228749417767ee497940d4a115beb89bea2501f2e87b8bdb2db25e7e7c0bb1a` | `7d3053001f50f1f014ce7cf20051bbd3fc624fbf6561021a1851fda229f6d1d2` |
| Mixed | `06bf104c8ad19972aebbe8b62d3e9025764423edf3cb91f6c1e1fefefe7cd02a` | `11db31ffc957c20f544019ee26eac02c45d4ce2adec4259ec70fe3c76c49a178` |
| Disabled mixed | `3a041015fb1e0dbbc5a1d502e37783764380bca8efa20345616992d803828213` | `4c6cfca4a31b96b88205bbaaf0ebbcb4ee2b674292339014697f59fe55d2d4d5` |
| Unchecked error | `bd5a818577c084538044a55fc897ae089c1de45d418854a654e180a15286800c` | `346813332f142385b23ee5950292777b10aa0014f8973b96967553f927eb54df` |
| Checked error | `65765b82c26c89caa5c86461c76aa5be13457d529c07b4f6af6759e98f7e0685` | `1d5aa92ca36467c57cb924869ad8b8ea859c58dc23dec30dec331813f4e2475a` |
| Mixed error | `8a14df05e60781dbf161c657a70c04d3b8e0de972ce120ccea0ececfea5b9804` | `bcd4dad0eafd626186892c67cda242194931a4863be692a68301f0a1be81294a` |
| Qualification | `846932b7f1f91de8126963a1083c320eaafff9af2c15cf9cc1214a3e0bf25c92` | `89e9beed64bde5cebd38837fa8f06f6eaa3daa272552c61f43e73b7861bc8d0f` |
| Native Forced Colors | `cb8de484ffbd026431f8ff2ab751aec70d6c11ffa8d553a238ae0acd3f4c62dd` | `c1a2d4eca043523302e8932031e0b2873b61086f36cd5b56a5f320eb1503afb0` |

</details>

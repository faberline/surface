# App bars

Google publishes distinct Baseline and Expressive top app bar
specifications. The Gallery covers Small, Medium Flexible,
Large Flexible and Search. It includes Small with centered
text and a contextual action example. The Baseline Medium and
Large entries below describe the published historical forms.
Google recommends the Flexible forms for new pages.
[Google variants](https://m3.material.io/components/app-bars/specs#4c456959-a055-44c7-a515-7f028b00b85b) ·
[Baseline specifications](https://m3.material.io/components/app-bars/specs#b13f2966-24b6-40d4-b42a-32371e86086a)

| Variant | Expanded height at default text | Heading |
| --- | --- | --- |
| Baseline Small or Center-aligned | 64 dp | Title Large |
| Baseline Medium | 112 dp | Headline Small |
| Baseline Large | 152 dp | Headline Medium |
| Expressive Small | 64 dp | Title Large |
| Expressive Medium Flexible | 112 dp or 136 dp with subtitle | Headline Medium |
| Expressive Large Flexible | 120 dp or 152 dp with subtitle | Display Small |
| Expressive Search | 64 dp outer bar, 56 dp entry | Body Large search label |

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family board](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=15526804452477895456) | Current variants, historic comparison, responsive layout and input states. |
| [Small](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876393805) | A single heading line and the available actions. |
| [Centered Small](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876392590) | Centered title and subtitle. |
| [Medium Flexible](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876393319) | Expanded title and subtitle. |
| [Large Flexible](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876393076) | Expanded title, line breaks and subtitle. |
| [Search](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876393562) | The Search app bar and the Search View it opens. |
| [Contextual](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=7255075314876392833) | Actions for an explicit item selection. |
| [Notification badges](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=1997966182576403916) | App bar actions with named notification badges. |
| [Motion](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=10495975905843960942) | Scrolling, visibility and the Search transition. |
| [Variants](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=6453562415972149421) | The variants at desktop and narrow widths with keyboard and pointer input. |

## Findings

- The Search entry used the full 800 dp available in the
  960 dp Gallery. It now uses the available width through
  312 dp and grows beyond that when half the available width
  exceeds 312 dp. It is centered between the outer controls,
  with 8 dp gaps. The label can align independently. At
  320 dp and 200% text, the Gallery uses the short visible
  label and keeps the full accessible name.
  The older plain Search builder accepts multi-line labels
  from applications that use it.
  [Google width example](https://m3.material.io/components/app-bars/guidelines#1bffdb04-d133-422b-9383-118a8fa8aa05) ·
  [Google Search dimensions](https://m3.material.io/components/app-bars/specs#9d6560b0-6cf0-4f9f-a3b1-5cb685d90a0d)
- The Search entry used Surface Container High at rest and on
  scroll. It now uses Surface Container at rest and Surface
  Container Highest on scroll. The older general app bar
  used a shadow on scroll. The outer app bar now separates
  from page content with the Surface Container fill.
  The ordinary leading icon uses On Surface. The Search
  app bar's outer leading icon uses On Surface Variant.
  [Search colors](https://m3.material.io/components/app-bars/specs#e2c0a4b4-b967-42e4-bee6-3725c431449b) ·
  [Scroll colors](https://m3.material.io/components/app-bars/overview#4cd5fcab-7a8d-4051-9f4f-118ac48fc2e0)
- The Search entry previously painted the same pressed color
  across the surface. It now starts its ripple at the
  pointer contact and uses a 3 dp focus ring with a 2 dp gap
  for keyboard and assistive focus. Search View opens from
  the measured bounds of the entry. Reduce Motion uses the
  target bounds directly. Forced colors use a host edge.
  [Interaction](https://m3.material.io/components/app-bars/accessibility#f3f5467c-ca14-47c8-9647-dbd60584190d) ·
  [Search transition](https://m3.material.io/components/app-bars/guidelines#f584a582-a06b-4792-b9ea-49146fca8345)
- The 320 dp Gallery could use up to six lines for a small
  title at 200% text, and three for a flexible title. The
  Gallery now uses page copy that fits one line in Small
  and the collapsed pose, and up to two lines in the expanded
  flexible forms. The top bar's first keyboard stop is its
  leading action, which returns to the Gallery overview.
  A partly hidden bar moves focus to an available control
  when its action row becomes clipped.
  The badge sample enters at Activity, its first app bar
  action.
  [Headline guidance](https://m3.material.io/components/app-bars/guidelines#42b3110b-2f47-4640-8fd5-4506156e29f8) ·
  [Initial focus](https://m3.material.io/components/app-bars/accessibility#edb9996f-9180-4b1d-8174-cfcad3297b20)

## Verification

- Chrome WebGPU passed 12 Gallery steps and 798 checks on
  WebAssembly binary SHA-256
  `50778ab4cc08dea78866aae11f2b7b40f5c5d02f937cafe691c4268f4bf133c9`.
  The run covered keyboard entry and return, canvas paint,
  Search editing and focus, disabled actions, badge actions,
  wheel and simulated touch, reduced motion, and narrow text.
  At 960 dp the new Search entry measured 396 dp in a
  792 dp lane.
- The same WebAssembly build produced 102 independent Chrome
  captures. The independent responsive run checked 32 Search
  layouts between 304 and 1,440 dp and 24 heading layouts at
  304, 320 and 336 dp. It covered both reading directions and
  200% text. The native arm64 binary from the same source,
  SHA-256
  `2a87564769e76d838e858ae1c23d5d0b50cdea7a1fc46c67eae348ad33f74756`,
  produced 39 Apple M1 Max Metal Gallery frames and 18 direct
  native frames. Direct Metal also confirmed soft wrapping and
  explicit line breaks in both directions on the earlier
  public Search entry.
- `sh scripts/check.sh` passed provenance, formatting,
  Clippy, 1,977 Rust tests and three WebAssembly checks. It
  skipped 24 tests. The dedicated native Metal run passed
  21 tests. The multiline editor regression passed five runs
  on an ARM64 thread with a 2,032 KiB stack. Physical touch
  hardware and spoken screen reader output did not run.

## Search after a viewport resize

The Search demo now starts each transition from the entry
measured in the current viewport. Previously, opening
immediately after resizing could start from an earlier
layout. Closing could also use that earlier position.

Closing returns focus to the entry immediately. The retiring
view remains visible without accepting input while the
current position is measured. Escape can cancel a pending
opening after focus has moved within the page. Reduce Motion
continues to open the full viewport on the first frame.

The Gallery regression tests use the real Runtime and text
layout. They cover immediate opening after 420, 700 and
960 dp, closing after both growth and shrinkage, Escape while
waiting for layout, contextual selection, single result
activation and Reduce Motion.
[Google Search transition example](https://m3.material.io/components/app-bars/guidelines#f584a582-a06b-4792-b9ea-49146fca8345)

## Stitch readback

The original variants detail let its content extend past a
narrow window and used inactive controls for Search. It now
reflows and opens an editable Search View. The motion detail
used incorrect collapsed heights and icon buttons with
small targets and missing names. Its current examples use a
64 dp collapsed bar, named 48 dp targets, and focus return
from Search.

The variants and motion details passed 1,435 and 1,116
checks respectively at 17 widths. Chromium reproduced both
previews from the downloaded HTML.

The visible overview contains 30 Gallery crops and links to the
nine original details. The downloaded overview fit at 1280,
390 and 320 CSS px. The local browser used both mouse and Enter
to activate each link. The seven Gallery details use full frames
from the tested build and passed 42 screen and print checks.
Chromium reproduced all ten previews from the downloaded HTML.

<details>
<summary>SHA-256 of files downloaded from Stitch</summary>

| Screen | HTML | PNG |
| --- | --- | --- |
| Overview | `6a24d671aedd2f5894680b4efd0d5aa513ad2bdbebc20b06efbf6ebffba26f36` | `dfb90140bc1ac8d413c6b1515c6c94c3483608e81305aabef21b42f8f2591f84` |
| Small | `8a9026b0f0e6f2139baf5a322ab4228a453d87eb28bd6b8b23558e7e0065266c` | `cc266e7f95d9329012ce781f27194d752eb0521bbeebae6082cbb4fdec159031` |
| Centered Small | `21652f8e0c4bed5b00e5ec7cd9d337132d4eeffda095fa8aadd4b5a0d7f72c15` | `36b0efe303c0241f36de9ef59ca1968d205287eccf30b411966af0652b1726b9` |
| Medium Flexible | `52477dfe67c87a511127f3a6e212f79b6803c538cf2b215be8fd5885fba4c35c` | `bf7149e4053a82bf91e8ff4e91b5225507e7b0163f3ebd1d10b5f668328a08e7` |
| Large Flexible | `9ce319a4520e448eecd848b53fca24eda1adac6c803f647702e5a543cc88f02d` | `a1c2b83d82411b15e2169973232e78647341789f83565230de1ed42b6d00c862` |
| Contextual | `579144d549094d2a4e0f7233e3df70d4cda781d63084203af2f6f165656dc50c` | `ccfdbc5bb6d1198f0022f3d6923a6dd574dc41fa9590b0f78f5e201d83a29f95` |
| Search | `63a1fbf08dccf586b6e37d41f21ad884cac1bb048bcfc8bfac76166142a87b96` | `a7c2b292b906e9f6290e361e28b66f173c1eb62f485b356e2e41534404edff5b` |
| Notification badges | `b3e8910bf70707d10efe757f49c7a5d707d8a60e14c27b7ae3cc9775dd6ca0cb` | `a6fe38c1678bbd63b0c830960757792e58d80f2ca11884bce409860ad0baac65` |
| Motion | `5df0458171d7dbc58c22270a09bafdd862fcdcc37c143d9d57f6e04887e98f38` | `4dad4114353440d2836a32e49ca575f3413f7978f69a42fc4a7ca0dc77061e73` |
| Variants | `b40156fd7e05a417684a230d186c7cc5832c454cf617dab2b19a65acb331788e` | `d757099c275643f54829c7a447cd6d53562ab897eb547e0a1fe089e8e6d6b6a5` |

</details>

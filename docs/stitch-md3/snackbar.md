# Snackbar

Material 3 has one Snackbar style. It can show a short message,
one text action, and a separate Close button. It appears at the
bottom of the screen and allows the user to keep their focus.
The surface uses Inverse Surface. Its text and Close glyph use
Inverse On Surface. The action uses Inverse Primary. The surface
has 4 dp corners and level 3 elevation.
[Configurations](https://m3.material.io/components/snackbar/specs#645d590c-af7f-4d7c-8e02-4c755043fa7d) ·
[Color and tokens](https://m3.material.io/components/snackbar/specs#200c7ca0-830a-470e-afb4-4e3e3fef45c9)

The measurement diagram and component tokens give 48 dp for
one line and 68 dp for two lines. The compact guidance also
lists 64 dp for two lines. Surface follows the measured 68 dp
and lets larger text grow. The close control has a 24 dp icon
inside a 48 dp target. The panel uses a 16 dp leading margin.
An action without Close leaves 8 dp at the trailing edge.
[Measurements](https://m3.material.io/components/snackbar/specs#0ec4a29b-5fb0-4cee-902f-a2a746354e65) ·
[Compact guidelines](https://m3.material.io/components/snackbar/guidelines#57e8cc18-31d6-4bab-ae1f-129635dec8a3)

## Stitch screens

| Screen | What the audit checks |
| --- | --- |
| [Family overview](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=11082662987168369583) | Presentation, response and accessible adaptation. |
| [Text](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793553445) | Message only and passive expiry. |
| [Action](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=5026214289793554382) | One action and a separate Close button. |
| [Keyboard dismissal](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=8254924138642857186) | Shortcut, dismissal, and focus after closing. |
| [Persistence](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=2688342945974790377) | Timed feedback and the message that waits for a response. |
| [Pause, swipe and ripple delay](https://stitch.withgoogle.com/projects/6811023535439388917?node-id=e2042e6b11fb43828ec69f3220c5222a) | Hover, focus and touch hold pause; swipe to dismiss; the 150 ms touch ripple delay. Design only, not audited against a render. |

## Findings

- The original action and Close used 8% hover, 0% focus and
  12% held ink. They now use 8%, 10% and 10%. The rounded
  outline follows keyboard or assistive focus. Each control
  uses its own inverse color for the outline and state layer.
  [State tokens](https://m3.material.io/components/snackbar/specs#200c7ca0-830a-470e-afb4-4e3e3fef45c9)
- The long Snackbar covered the focused trigger at 320 × 320
  with 200% text. The Gallery now measures the panel and
  scrolls the current focus above it. The panel stays at the
  bottom. Closing within the original section restores the
  trigger. If the user changed sections first, focus returns
  to the selected section tab.
  [Unobscured focus](https://m3.material.io/components/snackbar/guidelines#690160bb-edc3-48bb-83d8-ef5dbef8b3f6) ·
  [Focus return](https://m3.material.io/components/snackbar/accessibility#41362bb9-9d42-4f16-a809-a7ad2ce0f615)
- The short last line of a wrapped RTL message was left-aligned.
  Each line now aligns to the logical leading edge. The message
  uses 14 sp through the Body Medium role, a 20 sp line height,
  and 0.25 sp tracking for the static font.
  [Layout](https://m3.material.io/components/snackbar/specs#0ec4a29b-5fb0-4cee-902f-a2a746354e65) ·
  [Type token](https://m3.material.io/components/snackbar/specs#200c7ca0-830a-470e-afb4-4e3e3fef45c9)

The text-only example expires in four seconds and leaves equivalent
feedback beside the trigger. The actionable examples wait for a
response. Two queued messages appear one at a time. The outgoing
paint stays non-interactive, and Reduce Motion settles it immediately.
[Timing](https://m3.material.io/components/snackbar/guidelines#4847ca62-bc91-4259-8402-c2247e39361e) ·
[Persistent feedback](https://m3.material.io/components/snackbar/accessibility#127f5547-7068-4d5d-a6bd-ff97096d1139)

## Verification

- Chrome WebGPU passed all eight Snackbar stages and 313 checks.
  They covered passive expiry and persistent feedback, queue order,
  separate action and Close, keyboard and pointer states, focus
  visibility at 200% text, RTL text ink, cross-section focus return,
  outgoing paint without live controls, and Reduce Motion.
- Independent Chrome WebGPU runs captured 97 frames from WebAssembly
  `bfcd7d7014deb204020867ef677cd92e440c6c02a8dce21f7046a28ad2d46613`.
  At 320 × 320 and 200% text, the focused trigger and both settings
  controls used their full 48 dp targets above the panel in LTR
  and RTL. Pixel checks compared focus, hover, press, and release
  for both controls. The browser also checked forced light and
  dark colors, emulated touch and Reduce Motion.
- Apple M1 Max Metal rendered 32 Gallery frames from
  `436187aad432f3436f4cdc0e95f05920a31394e2f1fffedcaca21ebbe90ece74`.
  Another 32 direct Runtime samples covered mouse and touch
  transitions with normal and reduced motion. The macOS AccessKit
  check confirmed a polite status, two separately named actions,
  persistent feedback after passive expiry, and focus restoration
  after assistive Close. Physical touch and screen reader speech
  did not run.
- `sh scripts/check.sh` passed provenance, formatting, Clippy,
  1,993 Rust tests and three Wasm checks. It skipped 24 tests.
  The physical Metal suite passed 21 tests. The bounded
  2,032 KiB ARM64 editor test passed five runs.

## Stitch readback

The original overview shows 25 exact Gallery crops. Chromium
independently redrew the downloaded HTML to the exact 2,560 × 6,336
PNG. At 320, 390 and 1,280 CSS px, all four original detail links
and three Google links worked with mouse and Enter.

The text and action details use full frames from the passing
Gallery run. The embedded frame updates preserve the pixels
outside the image slots. The keyboard detail combines a labeled
static focus diagram with two updated Gallery frames and passed
221 checks. The persistence detail now has working, separately
named action and Close controls. It passed 700 checks for timing,
keyboard and pointer input, scale, layout and system colors.

The canvas shows the original overview. The four hidden details
retain their original IDs and links.

| Original screen ID | HTML SHA-256 | PNG SHA-256 |
| --- | --- | --- |
| `11082662987168369583` | `b41df4859ee2a6cf92997c73b4c925a3f52ab6755470923ae3b1056ef316a241` | `ec30cebb241173ed367b2068ab84cb8a0566d90c2d23696b93c2e5f654339f45` |
| `5026214289793553445` | `616b4dc8087ef48b733ed56e007c8c667a9eb166be2b36e58d8ac5d62704c9de` | `3f539f587c5252c27a0b23565bcdb0158194a3d58b4681b9364dd41af25e1bc9` |
| `5026214289793554382` | `9459be762185ea010169616be06f9350be7dfdbfc206bca326a98c6e93ee12e9` | `cfe229f4eb0cd6c8f25d7b1a8b068fcf675e1c9eb183b185a657e9bb35b2083b` |
| `8254924138642857186` | `9cb00abbca8a3131fffc402239f72e3e90403fb6cdc972d41808a9290f3006f3` | `2aeb940780e478957897c4fa0fa4c33ed76e217190206f68137d98982e5075d7` |
| `2688342945974790377` | `03805e627853a43f47a628eb6e31eab73d62ea089e3cbdf1ac90d04d175334c4` | `b6e73ca5884d96b60e6a02d728c2acdde34ae2b9a98ca8eb9918389ab3b173ae` |

# Surface v0.1.91 Tabs page swipe runtime

Source commit `500b1df2898fee796f5c20ee5f44a4be5fae03a4` is a direct child of `499dd3979b2bf0a715bc04a290c626f85a9634c0`. Its tree is `6162449f6007de6730816c235f895d662fe36f23`. The manifest covers all 729 source files.

The local workspace checks passed 1,671 Rust tests and all three Wasm checks. A separate run on Apple M1 Max passed 20 Metal tests. The native Gallery ran twice in each profile. It checked keyboard selection and active panel paint in light mode and at 320 dp in dark RTL with 200% text. Each of its 12 original captures matched through Page.screenshot, CLI and MCP. The harness observed zero visible windows. [Compact native capture](portable/native/run/repeat-1/compact-dark-rtl-200-secondary-selected.png)

Chrome WebGPU passed 405 ordered Material steps and 34,377 checks. M405 and M406 verify the paint-only preview, cancellation, one controlled request on release, disabled-tab skipping, RTL touch input, keyboard action and Reduced Motion. The capture reader checks the original panel colors. [Light preview](portable/browser/run/artifacts/material-tab-page-swipe-light-preview.png) · [Light after selection](portable/browser/run/artifacts/material-tab-page-swipe-light-arrived.png) · [Compact RTL after selection](portable/browser/run/artifacts/material-tab-page-swipe-dark-rtl-200-arrived.png)

The native evidence covers settled panels and keyboard. Physical native touch and live screen-reader speech remain open.

Read the [exact build and replay commands](portable/reproduction/README-r3.md). Check the sealed source, logs, original captures and independent readback from this directory.

```sh
python3 -E -B portable/readback.py --root portable \
  --seal 102b83da48597c625ce48f83fab3c79f38329de9ac957d962558d572e70887f0
```

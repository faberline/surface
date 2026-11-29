# Surface v0.1.91 Tabs page swipe runtime

Source `a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9` is a direct child of `499dd3979b2bf0a715bc04a290c626f85a9634c0`. Its tree is `dea43b705fb118653a7341e104104cfc5536095f`. The source manifest covers 729 files.

The workspace checks passed 1,671 Rust tests and all three WebAssembly checks. A separate run on Apple M1 Max passed 20 Metal tests. The native Gallery ran twice in each profile. It checked keyboard selection and active panel paint in light mode and at 320 dp in dark RTL with 200% text. Each of its 12 original captures matched through Page.screenshot, CLI and MCP. The harness observed zero visible windows. [Compact native capture](portable/native/run/repeat-1/compact-dark-rtl-200-secondary-selected.png)

Chrome WebGPU passed 405 ordered Material steps and 34,377 checks. M405 and M406 cover trusted swipe preview, cancellation, one controlled selection request, vertical scrolling, disabled-tab skipping, RTL touch, keyboard action and Reduce Motion. The test completes each page's animation frame waits while that page stays in the foreground. The offline reader checks the original panel colors. [Light preview](portable/browser/run/artifacts/material-tab-page-swipe-light-preview.png) · [Light after selection](portable/browser/run/artifacts/material-tab-page-swipe-light-arrived.png) · [Compact RTL after selection](portable/browser/run/artifacts/material-tab-page-swipe-dark-rtl-200-arrived.png)

Native physical touch and live screen-reader speech remain open.

Use the [replay instructions](portable/reproduction/README.md) to reproduce the build and capture. The archive contains the source bundle, original logs, original captures, and offline readback.

```sh
python3 -E -B portable/readback.py --root portable \
  --seal 12cf97e1af1a89e98634eae5f411bda04c696e18d242293b6c1c15b75e95f3b5
```

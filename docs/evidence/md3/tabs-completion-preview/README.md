# Material 3 Tabs preview evidence

The Tabs family includes Primary and Secondary variants, fixed and scrollable
layouts, label-only, named icon-only, icon-and-label, and optional dot or
count badges. The application owns selection and activates one related panel.
The fixed layout has an opt-in content swipe. The gallery tests verify the
preview, cancel and commit paths, disabled tabs, focus, arrow keys, explicit and
automatic activation, and adaptive sizing.

- [Google's Material 3 Tabs](https://m3.material.io/components/tabs/overview)
- [Android Developers Tabs](https://developer.android.com/develop/ui/compose/components/tabs)
- [Android Material component anatomy](https://github.com/material-components/material-components-android/blob/01531388117b6d3c77161ae5f72341eb42bad995/docs/components/Tabs.md#anatomy)
- [WAI-ARIA Tabs pattern](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/)

The Web runner source is `97146421b1dba7d3410078eca041ba6469765136`.
The app binary and Web Gallery came from
`77535721d3b1ab8cf5200e3876b1e2c794e2f790`. Only the Rust E2E test
files differ between those revisions. The preview passed 421 ordered
Material steps and 35,912 checks in Chrome 158.0.8127.37. The window guard
observed no visible windows or surviving processes. This evidence precedes
the integration of the shared typography prerequisite and the final Tabs
candidate against GitHub main.

## Desktop evidence

Run the Material Gallery at 960 × 800 and at 320 × 960 in dark right-to-left
mode with 200% text. Use the keyboard to move focus from Overview over the
disabled tab to Activity, then select Activity and check the linked panel.
Compare the original PNG bytes from Page.screenshot, CLI and MCP.
The native accessibility projection tests check selected state and both sides
of the relation between the active tab and its mounted panel.

The separate native GPU fixture uses the same Gallery and Runtime code. It
injects logical-coordinate pointer events into Runtime and applies Increased
contrast through the public Runtime setting. It checks that a click on a
disabled tab leaves the selection alone, that a click on an enabled tab
selects its panel once, and that focus can move without changing the
selection. It records painted selected labels on the native GPU. This
fixture uses native direct capture. The stock Gallery tests cover the three
screenshot transports separately.

## Web evidence

Run the Material WebGPU Gallery in headless Chrome. M286–M289 check tab and
panel links, focus and fixed or scrollable interaction. M401 and M402 cover
badges. M405 and M406 cover page swipes and cancellation. M409 and M410 cover
Forced Colors. M413 and M414 cover named icon-only tabs. M417 and M418 cover
label fitting and keyboard reveal with clipped tab semantics. M421 covers
divider paint. M422 verifies the browser's Increased contrast preference
in both themes, preserves geometry, disabled state and the linked panel,
and compares focus and selection paint. Browser touch uses injected touch
input. Native physical touch, OS contrast notification delivery and spoken
screen-reader output have no run evidence in this headless acceptance.


## Read the captured evidence

Run these commands from this directory. The browser readers use Pillow.

```sh
shasum -a 256 -c SHA256SUMS
python3 browser/tools/verify_pixels.py browser/captures
python3 browser/tools/verify_clipped_tabs.py browser/captures
python3 native/runtime-fixture/verify.py
```

Use the repository Rust build settings for a fresh run. In a checkout of
the pinned Web runner source, build the Gallery and run the Material suite.

```sh
cap cargo xtask web build material-gallery --no-compress --out /tmp/surface-tabs-replay/web/material-gallery
cap cargo build --locked -p surface-e2e
"$CARGO_TARGET_DIR/debug/surface-e2e" --web-root /tmp/surface-tabs-replay/web --artifacts /tmp/surface-tabs-replay/artifacts material
```

The native stock replay commands and recorded build pins are in
[native/stock/tools](native/stock/tools). The scratch native reproduction
is in [native/runtime-fixture](native/runtime-fixture).

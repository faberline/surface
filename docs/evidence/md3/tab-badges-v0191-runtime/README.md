# Material 3 Tab badges

The run tested commit `7b95f28cf8a54934a080e0856e137bed9ed8a6c3`, tree `bee8a9c84710ca1353c5e6fbb587885e61f16e95` and 719 files.

Primary and Secondary tabs can show a notification dot or count. The app owns the
badge value and localized name. Dismissing an unread status preserves tab focus.
The inline layout uses a 4 dp gap. Layout rounding can change the rendered gap by
one dp. A stacked dot overlaps the icon by 6 dp.

The workspace check passed 1,657 Rust tests
and three Wasm checks. Apple Metal passed 18 offscreen tests. Chrome WebGPU
passed 399 Material steps and 33,830
checks. Chrome verified the real focus, tab name, panel link and badge colors.

Native Gallery reproduced 12 PNGs across Page.screenshot,
CLI and MCP. Light and 320 dp dark RTL at 200% text checked Tab, arrows and Enter.
All 4 Gallery processes exited. It observed zero visible windows.
Spoken output and native system contrast changes remain open.
See the [earlier test results](history/README.md).

Read back the record with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 7b9bcf441473b7c68ab8b5a59ceee4d9337c593239f6fa741583e3675d539bb1
```

Restore the exact tested source from `portable/source/source.bundle`.

[Official Tabs review](spec-review.md)

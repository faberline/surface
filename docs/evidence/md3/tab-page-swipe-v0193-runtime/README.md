# Material 3 fixed Tab page swipe

The run tested commit `e94c84429572e8970f633d9b4fbc6b491bc513cf`, tree
`6b9f6b025590efc77040def5554a6a4c136ffb8c`, and 722 files.

The Gallery shows an opt-in swipe route for fixed Primary and Secondary tabs.
The preview stays outside the accessibility tree. The app owns selection and
receives one request after a valid release. The demonstration also binds
vertical touch panning to the page scroll area.

Chrome WebGPU passed 403 Material steps and
34,211 checks. The direct Browser input verifies swipes,
cancellation, vertical panning, animation and Reduce Motion. Native keyboard
replays across wide light and 320 dp dark RTL at 200% text reproduced
12 original PNGs through Page.screenshot, CLI and MCP.
The native replay verifies keyboard focus and named Tab panels.

Use Python 3.12 and Pillow 12.3.0 to read back the record.

```sh
python3 -E -B portable/readback.py --root portable --seal 9e508da7230a0130d370b411aa672e4d994aad74214ff2d7f41bbf5872160420
```

Restore the tested source from `portable/source/source.bundle`.

[Material Tabs guidelines](https://m3.material.io/components/tabs/guidelines)
· [Current official catalog comparison](catalog-comparison.md)
· [Earlier verification](history/README.md)

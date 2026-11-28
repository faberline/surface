# Material 3 Switch accessibility on macOS

This record covers commit `dfc4405143787a58c4fb1c35f8b0bcb2bd41422d`, tree `7b12f8f33011ecc0b0c5e849e9b9e7397ba45eb4` and
718 tracked files. Surface and the detached AppKit
NSSwitch both report AXButton and the AXSwitch subrole. The off and on values
stay numeric. Press sends one activation when enabled. A disabled switch
rejects Press. See the [detached AppKit probe](appkit/README.md).

The workspace check passed 1,644 tests and
three Wasm checks. Separate Apple Metal runs passed 18 tests. Headless Chrome
WebGPU passed 395 ordered Material steps and
33,635 checks. Step M396 verified trusted mouse and touch drags. The held preview kept
the authored accessibility state. Release, cancel, disabled input and the
compact RTL route followed the same controlled behavior.

Two native runs produced 10 original PNGs through identical
Page.screenshot, CLI and MCP bytes. They cover light, dark, 320 dp dark RTL at
200% text, and the generic forced-colors preview. All eight native processes
exited. The observer found no visible windows in 26 samples.
Chrome verifies the actual optional SelectedItem pair. The native preview uses
the fallback palette. The detached AppKit probe verifies roles and actions. Native VoiceOver speech remains open.

Read back the archived results with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal b7b6b830a6803f43d28307b41be597cb96a5805d957d9fcfd64fb42fbea4550b
```

Restore the product source from `portable/source/source.bundle`. The package
also contains a forward patch against `c58198dff77e4f109ff09e3b1905b3457811dcd9`.

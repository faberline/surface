# Material 3 Switch thumb dragging

This record covers commit `c58198dff77e4f109ff09e3b1905b3457811dcd9`, tree `a6c648e1512142c3022f7b82d5241868529ced86` and
718 tracked files. The opt-in thumb follows the held pointer. A release
beyond the midpoint requests one state change. The application owns the value.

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
the fallback palette. Native VoiceOver speech remains open.

Read back the archived results with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 36a3ee8438a065132d044a28455ffb2e49fe63d75266b622e2d3992a886ec064
```

Restore the product source from `portable/source/source.bundle`. The package
also contains a forward patch against `c660bfe4489e03da51b94231cc4e3c34878edf27`.

[Detached AppKit role and Press observations](appkit)

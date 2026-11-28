# Material 3 Checkbox forced colors

This record covers commit `b22e9b39327f25e05c94a2cd65d9148239d0e47b`, tree `4eb696e4def01398b5c460c63e93471976f87f3a` and
718 tracked files. Checked and mixed boxes use the available host
selected-item colors. Disabled boxes and labels use the available disabled ink.
The component keeps the caller's state and the same target, layout and controls.

The workspace check passed 1,637 tests and
three Wasm checks. Separate Apple Metal runs passed 18 tests. Headless Chrome
WebGPU passed 393 ordered Material steps and
33,076 checks. Step M394 read actual system colors and verified
the checked, mixed, disabled, focus, unchecked and error pixels and states.
It returned to normal colors with focus intact.

Two native runs produced 10 original PNGs through identical
Page.screenshot, CLI and MCP bytes. They cover light, dark, 320 dp dark RTL at
200% text, and the generic forced-colors preview. All eight native processes
exited. The observer found no visible windows in 26 samples.
Chrome verifies the actual optional SelectedItem pair. The native preview uses
the fallback palette. Native VoiceOver speech remains open.

Read back the archived results with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 2ee1b4f3ce3e6f958fe207fbac38d60bb8426552ab030c491aac7184a830bace
```

Restore the product source from `portable/source/source.bundle`. The package
also contains a forward patch against `9613aea17633488a9d0876adbdd9b80e8760acf3`.

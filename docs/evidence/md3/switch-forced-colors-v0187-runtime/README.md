# Material 3 Switch forced colors

This record covers commit `c660bfe4489e03da51b94231cc4e3c34878edf27`, tree `3fcc8f46f3d69a4f3defa6add9e6f2af7f417ea9` and
718 tracked files. Forced colors use the available SelectedItem pair for on
tracks and the Canvas pair for off tracks. The disabled labels use GrayText
when supplied. The caller keeps control of each switch value.

The workspace check passed 1,639 tests and
three Wasm checks. Separate Apple Metal runs passed 18 tests. Headless Chrome
WebGPU passed 394 ordered Material steps and
33,287 checks. Step M395 decoded the host colors on both states, including nested icons,
disabled ink and the focus ring. A trusted Enter toggled once. The focused
switch retained the new value when Chrome returned to normal.

Two native runs produced 10 original PNGs through identical
Page.screenshot, CLI and MCP bytes. They cover light, dark, 320 dp dark RTL at
200% text, and the generic forced-colors preview. All eight native processes
exited. The observer found no visible windows in 26 samples.
Chrome verifies the actual optional SelectedItem pair. The native preview uses
the fallback palette. Native VoiceOver speech remains open.

Read back the archived results with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 263fe2251c990c88e242728cb11a6956347347c61b1c14a574a3ae49d8112081
```

Restore the product source from `portable/source/source.bundle`. The package
also contains a forward patch against `b22e9b39327f25e05c94a2cd65d9148239d0e47b`.

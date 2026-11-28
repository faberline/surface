# Material 3 Tab system-color runtime evidence

This record tests source `f953d16c6bcd5311580506a1996d93497676304b`, tree
`8f2764adbe9feb68e6549b77153546f962b88c7b`, with 722 files.

Disabled tabs can use the system text color. The Gallery shows fixed and
scrollable bars in light mode and a badged 320 dp dark RTL bar at 200% text.
Chrome verifies the original GrayText, Canvas and CanvasText pixels and
retains focus, selection and hit bounds during palette changes.

Chrome WebGPU passed 407 ordered Material steps and
34,497 checks. M407 and M408 include three original PNGs.
The native test reproduced 12 original PNGs through
Page.screenshot, CLI and MCP. It checks keyboard focus, disabled siblings and
the named panels in the authored color scheme.

Read back the archive with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 4516124bcdec588456650a76d413607f851d75332a847cbb02bfe9ec2b75795c
```

Restore the tested source from `portable/source/source.bundle`.

[Material Tabs guidance](https://m3.material.io/components/tabs/guidelines)

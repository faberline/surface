# Material 3 Hero carousel controls runtime evidence

This record tests source `f022865217f676f662781b8a885c534383d1fb93`, tree
`17c6329ab85aa3f27bb7a916d1b6b4b7d5e9a66e`, with 722 files.

The shared Hero carousel uses named Previous and Next controls. It keeps
selection and settling in the app's existing carousel state. Surface places
the controls below the viewport so they remain available to keyboard users.
The official guidance calls for Hero controls and leaves placement unspecified.

Chrome passed 409 ordered Material steps and
34,601 checks. M409 and M410 exercise keyboard and pointer
actions, focus transfer, RTL and Reduce Motion. Four original PNGs show
the focus outline before and after Tab in both profiles. Two native replays
reproduced 12 originals across Page.screenshot, CLI and
MCP plus the named action and endpoint receipts.

Read back the archive with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal a427c7dddff93c7b3757701d4d7c028504dd3cd4536d32dee4b2bf8fe6900ed3
```

Restore the tested source from `portable/source/source.bundle`.

[Material desktop carousel guidance](https://m3.material.io/foundations/desktop/components)
· [Earlier verification](history/README.md)

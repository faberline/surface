# Material 3 icon-only Tabs runtime evidence

This record tests source `0db9dc867da16ac8c10f80d1d9651230e194d6f3`, tree
`328fe27e26b988de7350a3780492d4d090feffb7`, with 722 files.

The icon-only builder supplies a localized accessible name and visual vector
artwork. The artwork uses the published 24 dp size. Surface uses a 48 dp
minimum target for the icon-only variant and retains controlled selection,
logical focus order and the existing label and panel APIs.

Chrome passed 411 ordered Material steps and
34,822 checks. M411 and M412 exercise keyboard and pointer
activation, focus reveal, RTL, its related panel and original icon paint.
Two native replays reproduced 8 originals across
Page.screenshot, CLI and MCP plus the named action and panel receipts.

Read back the archive with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal 166f16b6bc45624aaa7c553673fad21e50f2dc1d86a29223bbd8bfccd91d4a21
```

Restore the tested source from `portable/source/source.bundle`.

[Material Tabs guidelines](https://m3.material.io/components/tabs/guidelines)

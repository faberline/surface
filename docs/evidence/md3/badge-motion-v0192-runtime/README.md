# Material 3 Badge acknowledgement motion

The run tested commit `d9dead149d42edfa8d1337d3b1d981f9d6d6ec6b`, tree
`8e7669afbca2f9dada31f803646b12e0594e4288`, and 721 source files.

The optional BadgeMotion fades the old badge after acknowledgement. The
owner's accessible name changes immediately and the same control keeps
focus. A quick reopen reverses the fade. Reduce Motion clears the badge
immediately.

Four headless native runs reproduced 8 original PNGs
through Page.screenshot, CLI and MCP. The runs covered light and 320 dp
dark RTL at 200% text. Chrome WebGPU passed 401
Material steps and 33,902 checks.

Use Python 3.12 and Pillow 12.3.0 to read back the record.

```sh
python3 -E -B portable/readback.py --root portable --seal 5da3c39aff173abec7818c6594fb7d137ec8780c2787273ba7f21c426ebcba80
```

Restore the exact tested source from `portable/source/source.bundle`.

[Published Material Badge review](source-review.md)
· [Metal and Chrome test history](history/README.md)

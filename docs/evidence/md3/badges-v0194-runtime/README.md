# Material 3 Badge short-label runtime evidence

This record tests source `eaf516d3c2650002b1bb978824b3abab3228cdf0`, tree
`406466951d90c09eb1f7ceaaa6fb4027ab8cefb4`, with 722 files.

The optional `BadgeContent::localized_label` route keeps at most four extended
graphemes on the first line. It preserves the caller's full accessible name.
The native receipt has 8 original PNGs from two profiles
and two repeats. Page.screenshot, CLI and MCP images match. The replay checks
keyboard acknowledgement, owner name, focus and geometry.

Chrome WebGPU passed 405 ordered Material steps and
34,315 checks. M405–M406 check the CJK label, full owner name,
acknowledgement, forced Canvas colors, restored theme colors, and four original
PNG images.

These checks do not prove spoken VoiceOver output or physical touch input.
Badges remain partial in the coverage record.

Read back the archive with Python 3.12 and Pillow 12.3.0.

```sh
python3 -E -B portable/readback.py --root portable --seal a165831f85b89b7f04385d26a202b19f539bf50b2b4cdc5ed62ea3cbed018b3e
```

Restore the tested source from `portable/source/source.bundle`.

[Material Badges guidance](https://m3.material.io/components/badges/guidelines)

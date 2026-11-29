# Surface Badge motion draft proof

Source `7394bff906317ea827e4a245a520e335342c49e4` has tree `b7cabdec9ea915905c2975b646a0fb85aca51134` and 721 files. The successful original Browser replay passed 403 ordered steps and 34,068 checks. A duplicate-textbox failure from the pre-reanchor q90 source is kept as historical context; it is not an acceptance run for this source. The native receipt has 8 screenshots across 4 runs, with three matching capture transports and zero visible windows. Compiled binaries are not included.

This is a local draft proof. It does not claim published release evidence.

Use Python 3.12 with Pillow. Verify the sealed archive with:

```sh
python3.12 -B readback.py --root . --seal <package-seal>
```

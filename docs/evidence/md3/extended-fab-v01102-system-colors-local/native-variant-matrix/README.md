# Extended FAB native variant matrix

The matrix runs the same tested Surface source as the linked local
verification packet. It uses commit `49824333b6b6599396daed8699bbe04ff8ed93bb`
and tree `6ae36c13953da90c3bd8cb1c411b7ad5fcf8ad00`. The runtime uses
the sealed native Gallery and CLI from that build.

The matrix covers 144 combinations of three sizes, six palettes, two
themes, icon and label or text-only, and standard or lowered elevation.
It records the action name and role, layout, label and icon ink, rounded
face, and original Page.screenshot PNG for each case. The independent
reader compares the actual shadow pixels in all 72 elevation pairs.
The native Gallery also records one Tab and Enter activation on the
same named button. The window monitor records zero onscreen test windows.

The matrix uses a wide native viewport and Reduce Motion endpoints. The
parent evidence packet covers compact dark RTL at 200% text, focus return,
the Page.screenshot, CLI and MCP comparison, and timed native ripple.

## Verify the original results

Run from this directory with Python 3 and Pillow.

```sh
shasum -a 256 -c SHA256SUMS
(cd run-02 && shasum -a 256 -c SHA256SUMS)
python3 -B verify.py run-02
```

`run-02/report.json` records the exact Gallery and CLI SHA-256 hashes.
Compare them with `../build/seals/native.sha256`. `matrix.py` is the
live runner and `previous.py` supplies the native Gallery actions and
layout checks from the earlier Extended FAB archive. The native adapter
and the inputs for recreating its exact local toolkit are in the parent
verification packet.

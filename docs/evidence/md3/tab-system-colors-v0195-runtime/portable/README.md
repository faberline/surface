# Surface Tab system-color evidence

Source `f953d16c6bcd5311580506a1996d93497676304b` has tree `8f2764adbe9feb68e6549b77153546f962b88c7b` and 722 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,666 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 12 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 407 ordered steps and 34,497 checks. The package keeps the M407–M408 report and three original Tab PNGs.

The Browser proof checks actual GrayText labels, Canvas and CanvasText panel colors, focus and indicator ink, and normal color restoration. The native proof checks keyboard focus, selection and named panels under the authored colors. It does not prove spoken VoiceOver output or physical touch input.

Reconstruct the exact source with the archived Git bundle and patch. The recorded build used macOS, the Apple SDK, Rust targets, and a Cargo cache. The archived build script records the original commands and paths. A fresh build needs the same platform tools; update only its lane paths and SDK settings for the new machine.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q95-source
git -C /tmp/q95-source switch --detach f953d16c6bcd5311580506a1996d93497676304b
git -C /tmp/q95-source switch --detach eaf516d3c2650002b1bb978824b3abab3228cdf0
git -C /tmp/q95-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q95-source write-tree)" = 8f2764adbe9feb68e6549b77153546f962b88c7b
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. From the package directory, run the independent readback with the seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

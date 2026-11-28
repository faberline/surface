# Surface Hero carousel controls evidence

Source `f022865217f676f662781b8a885c534383d1fb93` has tree `17c6329ab85aa3f27bb7a916d1b6b4b7d5e9a66e` and 722 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,669 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 12 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 409 ordered steps and 34,601 checks. The package keeps the M409–M410 report and four original Hero carousel PNGs.

The Browser proof checks navigation, focus pixels, disabled endpoints and mirrored layout with both themes. The native proof checks Tab, Enter, focus transfer and stable card activation state. It does not prove spoken VoiceOver output or physical touch input.

Reconstruct the exact source with the archived Git bundle and patch. The recorded build used macOS, the Apple SDK, Rust targets, and a Cargo cache. The archived build script records the original commands and paths. A fresh build needs the same platform tools; update only its lane paths and SDK settings for the new machine.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q96-source
git -C /tmp/q96-source switch --detach f022865217f676f662781b8a885c534383d1fb93
git -C /tmp/q96-source switch --detach f953d16c6bcd5311580506a1996d93497676304b
git -C /tmp/q96-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q96-source write-tree)" = 17c6329ab85aa3f27bb7a916d1b6b4b7d5e9a66e
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. From the package directory, run the independent readback with the seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

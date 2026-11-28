# Surface q87 Switch evidence

Source `c660bfe4489e03da51b94231cc4e3c34878edf27` has tree `3fcc8f46f3d69a4f3defa6add9e6f2af7f417ea9` and 718 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,639 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 10 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 394 ordered steps and 33,287 checks. The package keeps the M395 report and its three original Switch PNGs with related runtime receipts.

The generic native forced-colors preview does not provide SelectedItem. M395 checks Chrome's resolved pair. This evidence does not claim VoiceOver speech or OS key auto-repeat behavior. Compiled executables are not included.

Rebuild the exact source offline with the archived Git bundle and patch. The recorded full build ran on macOS with the Apple SDK, Rust targets, and its Cargo cache. Its archived script keeps the original lane directory layout. For a fresh lane, restore the source manifest beside the script, reconstruct `surface/`, and update only cache, target, and SDK paths in a script copy. Then run `sh lane/build-q87.sh r2 stock`.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q87-source
git -C /tmp/q87-source switch --detach c660bfe4489e03da51b94231cc4e3c34878edf27
git -C /tmp/q87-source switch --detach b22e9b39327f25e05c94a2cd65d9148239d0e47b
git -C /tmp/q87-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q87-source write-tree)" = 3fcc8f46f3d69a4f3defa6add9e6f2af7f417ea9
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. After extracting the tar, run the independent readback with the package seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

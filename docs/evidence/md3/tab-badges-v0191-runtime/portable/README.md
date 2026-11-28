# Surface Tab badge evidence

Source `7b95f28cf8a54934a080e0856e137bed9ed8a6c3` has tree `bee8a9c84710ca1353c5e6fbb587885e61f16e95` and 719 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,657 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 12 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 399 ordered steps and 33,830 checks. The package keeps the M399–M400 report and three original Tab badge PNGs.

The native and WebGPU routes check badge paint, keyboard selection and compact RTL layout. Native VoiceOver speech and physical touch remain open. The archive contains the inputs and run results.

Rebuild the exact source offline with the archived Git bundle and patch. The recorded full build ran on macOS with the Apple SDK, Rust targets, and its Cargo cache. Its archived script keeps the original lane directory layout. For a fresh lane, restore the source manifest beside the script, reconstruct `surface/`, and update only cache, target, and SDK paths in a script copy. Then run `sh lane/build-q91.sh r6 stock`.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q91-source
git -C /tmp/q91-source switch --detach 7b95f28cf8a54934a080e0856e137bed9ed8a6c3
git -C /tmp/q91-source switch --detach e285c6a9899ef2eea5b2d604ccdbb0e21a21bb7b
git -C /tmp/q91-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q91-source write-tree)" = bee8a9c84710ca1353c5e6fbb587885e61f16e95
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. After extracting the tar, run the independent readback with the package seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

# Surface Switch AppKit role evidence

Source `dfc4405143787a58c4fb1c35f8b0bcb2bd41422d` has tree `7b12f8f33011ecc0b0c5e849e9b9e7397ba45eb4` and 718 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,644 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 10 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 395 ordered steps and 33,635 checks. The package keeps the M396 report and its original compact drag PNG with related runtime receipts.

The generic native forced-colors preview does not provide SelectedItem. The prior M395 step checks Chrome's resolved pair. This evidence does not claim VoiceOver speech or OS key auto-repeat behavior. Compiled executables are not included.

Rebuild the exact source offline with the archived Git bundle and patch. The recorded full build ran on macOS with the Apple SDK, Rust targets, and its Cargo cache. Its archived script keeps the original lane directory layout. For a fresh lane, restore the source manifest beside the script, reconstruct `surface/`, and update only cache, target, and SDK paths in a script copy. Then run `sh lane/build-q89.sh r1 stock`.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q89-source
git -C /tmp/q89-source switch --detach dfc4405143787a58c4fb1c35f8b0bcb2bd41422d
git -C /tmp/q89-source switch --detach c58198dff77e4f109ff09e3b1905b3457811dcd9
git -C /tmp/q89-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q89-source write-tree)" = 7b12f8f33011ecc0b0c5e849e9b9e7397ba45eb4
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. After extracting the tar, run the independent readback with the package seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

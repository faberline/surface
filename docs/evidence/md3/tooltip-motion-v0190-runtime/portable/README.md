# Surface Tooltip motion evidence

Source `e285c6a9899ef2eea5b2d604ccdbb0e21a21bb7b` has tree `e66ff6b5de445a0558e2c1e25539d93204cd500b` and 719 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,649 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 30 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 397 ordered steps and 33,745 checks. The package keeps the M397–M398 report and six original PNGs from the light and dark Tooltip runs.

The headless native host uses Reduced Motion. Chrome checks animated Tooltip paint. Native VoiceOver speech and physical touch remain open. The archive contains the inputs and run results.

Rebuild the exact source offline with the archived Git bundle and patch. The recorded full build ran on macOS with the Apple SDK, Rust targets, and its Cargo cache. Its archived script keeps the original lane directory layout. For a fresh lane, restore the source manifest beside the script, reconstruct `surface/`, and update only cache, target, and SDK paths in a script copy. Then run `sh lane/build-q90.sh r3 stock`.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q90-source
git -C /tmp/q90-source switch --detach e285c6a9899ef2eea5b2d604ccdbb0e21a21bb7b
git -C /tmp/q90-source switch --detach dfc4405143787a58c4fb1c35f8b0bcb2bd41422d
git -C /tmp/q90-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q90-source write-tree)" = e66ff6b5de445a0558e2c1e25539d93204cd500b
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. After extracting the tar, run the independent readback with the package seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

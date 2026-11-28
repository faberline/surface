# Surface Tab page swipe evidence

Source `e94c84429572e8970f633d9b4fbc6b491bc513cf` has tree `6b9f6b025590efc77040def5554a6a4c136ffb8c` and 722 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,663 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 12 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 403 ordered steps and 34,211 checks. The package keeps the M403–M404 report and three original Tab page swipe PNGs.

The stock Browser run checks pointer preview, cancel, end limit, vertical page pan, and accepted tab selection. The native lane checks keyboard tab selection. It does not simulate a touch swipe.

Rebuild the exact source offline with the archived Git bundle and patch. The recorded full build ran on macOS with the Apple SDK, Rust targets, and its Cargo cache. Its archived script keeps the original lane directory layout. For a fresh lane, restore the source manifest beside the script, reconstruct `surface/`, and update only cache, target, and SDK paths in a script copy. Then run `sh lane/build-q93.sh <revision> stock`.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q93-source
git -C /tmp/q93-source switch --detach e94c84429572e8970f633d9b4fbc6b491bc513cf
git -C /tmp/q93-source switch --detach d9dead149d42edfa8d1337d3b1d981f9d6d6ec6b
git -C /tmp/q93-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q93-source write-tree)" = 6b9f6b025590efc77040def5554a6a4c136ffb8c
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. After extracting the tar, run the independent readback with the package seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

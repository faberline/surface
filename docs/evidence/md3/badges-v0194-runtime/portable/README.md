# Surface Badge short-label evidence

Source `eaf516d3c2650002b1bb978824b3abab3228cdf0` has tree `406466951d90c09eb1f7ceaaa6fb4027ab8cefb4` and 722 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,665 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 8 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 405 ordered steps and 34,315 checks. The package keeps the M405–M406 report and four original Badge PNGs.

The Browser proof checks the short CJK Badge, its full owner name, Enter acknowledgement, forced Canvas colors, and restored theme colors. The native proof checks keyboard focus and Enter acknowledgement. It does not prove spoken VoiceOver output or physical touch input.

Reconstruct the exact source with the archived Git bundle and patch. The recorded build used macOS, the Apple SDK, Rust targets, and a Cargo cache. The archived build script records the original commands and paths. A fresh build needs the same platform tools; update only its lane paths and SDK settings for the new machine.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q94-source
git -C /tmp/q94-source switch --detach eaf516d3c2650002b1bb978824b3abab3228cdf0
git -C /tmp/q94-source switch --detach e94c84429572e8970f633d9b4fbc6b491bc513cf
git -C /tmp/q94-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q94-source write-tree)" = 406466951d90c09eb1f7ceaaa6fb4027ab8cefb4
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. From the package directory, run the independent readback with the seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

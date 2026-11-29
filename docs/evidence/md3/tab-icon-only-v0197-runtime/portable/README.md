# Surface icon-only Tabs evidence

Source `0db9dc867da16ac8c10f80d1d9651230e194d6f3` has tree `328fe27e26b988de7350a3780492d4d090feffb7` and 722 files.

The complete workspace check log records provenance, formatting, Clippy, tests, and three Wasm checks. It reports 1,672 passed test cases and 20 ignored cases. Metal logs record 2 executed GPU test groups.

The native receipt has 8 original PNGs from two replays. It checks Page.screenshot, CLI, and MCP byte parity, process exit, and zero visible windows. The Chrome run passed 411 ordered steps and 34,822 checks. The package keeps the M411–M412 report and two original icon-only Tab PNGs.

The Browser proof checks icons, linked panels, enabled Tab focus and mirrored layout with both themes. The native proof checks Tab, Enter, disabled Tab skips and the linked panel. It does not prove spoken VoiceOver output or physical touch input.

Reconstruct the exact source with the archived Git bundle and patch. The recorded build used macOS, the Apple SDK, Rust targets, and a Cargo cache. The archived build script records the original commands and paths. A fresh build needs the same platform tools; update only its lane paths and SDK settings for the new machine.

```sh
git clone --quiet --no-checkout source/source.bundle /tmp/q97-source
git -C /tmp/q97-source switch --detach 0db9dc867da16ac8c10f80d1d9651230e194d6f3
git -C /tmp/q97-source switch --detach f022865217f676f662781b8a885c534383d1fb93
git -C /tmp/q97-source apply --index "$PWD/source/forward.patch"
test "$(git -C /tmp/q97-source write-tree)" = 328fe27e26b988de7350a3780492d4d090feffb7
```

Use Python 3.12 with Pillow 12.3.0. Create a virtual environment and install `requirements.txt`. From the package directory, run the independent readback with the seal printed by the staging command.

```sh
python3.12 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
.venv/bin/python -B readback.py --root . --seal <package-seal>
```

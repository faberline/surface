# Provisional q101 native Tabs evidence

This packet contains the original direct native GPU capture and a portable
reader. The Rust fixture uses public `Runtime<Gallery>` APIs. It requests
Increased contrast and sends logical pointer events directly to Runtime. It
checks a disabled press, one enabled press, the selected panel, and manual
keyboard focus separate from selection. The two profiles are wide light and
compact dark RTL at 200%. The run used Apple M1 Max Metal, with 26 CoreGraphics
samples and zero visible windows.

Source: Surface commit `77535721d3b1ab8cf5200e3876b1e2c794e2f790`, tree
`00281243efe9afcad7bc3a465298ac3ea54ddeb4`, parent
`e8c33b93c3449e51d8c1722faac7e0b65a47d0cc`, 738 tracked paths, source
manifest SHA256 `70daacfafeaf7ad6f9cd7cf11675bb65096d48d142144aa3087c1d9157e1a109`.
The source checkout was clean after the run. The Stitch gate was saved and
read back first, screen `5414255014090748376`.

`guard-result.json` records the first sandbox attempt. CoreGraphics returned
no list, so its child was terminated. `guard-02-result.json` and `run-02/`
are the later successful run. No stock executable, OS pointer delivery, OS
contrast preference, Page/CLI/MCP transport, browser projection, live speech,
or repeat-run claim follows from this fixture. The binary is not included.

To verify the original packet without an app, GPU, absolute path or extra
Python library:

```sh
python3 -B verify.py
```

For a new run, check out the exact source above at
`/tmp/surface-md3-recovery/q101-on-q100-pr287`, confirm its source manifest,
and copy this packet's `Cargo.toml`, `Cargo.lock`, and `src/` to a fresh
scratch fixture directory. The original build used these settings, with the
completed q101 target shared only after its stock build finished:

```sh
cd /tmp/surface-md3-recovery/tabs-contrast-native-fixture
env PATH=/Users/chrischeng/.cargo/bin:/Users/chrischeng/.local/bin:/opt/homebrew/bin:/usr/bin:/bin CARGO_BUILD_JOBS=2 CARGO_HOME=/tmp/surface-md3-recovery/cargo-home CARGO_TARGET_DIR=/tmp/cargo-target/surface-q101-on-q100-pr287 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 cap cargo build --offline --manifest-path Cargo.toml
```

The successful guarded launch was `python3 -B guard.py` from that scratch
directory. It used unsandboxed process access because the sandbox returned no
CoreGraphics window list. The included guard targets a fixed binary path and a
fresh `run-02` directory; use a fresh scratch copy and inspect those paths
before replay. Never overwrite this packet. A live GPU run needs controller
clearance and a working CoreGraphics observer. The readback above does not.

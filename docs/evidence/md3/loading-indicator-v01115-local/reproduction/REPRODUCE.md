# Loading Indicator v0.1.115: local reproduction

Use a fresh clone that contains these two commits:

- Tested source: `5f2a5643fa7b713f29db06b1a45b0737c38e6038`, tree `6f4eeea7d2f61b487192a12c2a124d17a839041d`.
- Evidence archive: `ad0f239cf70bfebec63ade221a2d5214f101f7a0`. Its parent is the tested source. The reproduction package is on a child of this archive.

The commands below use a disposable directory. They do not publish anything. Install the project Rust toolchain, the `wasm32-unknown-unknown` target, `wasm-bindgen`, `wasm-opt`, `cap`, Python 3.10 or newer, and a Chrome build that supports WebGPU. The GPU commands need a real Apple Metal adapter to reproduce the recorded Metal result. Run from the root of the fresh clone.

```sh
git fetch origin refs/heads/codex/evidence-md3-loading-indicator-v01115-local:refs/remotes/origin/codex/evidence-md3-loading-indicator-v01115-local
git merge-base --is-ancestor ad0f239cf70bfebec63ade221a2d5214f101f7a0 refs/remotes/origin/codex/evidence-md3-loading-indicator-v01115-local
surface_run=$(mktemp -d "${TMPDIR:-/tmp}/surface-v01115.XXXXXXXX")
git worktree add --detach "$surface_run/loading-indicator-v01115-actual" 5f2a5643fa7b713f29db06b1a45b0737c38e6038
git worktree add --detach "$surface_run/archive" refs/remotes/origin/codex/evidence-md3-loading-indicator-v01115-local
surface_evidence="$surface_run/archive/docs/evidence/md3/loading-indicator-v01115-local"
mkdir -p "$surface_run/loading-indicator-audit"
cp -R "$surface_evidence/reproduction/formal-motion-v01115" "$surface_run/loading-indicator-audit/"
(cd "$surface_evidence/reproduction" && shasum -a 256 -c SHA256SUMS)
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS=2
export CARGO_TARGET_DIR="$surface_run/cargo-target"
cd "$surface_run/loading-indicator-v01115-actual"
git rev-parse HEAD 'HEAD^{tree}' HEAD^
shasum -a 256 -c "$surface_evidence/source/source.sha256"
(cd "$surface_evidence" && shasum -a 256 -c SHA256SUMS)
```

The source manifest has 803 entries and SHA-256 `b6b3d077e3be0905423bbd5797c8f060df07abd74332765a7b2b4cc71a8b4243`. Its parent is `7639ef88cc4998ad6976692380eb96d9dd93d2f3`. The archive omits one source file that contained a local path; the manifest still checks the complete tested checkout.

## Build and check

These are the stock source commands. Build output stays in the disposable target directory.

```sh
cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e \
  --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress \
  --out "$surface_run/web/material-gallery"
```

`scripts/check.sh` runs the source, format, Clippy, workspace test, and WebAssembly checks. A successful build does not prove a GPU or Browser run.

## Full Material Browser case

Set `SURFACE_CHROME` to the executable file for the Chrome build to test. The runner starts Chrome headless and serves the built files locally. It runs the complete Material case, including M465 and M466. It must report 458 ordered steps. The exact check count can vary with the test revision.

```sh
: "${SURFACE_CHROME:?Set SURFACE_CHROME to the Chrome executable}"
mkdir -p "$surface_run/browser-artifacts"
"$CARGO_TARGET_DIR/debug/surface-e2e" \
  --chrome "$SURFACE_CHROME" --chrome-arg --disable-updater-scheduler \
  --web-root "$surface_run/web" --artifacts "$surface_run/browser-artifacts" material
python3 "$surface_evidence/verification/verify_loading.py" \
  --artifacts "$surface_run/browser-artifacts"
```

The portable reader checks the two Loading reports and five original PNGs for M465 and M466. It does not by itself prove the full 458-step run or a window/process guard. Keep the full runner log and check its result separately. The saved local run used Apple Metal; check the adapter on the machine used for a new run. Emulated touch is not physical touch or spoken accessibility.

## Headless Native Gallery and screenshot transports

The headless Gallery uses the native GPU and Reduce Motion. Start a private session and capture the determinate example with the CLI:

```sh
surface_session_dir=$(mktemp -d "${TMPDIR:-/tmp}/surface-devtools.XXXXXXXX")
export SURFACE_DEVTOOLS_SESSION="$surface_session_dir/session.json"
"$CARGO_TARGET_DIR/debug/surface-material-gallery" --headless --width 960 --height 804 &
surface_gallery_pid=$!
trap 'kill "$surface_gallery_pid" 2>/dev/null || true' EXIT
for attempt in $(seq 1 100); do
  test -s "$SURFACE_DEVTOOLS_SESSION" && break
  sleep 0.1
done
test -s "$SURFACE_DEVTOOLS_SESSION"
"$CARGO_TARGET_DIR/debug/surface-devtools" action activate section-1
"$CARGO_TARGET_DIR/debug/surface-devtools" action activate loading-determinate-show
"$CARGO_TARGET_DIR/debug/surface-devtools" action activate loading-determinate-progress-50
"$CARGO_TARGET_DIR/debug/surface-devtools" page screenshot --scale 1 --max-side 1200 \
  --out "$surface_session_dir/loading-50.png"
kill "$surface_gallery_pid"
wait "$surface_gallery_pid" 2>/dev/null || true
trap - EXIT
```

The session file contains a secret. Keep it private and do not include it in evidence. `Page.screenshot` is the raw authenticated protocol method. The CLI `page screenshot` and MCP `page_screenshot` use the same session. The public `devtools-headless` case launches its own headless Gallery, activates the actual section, obtains the raw `Page.screenshot`, CLI, and MCP images, and checks their PNG bytes for equality:

```sh
mkdir -p "$surface_run/devtools-artifacts"
"$CARGO_TARGET_DIR/debug/surface-e2e" \
  --native-bin "$CARGO_TARGET_DIR/debug/surface-material-gallery" \
  --devtools-bin "$CARGO_TARGET_DIR/debug/surface-devtools" \
  --artifacts "$surface_run/devtools-artifacts" devtools-headless
```

This public parity case exercises a Gallery frame. It does not reproduce all Loading-specific Native captures in the archive. The exact Loading replay scripts and their window observer are not in that archive. The saved PNGs and receipt remain available for offline inspection and checksum verification.

## Real Metal tests and archived motion

Run the stock ignored GPU tests on the target Mac. Check the reported adapter and confirm it is Apple Metal. Do not count ignored or skipped tests as a pass.

```sh
export SURFACE_GPU_EVIDENCE="$surface_run/gpu/gpu-offscreen.png"
cap sh scripts/check-gpu.sh
```

The archive contains 22 controlled-motion PNGs and their 22 frame JSON files under `motion/`: 11 wide-light and 11 compact-dark frames. Their hashes are in the archive `SHA256SUMS`, checked above. The saved receipt records nine distinct normal masks per profile, a fixed determinate mask, and identical Reduce Motion endpoints. The reproduction package includes the exact controlled fixture source and lockfile. Its source paths require the sibling checkout created above. Build it in a separate target directory, then supply a new output directory. The fixture requires Apple Metal and writes 22 PNGs, 22 frame JSON files, and a report.

```sh
export CARGO_TARGET_DIR="$surface_run/motion-target"
cap cargo build --locked --manifest-path "$surface_run/loading-indicator-audit/formal-motion-v01115/Cargo.toml"
"$CARGO_TARGET_DIR/debug/surface-loading-motion-fixture" "$surface_run/motion-output"
```

The private window and process guard is not included. A new run of this command alone does not establish the original guard result. The fixture uses a controlled app and logical clock, not the stock Gallery or physical input. Pixel bytes can differ across GPU and system versions.

These headless checks do not prove physical touch, live OS color delivery, native input methods, or spoken screen-reader output.

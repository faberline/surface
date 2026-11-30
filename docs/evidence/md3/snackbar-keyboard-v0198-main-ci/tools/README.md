# q98 first main CI proof kit

This kit binds and reads the first GitHub Actions run after q98 PR #285 is merged. It does not merge, publish, or change GitHub. It preserves the original main build log, Browser log, artifact ZIP, selected reports, and original PNGs in a locally sealed packet.

## Fixed source pins

- PR: #285, issue #42, branch `codex/md3-snackbar-keyboard-v0198`
- Candidate: `c363dcbd60699984dd8ef6952ecb0f561c0330d9`
- Candidate tree: `c79a21dd04e560b2150947e5b14e2b5e87fbea05`
- Candidate sole parent: `363959af00b80b168d9af00d22d2596380038906`
- Required main base and expected squash parent: `213daa7679c1faadeaee8697f6f24b635f29717f`
- Submitted source manifest: 735 files, SHA-256 `978ea339b9f09f9a434b52206ffe69f7aba2b16721f67dc5ad5c7467dd256e9f`
- Workflow: `.github/workflows/ci.yml`

The squash SHA and first main run ID are required command inputs after merge. The binder checks that the PR reports that squash, the squash has the exact source tree and sole parent, and the supplied run is the earliest exact `main` push run for that SHA. It binds attempt 1 and both job IDs. Do not run it until the controller provides the squash and run IDs.

## Bind after merge

```sh
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
kit=/tmp/surface-md3-recovery/q98-main-hosted
"$python" -E -B "$kit/bind-main.py" \
  --manifest /tmp/surface-md3-recovery/q98-submitted-notes/source.sha256 \
  --squash <exact-squash-sha> \
  --run-id <exact-first-main-run-id> \
  --out "$kit/binding-main"
```

The binder rejects an open PR, wrong squash or tree, wrong parent, missing run, or a run ID that is not the earliest exact attempt. Keep the original binding unchanged.

## Collect after attempt 1 succeeds

```sh
"$python" -E -B "$kit/collect-main.py" \
  "$kit/binding-main/config.json" \
  /tmp/surface-md3-recovery/q98-submitted-notes/source.sha256 \
  "$kit/collected-main"
"$python" -E -B "$kit/verify-seal.py" "$kit/collected-main"
```

The collector requires both hosted jobs to pass. It checks provenance, formatting, clippy, workspace tests, native and Wasm checks. It checks all eight Browser suites and the ordered 419 Material steps, including inherited M413–M418 and q98 M419–M420. It checks the original artifact digest, then independently reads the original Snackbar, Tab fitting, icon-only Tabs, and App bar badge reports and PNGs. The packet seal covers the original logs and ZIP, selected artifact files, readbacks, binding metadata, and source manifest.

Python syntax and pin-rejection checks passed when this kit was prepared. The squash and first-main run remain intentionally unbound until the controller supplies exact IDs.

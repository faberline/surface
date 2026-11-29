# q91 foreground recovery evidence kit

This kit is bound to the exact q91 foreground-sequencing candidate:

- Source checkout: /tmp/surface-q91-tabs-order-scratch
- Commit: a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9
- Tree: dea43b705fb118653a7341e104104cfc5536095f
- Parent (.90): 499dd3979b2bf0a715bc04a290c626f85a9634c0
- Source files: 729
- Source manifest: source.sha256
- Manifest SHA-256: 6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258
- Expected build package: /tmp/surface-q91-foreground-build

The browser runner, guard, typed report readers, native replay and native receipt verifier are copied from the completed q91 R3 kit. The browser reader still checks the complete ordered M1-M406 Material suite (M23 omitted), original screenshot probes and page-swipe report. The native replay checks rendered panels and keyboard behavior; it does not prove physical swipe input. The browser replay carries the mouse and touch swipe proof.

## Input package contract

Before binding configs, the build package must contain the source-bound BUILD-COMPLETE, stock-complete, metal-complete, stock.sha256, gpu.sha256 and native/SHA256SUMS. It must contain source-before.log, source-after.log, source-stock-after.log and source-metal-after.log with matching contents. It must also contain:

- stock/debug/surface-e2e
- stock/web/release/material-gallery/
- native/surface-material-gallery
- native/surface-devtools

Keep the relative layout from the q91 R3 kit. The exact root script is copied as build-foreground.sh and pinned by SHA-256 `49631f2352013ed3193a080cc7b203f96321d29bcab955baecefa9501f3a8ac6`. It uses fixed paths and overwrites files under /tmp/surface-q91-foreground-build when a phase runs. Run stock and metal phases for the full build, then run focused after Browser runtime so Cargo does not contend with Chrome. Focused mode must produce fmt.log, tab-bar-tests.log, tab-page-swipe-tests.log, gallery-launch-tests.log, native-check.log and wasm-check.log. Keep Cargo target output at /tmp/cargo-target/surface-surface-q91-tabs-order-scratch. The binder checks exact source, phase markers, build logs, stock and GPU manifests, and native binary hashes.

## Sequence after the exact build completes

These commands are prepared but have not been run in this recovery kit:

    /tmp/surface-q91-foreground-evidence-kit/build-foreground.sh stock
    /tmp/surface-q91-foreground-evidence-kit/build-foreground.sh metal
    /tmp/surface-q91-foreground-evidence-kit/prepare-foreground.sh
    /tmp/surface-q91-foreground-evidence-kit/replay-native-foreground.sh check-inputs
    /tmp/surface-q91-foreground-evidence-kit/replay-native-foreground.sh run
    /tmp/surface-q91-foreground-evidence-kit/replay-native-foreground.sh verify
    /tmp/surface-q91-foreground-evidence-kit/replay-browser-foreground.sh check-inputs
    /tmp/surface-q91-foreground-evidence-kit/replay-browser-foreground.sh run
    /tmp/surface-q91-foreground-evidence-kit/replay-browser-foreground.sh verify
    /tmp/surface-q91-foreground-evidence-kit/build-foreground.sh focused

The first two build phases create stock and Metal evidence. Bind configs with prepare-foreground.sh next, then run the native and Browser replays. Run the focused phase after Browser runtime to avoid competing with Chrome. The package stage also requires the focused logs. The build script uses fixed paths and overwrites outputs in /tmp/surface-q91-foreground-build when a phase runs. The browser capture writes only to browser/run-foreground/. The native capture writes only to native/run-foreground/. The binder creates configs with exclusive file creation, so it stops if either config already exists. The scripts never use or modify the previous R3 evidence directories.

## Portable package stage

After the exact source build and both runtime replays pass, stage a new self-contained package:

    python3 -E -B /tmp/surface-q91-foreground-evidence-kit/portable-adapter/stage_q91_foreground.py --kit /tmp/surface-q91-foreground-evidence-kit --out /tmp/surface-q91-foreground-evidence-kit/portable-adapter/package-q91-foreground

The stage script reads the completed build and runtime receipts, checks them, builds an exact source bundle, writes to a new temporary directory, runs the offline readback, then atomically renames into the new package path. It refuses an existing output path. It does not upload or publish.

Read the package again with its recorded seal:

    python3 -E -B /tmp/surface-q91-foreground-evidence-kit/portable-adapter/readback_q91_foreground.py --root /tmp/surface-q91-foreground-evidence-kit/portable-adapter/package-q91-foreground --seal SHA256SUMS_SEAL

The previous q91 R3 package remains at its original path and is not a stage input or output. The inherited q90 Badge package is copied from its prior sealed archive and checked by its original readback.

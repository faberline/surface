q91 exact-source foreground package. Source a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9 / dea43b705fb118653a7341e104104cfc5536095f parent 499dd3979b2bf0a715bc04a290c626f85a9634c0; 729 files; manifest 6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258. It contains the ordered 405-step M1-M406 Browser proof, the M405/M406 original report and PNG checks, native settled keyboard and panel pixel receipts, and 20 named real-Metal tests. q90 Badge evidence remains independently sealed under inherited/q90-badge. No compiled binaries or Chrome profile are included.

The native evidence checks keyboard selection, settled panel rendering, repeated screenshots and pixel readback through Page.screenshot, CLI and MCP. It does not test native pointer or touch swipe. Browser M405/M406 checks trusted mouse and touch input and original WebGPU samples.

The package includes the exact foreground source bundle, build receipts, build-foreground.sh, runtime evidence, offline readback and reproduction helpers. Build outputs are pinned to /tmp/surface-q91-foreground-build. Run stock and metal build phases, bind with prepare-foreground.sh, run native and Browser replay, then run the focused phase after Chrome has closed. The scripts and exact pins are sealed under reproduction/.

Offline package check: python3 -E -B readback.py --root PACKAGE --seal SHA256SUMS_SHA

# q91 exact-source R3 replay

Source: commit `500b1df2898fee796f5c20ee5f44a4be5fae03a4`, tree `6162449f6007de6730816c235f895d662fe36f23`, sole parent `499dd3979b2bf0a715bc04a290c626f85a9634c0`. It has 729 tracked files. Manifest SHA-256: `e8630156dc0cacf8a49025615cbd4034caeda95f69a06093831fee341f71b4d8`.

The kit runs the full stock workspace check, builds the native Gallery and E2E runner, builds the Web Gallery, runs the 18 named offscreen Metal tests and two text-selection Metal tests. It keeps Cargo output outside `.aw-workers` at `/tmp/cargo-target/surface-md3-v0191-coverage-successor`.

Exact build command:

```sh
./build-r3.sh r3 stock
```

That script runs `cap sh scripts/check.sh`, then the offscreen Metal check and the text-selection test with the actual M1 Max adapter. It records full logs, the GPU output manifest and source checksums.

After build, bind exact pins and replay native and Browser:

```sh
./prepare-r3.sh
./replay-native-r3.sh check-inputs
./replay-native-r3.sh run
./replay-native-r3.sh verify
./replay-browser-r3.sh check-inputs
./replay-browser-r3.sh run
./replay-browser-r3.sh verify
```

The native replay uses headless Gallery sessions through Page.screenshot, CLI and MCP. It captures settled initial, Primary-selected and Secondary-selected panels in two profiles, then checks keyboard selection, roles and PNG pixels. It does not drive native pointer or touch swipe.

The Browser replay uses the repository's headless Chrome guard. It checks ordered M1–M406 with M23 omitted and independently verifies M405/M406, including preview, cancellation, accepted selection, end limit, vertical pan, RTL disabled-tab skip, nested scroll, Reduced Motion, keyboard action, accessibility state and original PNG pixel probes.

The guarded Browser command is run by `replay-browser-r3.sh run`; its exact implementation is `browser/browser.py` and the pinned `observe-focused-original.py` guard. The script captures invocation, guard ledger, process/window checks, raw report and original PNGs. The native script is `replay-native-r3.sh` and its independent reader is `native/tab_page_swipe_native.py`.

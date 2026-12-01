# Fresh Extended FAB runtime adapters

These adapters are ready for the recovered source tree and the stock binaries built by the controller. They do not build Rust code. They do not change the source checkout.

## Fixed source pins

- Tree: `6ae36c13953da90c3bd8cb1c411b7ad5fcf8ad00`
- Parent: `771148fb6fc797f83896b1c8654a71a86102ff69`
- Source manifest SHA-256: `0e3696f63afc4b0a3f9dc0568caee4a16668bf9cb0fea405aecb38d1be6d448b`
- Source commit: pass the final source commit with `--commit`. This value can change as the controller finishes the exact tree.
- Material registry: exactly 431 unique steps, including M424, M451, M458, and M459.

Both adapters verify the clean source checkout, full commit/tree/parent, source manifest digest, every tracked file digest, and the controller build seals. They check that the supplied surface-e2e, Gallery, and DevTools binaries are the exact sealed build outputs. The Browser adapter also seals every file under the Web build directory before and after the run.

## Full Chrome Material run

Run the complete `material` suite once in one headless Chrome process. The wrapper checks Chrome arguments before launch. It requires one headless mode and one private profile under the output directory. CoreGraphics samples windows owned by the runner process family. The receipt records the Chrome guard, all 431 steps, window samples, and input hashes.

```sh
python3 -B /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/trace-tools/fresh-runtime/run_browser.py \
  --source /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/extended-fab \
  --commit <final-source-commit> \
  --manifest <source-manifest-path> \
  --build-root <receipt>/build \
  --e2e <build-root>/stock/debug/surface-e2e \
  --gallery <build-root>/native/surface-material-gallery \
  --devtools <build-root>/native/surface-devtools \
  --web-root <build-root>/stock/web/release \
  --chrome "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  --out <fresh-output-directory>
```

## Native Page, CLI, and MCP run

The Native adapter runs the existing capture reader. It uses the Gallery and CLI binaries supplied by the controller. It captures both profiles twice. It compares Page.screenshot, CLI, and MCP PNG bytes. CoreGraphics checks that the Gallery has no onscreen window.

```sh
python3 -B /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/trace-tools/fresh-runtime/run_native.py \
  --source /Users/chrischeng/faberlines/.aw-workers/codex/surface-md3-resume/extended-fab \
  --commit <final-source-commit> \
  --manifest <source-manifest-path> \
  --build-root <receipt>/build \
  --e2e <build-root>/stock/debug/surface-e2e \
  --gallery <build-root>/native/surface-material-gallery \
  --devtools <build-root>/native/surface-devtools \
  --out <fresh-output-directory>
```

Run one adapter at a time. Use a new output directory for each run. The Browser adapter expects macOS Google Chrome and a built `material-gallery` web app. The Native adapter expects macOS CoreGraphics and a Gallery built with the `devtools` feature. Neither run has been started here.


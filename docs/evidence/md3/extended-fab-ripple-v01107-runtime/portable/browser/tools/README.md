# q107 Extended FAB ripple Browser verifier

This kit is a read-only stock Browser verifier. It has not launched the Gallery.
It reuses the q106 guarded Chrome runner and all inherited Material evidence readers.

## Current source pin

The provisional source is `/tmp/surface-md3-v01107-extended-fab-ripple.KP0FwOXr/surface`, commit `fdadc5ab5392fdcdafc4b9380d3e9e8b5effadcc`, tree `90a650d70825e5e566454b0b7ee2f18901056deb`. The 726-path manifest is `/tmp/surface-md3-v01107-extended-fab-ripple.KP0FwOXr/source-q107-r1.sha256`, SHA-256 `003d88b7e9148339e8341bbc423cf8865cf9001709beb59ea8f972f0c5eda26e`. The verifier reads source pins from its sealed config. If the candidate rebases, refresh the config source fields and manifest before use.

The stock run must contain 422 ordered Material steps, M1 through M423 except M23. Its inputs must include the exact clean source, matching completed stock build, Web release files, E2E runner, and original q106 headless guard. The full q106 config remains in `config.example.json`; replace the build placeholders only after the controller supplies reviewed build hashes.

## q107 checks

The verifier reads `browser-material-extended-fab-ripple.json` and six original PNGs. It independently compares the report samples with the PNG pixels. It checks near/far wave growth, the rounded-corner boundary, the trusted touch-cancel event pair, and the static pressed tint under emulated Reduce Motion. It reads the dark Tonal Primary fill and ink from the original Extended FAB report. It also checks M96 hover, held press, and focus colors through the existing Canvas probe results.

The sealed run receipt is `verified-extended-fab-ripple-stock.json`. This kit does not claim runtime acceptance until an exact reviewed stock build completes and the full verifier passes.

## Reproduction

Use the absolute Python 3.12 path below. Set a new output path for every stock run. First seal the actual config and its SHA-256.

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/browser.py --check-inputs --config <config.json> --config-sha256 <config-sha256>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/browser.py --run --config <config.json> --config-sha256 <config-sha256> --chrome /Applications/Google\ Chrome.app/Contents/MacOS/Google\ Chrome --out /tmp/surface-md3-v01107-browser-stock.<unique>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B /tmp/surface-md3-v01107-browser-ripple.PJmO6UhQ/browser.py --verify --config <config.json> --config-sha256 <config-sha256> --out /tmp/surface-md3-v01107-browser-stock.<unique>
```

The run uses one guarded headless Chrome process, a private profile under the output directory, and the inherited visible-window/process cleanup checks. It does not change user Chrome settings. This preparation performed source, AST and helper checks only.

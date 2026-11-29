# q105 Tabs accessibility headless Browser replay draft

This kit has not run. It retains q104's full 419 ordered Material steps
(M1 through M420 except M23) and inherited checks. After the existing
M415/M416 label and PNG readback, it independently checks the actual
`offscreen_relation` and `offscreen_navigation` report fields, including
stable reciprocal tab/panel IDs, focus and press reveal, disabled proxy and
final selection count. A successful stock receipt is named
`verified-tabs-ax-stock.json`.

Bind the real reviewed source and frozen build inputs in a copy of
config.example.json. Source pins are configurable for a reviewed rebase.
After the controller finishes the build and reserves the app lane:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01105-browser.HqpdUDa7/browser.py --check-inputs --config <config.json> --config-sha256 <sha256>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01105-browser.HqpdUDa7/browser.py --run --config <config.json> --config-sha256 <sha256> --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' --out /tmp/q105-tabs-ax-browser-stock
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01105-browser.HqpdUDa7/browser.py --verify --config <config.json> --config-sha256 <sha256> --out /tmp/q105-tabs-ax-browser-stock
```

The focused pilot runs M415 and M416 with the same stock Web assets and the
headless window/process guard. It builds its test-only runner inside a fresh
temporary clone and does not edit the supplied source checkout.

```sh
sh /tmp/surface-md3-v01105-browser.HqpdUDa7/run-tabs-ax-pilot.sh \
  <source> <source-manifest> <source-sha256> <commit> <tree> \
  <stock-web-release-root> <stock-manifest-sha256> <unique-cargo-target> \
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' \
  /tmp/surface-md3-v01105-browser.HqpdUDa7
```

These are Chrome accessibility-proxy and screenshot checks. They do not prove
spoken screen-reader output or physical input. The first actual run must verify
that focus and press reveal the intended offscreen tabs in each fixture.

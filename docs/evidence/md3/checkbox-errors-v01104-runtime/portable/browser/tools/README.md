# q104 Checkbox Error headless Browser replay draft

This kit has not run. It keeps the q101 stock checks and adds M419 and M420.
The stock receipt is `verified-checkbox-errors-stock.json`. It requires 419
ordered Material steps (M1 to M420 except M23), original image and typed report
checks, WebGPU, zero observed owned windows, and process cleanup. Source and
build pins are configurable; config.example.json identifies the q104 draft.
Bind the actual frozen build fields and source revision before running.

After the app lane is available and exact stock build is complete, use:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01104-browser.IHkcanHN/browser.py --check-inputs --config <config.json> --config-sha256 <sha256>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01104-browser.IHkcanHN/browser.py --run --config <config.json> --config-sha256 <sha256> --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' --out /tmp/q104-browser-stock
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01104-browser.IHkcanHN/browser.py --verify --config <config.json> --config-sha256 <sha256> --out /tmp/q104-browser-stock
```

For the focused pilot, provide the same frozen source, full source manifest,
source SHA-256, commit, tree, stock Web release directory, stock manifest
SHA-256, a unique /tmp/cargo-target/surface-* target, Chrome and this kit as
arguments. The wrapper clones a temporary checkout, builds only its modified
focused runner, then uses the original stock Web build. It does not modify the
provided source checkout.

```sh
sh /tmp/surface-md3-v01104-browser.IHkcanHN/run-checkbox-error-pilot.sh \
  <source> <source-manifest> <source-sha256> <commit> <tree> \
  <stock-web-release-root> <stock-manifest-sha256> <unique-cargo-target> \
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' \
  /tmp/surface-md3-v01104-browser.IHkcanHN
```

The reader uses each profile's measured canvas rectangle and device pixel
ratio. It checks those values against the screenshot bounds before decoding the
original PNG. No run, physical input, spoken accessibility, or actual system
setting is claimed.

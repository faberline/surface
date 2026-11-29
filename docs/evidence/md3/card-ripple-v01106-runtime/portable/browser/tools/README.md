# q106 Card ripple headless Browser replay draft

This kit has not run. It retains the q105 full ordered Material checks and adds
M421 and M422: 421 steps in all, from M1 through M422 except M23. It preserves
all inherited readers, including q105 Tabs accessibility and the corrected q101
Snackbar reader. The stock receipt is `verified-card-ripple-stock.json`.

The independent reader opens the six original PNGs. It uses the measured canvas,
device pixel ratio and RGB observations in `browser-material-card-ripple.json`.
It checks image bounds, source coordinates, all 18 original pixel samples,
near/far expansion, rounded-corner samples, compact dark reduced-motion state,
and the controlled single activation. It retains original window/process guard
and source/build before-and-after checks. It does not prove every corner pixel,
physical pointer input, or spoken screen-reader output.

Bind a reviewed exact source and frozen build in a copy of config.example.json.
Update all source fields when the parent changes. After the build and app lane
are available:

```sh
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01106-browser.ecjpYbAj/browser.py --check-inputs --config <config.json> --config-sha256 <sha256>
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01106-browser.ecjpYbAj/browser.py --run --config <config.json> --config-sha256 <sha256> --chrome '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' --out /tmp/q106-card-ripple-stock
/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -B /tmp/surface-md3-v01106-browser.ecjpYbAj/browser.py --verify --config <config.json> --config-sha256 <sha256> --out /tmp/q106-card-ripple-stock
```

The focused pilot builds its M421/M422-only runner in a fresh temporary clone.
It uses the supplied stock Web release, a private Chrome profile and the same
window/process guard. It does not edit the supplied checkout.

```sh
sh /tmp/surface-md3-v01106-browser.ecjpYbAj/run-card-ripple-pilot.sh \
  <source> <source-manifest> <source-sha256> <commit> <tree> \
  <stock-web-release-root> <stock-manifest-sha256> <unique-cargo-target> \
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' \
  /tmp/surface-md3-v01106-browser.ecjpYbAj
```

The current test source and screenshots are unexecuted. The first pilot must
validate the point placement, clock behavior and narrow layout. Do not treat a
missing screenshot or a failed sample as a pass.

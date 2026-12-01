# Standard single-action FAB v0.1.105 local preview

The original application source is `fe6792084e71984a4921e5a02e69ad92a65680c0`. The exact second browser
runner is `07676fb031e9d535583abba1a24cc738ea6a0e86` with tree `cf896899fc3e9665c26af96360ba558b08038dfb`. Only its FAB contrast test differs
from the application build. The four Gallery Web files have the same hashes.
This archive records a local preview on a provisional predecessor.

The workspace passed 1,735 Rust tests, provenance, formatting, Clippy and
three WebAssembly checks. Separate offscreen Metal runs passed 23 tests.
The manual clipboard test did not run.

The original native program captured 16 states with Page.screenshot, CLI and
MCP. Their PNG bytes matched. Native used the Gallery's fixed synthetic
forced palette. Browser emulation read the system colors supplied by Chrome.

```text
case material ... ok (445 steps, 37286 checks, 645.4s)
```

M433 and M434 cover legacy elevation, controls and adaptive layout. M454 and
M455 cover Increased contrast, forced colors, keyboard focus, activation and
the disabled control in the two layouts. The screenshots and readers retain
the measured state. The observer found no visible windows or surviving owned
processes.

The first Browser replay stopped at the disabled control accessibility query.
The original log and preceding captures are retained. The updated test waits
for the actual legacy controls before it reads Chrome accessibility data.
The first native reader expected the unpainted face where keyboard focus
applies a state layer. Its original sample and raw frame are also retained.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/tools/verify_fab.py browser/full/artifacts
python3 -B browser/tools/verify_fab.py --focused browser/focused/artifacts
```

The build scripts and source manifests bind the tested inputs. Each browser
invocation records its executable and scope.

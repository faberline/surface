# Surface v0.1.80 main verification

The collector pins the first actual main run after PR #256. It checks the
original artifact ZIP receipt and keeps the original job logs, JSON reports,
and selected PNGs. The verifier measures the real Regular and Bold glyphs in
both themes and preserves inherited Divider and submenu paint checks.

Verify the package with Python 3.12 and Pillow.

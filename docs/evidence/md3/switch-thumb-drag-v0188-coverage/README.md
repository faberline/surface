# Switch thumb-drag coverage

The runtime tested source `c58198dff77e4f109ff09e3b1905b3457811dcd9`.
The coverage commit is `23a9aea68744bbb0ebfa284ced23679d7021cc11` with tree `ab362a7f8b7886292c08a811998f49bbc1422f5d`.
It records the new Switch drag proof and carries forward the Switch contrast and earlier updates.
The Switch row records the native AppKit role mismatch separately from the verified drag behavior.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 718 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/814b2fdd44227f7c1c13f6dea94b5cfa7a7a88d7/docs/evidence/md3/switch-thumb-drag-v0188-runtime)
· [Prior Switch contrast coverage](https://github.com/faberline/surface/tree/57c8248d0e34d411f883db5cb209e21cd0e0236a/docs/evidence/md3/switch-forced-colors-v0187-coverage)

# Tab badge coverage

The runtime tested source `7b95f28cf8a54934a080e0856e137bed9ed8a6c3`.
The coverage commit is `90507f6a1f66430832cd34eca64708b78b59bf95` with tree `f1e874e75f3efcc5514ae0bc0696075e1b09fd47`.
It adds the Tab and Badge geometry, selection and pixel evidence.
Native spoken output and live native system contrast remain open.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 719 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/9d074b361b0be7f6095f5a03133f01ea3e2a70b2/docs/evidence/md3/tab-badges-v0191-runtime)
· [Prior Tooltip motion coverage](https://github.com/faberline/surface/tree/7ff5f9b07a560e9e7616058e2897163f5f25f86f/docs/evidence/md3/tooltip-motion-v0190-coverage)

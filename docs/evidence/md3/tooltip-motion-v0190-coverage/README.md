# Tooltip motion coverage

The runtime tested source `e285c6a9899ef2eea5b2d604ccdbb0e21a21bb7b`.
The coverage commit is `95a77cf551e4b9e92d95127ff50c0687a618cfe3` with tree `386ff35fae32bb13e80e2e8379b7b704048db96b`.
It adds the Tooltip transition, focus and pixel evidence. It also records current shared motion support.
Native spoken output and physical device touch remain open.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 719 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/15fc5996b3ff82c1903f1f37e66eed9f5de10c3d/docs/evidence/md3/tooltip-motion-v0190-runtime)
· [Prior Switch AppKit coverage](https://github.com/faberline/surface/tree/16bc98ce50caaba9527ec80f4f8b9d9186ba395c/docs/evidence/md3/switch-appkit-role-v0189-coverage)

# Switch AppKit role coverage

The runtime tested source `dfc4405143787a58c4fb1c35f8b0bcb2bd41422d`.
The coverage commit is `6401e323bcd65d06533e68125a0e15a256d1782f` with tree `6db32d15c4ef4e05e9b6521a253b14a83c77a59d`.
It adds the AppKit role and action evidence. It retains the earlier drag and color checks.
Live VoiceOver speech and native system contrast changes remain open.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 718 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/0e3f248f1218c547a240d3741d53c2c7a3aef9ef/docs/evidence/md3/switch-appkit-role-v0189-runtime)
· [Prior Switch drag coverage](https://github.com/faberline/surface/tree/c5c4d5e7a25c8e369308f1617c72a8660aef847b/docs/evidence/md3/switch-thumb-drag-v0188-coverage)

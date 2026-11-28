# Switch forced-color coverage

The runtime tested source `c660bfe4489e03da51b94231cc4e3c34878edf27`.
The coverage commit is `7ab3afa12ff8b1bd0056ea828e24aa5de8a46e31` with tree `6a8166d68fec1b9dc73e88ae0c498a04318ad3a8`.
It records the new Switch proof and carries forward the Checkbox and earlier updates.
The Switch row keeps its open native speech, real native contrast and drag checks.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 718 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/19c333731771dcb490cb57cbd8468868e2d87e17/docs/evidence/md3/switch-forced-colors-v0187-runtime)
· [Prior Checkbox coverage](https://github.com/faberline/surface/tree/89a69daee42ae45c1a55cfb91738483d9b1eeafd/docs/evidence/md3/checkbox-forced-colors-v0186-coverage)

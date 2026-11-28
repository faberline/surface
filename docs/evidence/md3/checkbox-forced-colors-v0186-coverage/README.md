# Checkbox forced-color coverage

The runtime tested source `b22e9b39327f25e05c94a2cd65d9148239d0e47b`.
The coverage commit is `5f0a091018168d9f7f8a9b4d7c782107cabfc9a4` with tree `4e9a8f047fa6bd6289726dc240083f2e314d593f`.
It records the new Checkbox proof and carries forward the Badge, Snackbar and Radio updates.
The Checkbox row remains partial while native speech and a real native contrast change still need testing.

Restore the source bundle from the runtime evidence.
Apply `coverage.patch` with `git apply --index`, then check `git write-tree`.
Run `shasum -a 256 -c source.sha256` using the archived manifest path
from the restored checkout. The recorded replay checked 718 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/57ef69c4546860d8569efad86b431acba8491588/docs/evidence/md3/checkbox-forced-colors-v0186-runtime)
· [Prior Radio coverage](https://github.com/faberline/surface/tree/00b188c9b5c74e8f54c3ead71ca40774aaee3377/docs/evidence/md3/radio-forced-colors-v0185-coverage)

# Radio forced-colors coverage

The exact runtime source is `9613aea17633488a9d0876adbdd9b80e8760acf3`.
The coverage-only commit is `7c157a5bb4c8a99260280ea4f4613b6fa4873e81` with tree `91cc79cc080014ceea4bf3c6ad4738fef24ee8cf`.
It includes the earlier Badge and Snackbar entries and the Radio update.
The Radio row remains partial while live screen-reader speech is open.

Restore the source bundle from the runtime evidence. Apply `coverage.patch` with
`git apply --index`, then check the tree with `git write-tree`. In the restored
checkout, run `shasum -a 256 -c source.sha256` using the archived manifest path.
The recorded replay checked 718 files.

[Exact runtime and source](https://github.com/faberline/surface/tree/934852fd9d9dae9d615c9e531375abb7d78c9a76/docs/evidence/md3/radio-forced-colors-v0185-runtime)
· [Prior Snackbar coverage](https://github.com/faberline/surface/tree/f5b6921ed9357d11ebf12c508c989e10d54108a7/docs/evidence/md3/snackbar-motion-v0184-coverage)

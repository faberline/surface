# Extended FAB press ripple coverage

Extended FAB remains partial. The enabled action paints a bounded ripple
inside its rounded face. Its existing labels, size and focus remain
available. Reduce Motion keeps a static pressed tint. The WebGPU checks
cover input, cancellation and a 320 dp dark right-to-left profile.

The cumulative patch starts from d3ba601f0b12c6372347efae56d51e9581628687 and produces tree 944df5dd8054a4358cf2b2e5c0dea83786d7c1f3.
Apply coverage.patch with git apply --index and compare git write-tree.
The replay checked all 726 source files.

[Extended FAB ripple runtime](https://github.com/faberline/surface/tree/5be8915c4333041442c1935a918d6430792bddce/docs/evidence/md3/extended-fab-ripple-v01107-runtime)
· [Prior Card coverage](https://github.com/faberline/surface/tree/d129303e1bbb4b8e599c81d1aff45b5abb12c3c3/docs/evidence/md3/card-ripple-v01106-coverage)

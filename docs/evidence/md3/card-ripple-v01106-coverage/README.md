# Card press ripple coverage

Cards remain partial. An enabled whole-card action shows a ripple clipped
to its rounded face. Reduce Motion gives the action a static pressed tint.
The WebGPU checks cover light and 320 dp dark right-to-left layouts.

The cumulative patch starts from 32c2dab4729ae142cae8d998462b7ffe6cb14859 and produces tree 055e30e7e061ddd03cb2e7459408d8c2c4b81cf6.
Apply coverage.patch with git apply --index and compare git write-tree.
The replay checked all 726 source files.

[Card ripple runtime](https://github.com/faberline/surface/tree/3cab95486ceeee764e0763f1f25351149e170665/docs/evidence/md3/card-ripple-v01106-runtime)
· [Prior Tabs coverage](https://github.com/faberline/surface/tree/a4143a2754d48d718ec7dafc88a967f4f58ef60e/docs/evidence/md3/tabs-offscreen-v01105-coverage)

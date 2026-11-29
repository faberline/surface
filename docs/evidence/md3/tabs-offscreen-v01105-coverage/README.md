# Web offscreen Tabs coverage

Tabs remain partial. An opted-in scrollable tab still exposes its name and
panel relationship while the scroller clips the button. A browser focus
or press reveals the tab. A disabled tab supplies its name and state.
The readback covers dark RTL at 320 dp and 200% text.

The cumulative patch starts from 2937b0030d191330b88fbbf44952d74244e53193 and produces tree eede8e2f418975ab806c9af5f3544b738db256a1.
Apply coverage.patch with git apply --index and compare git write-tree.
The replay checked all 726 source files.

[Tabs runtime](https://github.com/faberline/surface/tree/b35eec9144f6fd14282a129f6c793c059cdbf21c/docs/evidence/md3/tabs-offscreen-v01105-runtime)
· [Prior Checkbox coverage](https://github.com/faberline/surface/tree/cb139ac7f0d0298a4b3046770354b71778bb495f/docs/evidence/md3/checkbox-errors-v01104-coverage)

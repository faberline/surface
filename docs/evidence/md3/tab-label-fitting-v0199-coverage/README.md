# Tab label fitting coverage update

The Tabs family remains partial. Material 3 specifies Outline variant for the
divider. This source uses Surface variant. The Web accessibility tree omits
fully clipped tabs. Direct offscreen assistive navigation needs verification.

The cumulative record starts from `04503d5a7a2ff4e7fb23ad50f5ae079c08db37ba` and produces tree
`b1589e30be9a0dc73ca7d455101ebbb68e30ba5d`. Apply `coverage.patch` with `git apply --index` and
compare `git write-tree`. The replay checked all 723 source files.

[Tab label fitting runtime](https://github.com/faberline/surface/tree/799c26675ce2b5fcd5f8b2ba9fc76f79f160de78/docs/evidence/md3/tab-label-fitting-v0199-runtime)
· [Prior coverage](https://github.com/faberline/surface/tree/1b9984af49abf772b78ffe810e4b4a21d109146b/docs/evidence/md3/app-bar-badges-v0198-coverage)

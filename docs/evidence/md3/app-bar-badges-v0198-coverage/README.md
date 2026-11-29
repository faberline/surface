# App bar Badge coverage update

The Badge row adds the verified App bar composition to the earlier navigation,
Tabs, short-label and motion records. The headless scope includes named
accessibility controls and rendered states. Live screen-reader speech and
physical touch are untested.

The cumulative record starts from exact source `b662e348878545ca15a3d3f89b6a17cb9ed2d6e0` and produces
tree `02b640625c0cf24d28bd80f02cfed43006ff8357`. Use `git apply --index coverage.patch` and compare
`git write-tree` with the recorded tree. The replay checked all 723 files.

[App bar Badge runtime](https://github.com/faberline/surface/tree/5a1c4e991a6d02f2d849af4eaff3d4f403a9ed87/docs/evidence/md3/app-bar-badges-v0198-runtime)
· [Prior Tabs coverage](https://github.com/faberline/surface/tree/39020d111d6fb890d97f87636ee19d8fd4d464d2/docs/evidence/md3/tab-icon-only-v0197-coverage)

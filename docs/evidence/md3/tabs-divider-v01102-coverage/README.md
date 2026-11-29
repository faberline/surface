# Tabs divider coverage

Tabs remain partial. The Primary and Secondary dividers use Outline variant.
Chrome PNGs verify both exact colors in light and dark. The light palette
distinguishes Outline variant from Surface variant; the dark palette may not.
Direct offscreen assistive navigation and spoken output need separate evidence.

The cumulative record starts from `a53332e0bd324b787adebb672d28d0f1ee935e86` and produces tree
`fa4917f50c7ab8eca31e1ec17839ed5656368383`. Apply `coverage.patch` with `git apply --index` and
compare `git write-tree`. The replay checked all 723 source files.

[Tabs divider runtime](https://github.com/faberline/surface/tree/39b39d887d38a5c58b120a01719defcb771855c1/docs/evidence/md3/tabs-divider-v01102-runtime)
· [Prior Snackbar coverage](https://github.com/faberline/surface/tree/ffc0a71deb7fc18f99a182b89905ae2f6164bc43/docs/evidence/md3/snackbar-keyboard-v01101-coverage)

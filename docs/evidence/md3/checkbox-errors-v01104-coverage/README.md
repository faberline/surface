# Checkbox error coverage

Checkbox remains partial. The Gallery now demonstrates error feedback for
unchecked, checked and mixed checkboxes. The native and WebGPU runs cover
wide light and compact dark layouts. Spoken screen-reader feedback remains
unverified. Browser Forced Colors has its own earlier verification.

The cumulative patch starts from 851f454964026717000511489b2bc451f2026937 and produces tree fb52b6e626695cb98dcb125ce77b44dc97f14cea.
Apply coverage.patch with git apply --index and compare git write-tree.
The replay checked all 725 source files.

[Checkbox error runtime](https://github.com/faberline/surface/tree/dad4ff5f618af6498a399b24259922a912a4ffa7/docs/evidence/md3/checkbox-errors-v01104-runtime)
· [Prior typography coverage](https://github.com/faberline/surface/tree/0f1df1d59d5f603d3a7f0c72aec1e1ae3c4dab06/docs/evidence/md3/typography-medium-v01103-coverage)

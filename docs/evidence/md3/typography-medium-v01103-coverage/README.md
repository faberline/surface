# Material 3 Medium typography coverage

The renderers now use bundled Noto Sans CJK TC Medium 500 for the Material
roles that ask for it. The wide light and narrow dark Gallery samples show
Regular, Medium and Bold. The independent pixel check confirms distinct
stroke weights. Letter spacing in rendered text, separate Brand and Plain
faces, locale scaling and a Gallery sample for every role remain open.

The cumulative patch starts from 616b4f9b330ce436a2c687d8e4775ad443f1337a and produces tree 1269e98afe62987f820ae9a5d0137051861340b0.
Apply coverage.patch with git apply --index and compare git write-tree.
The replay checked all 725 source files.

[Typography runtime](https://github.com/faberline/surface/tree/871df9304301c55dd591da5e4499b6f9b74ffcf0/docs/evidence/md3/typography-medium-v01103-runtime)
· [Prior Tabs coverage](https://github.com/faberline/surface/tree/c5e1ae3016e1781e5f49587e53a52772a4b2e71e/docs/evidence/md3/tabs-divider-v01102-coverage)

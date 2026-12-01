# Tabs local Browser setup failure

The guarded replay used submitted-for-local-test source
`ac5167f967ed6e1bfd46545710a73d8b18727189` and tree
`0614b482e796f8887bbccd04d5c0b2c58ff5edac`. Smoke and IME passed. The Material
case stopped at step M421. The Gallery opened at its 960 by 800 test size,
which left its Tabs demo opener outside the clipped selection page. The
opener's accessibility node did not appear. The step wrote no divider
report or PNG. The prior M419/M420 report is retained. Chrome had zero
visible windows, and no observed process remained after cleanup.

The older local Cards replay with the old driver reached 115 open pages.
This replay with page retirement reached 5. Read-only target counts from
both guarded runs are retained. The measured page lifetime issue is
separate from this local fixture failure. The next fixture will open
the scene before changing to the required viewport.

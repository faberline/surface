# Surface v0.1.89 candidate checks

The original push and PR workflows checked candidate de4de63dbdce648b0e12bee05e3e3846b41ee36c against
base 2c4836bb077a97d2374c6ec07e351d02a2c04742. Both tested source tree 2c4b7b146847d7b52fd487f1ec4cb81eb0892ed8.

Each ran all eight browser and bridge suites and 401 Material steps.
The Material suite passed 33996 checks in the push and 33996
in the PR workflow. M401 and M402 cover Tab badge paint, accessible names and clearing.

Use Python 3.12 and Pillow to check the original reports and PNGs.

    python3 -E -B push/hosted.py --verify push --config-sha 1b696ee161bb31b555f950e82807094878fd3c22747ee5a8421416ca77ad4742 --manifest-sha cec9d8d2de460b6c0a4cdd60329d6d7c21acb40723b0171edd93a4ef6a1aae6d
    python3 -E -B pr/hosted.py --verify pr --config-sha 768d1d66d34b148c5c1cfa4838c6f058a46fe9611e80ce1960380b335e415f62 --manifest-sha f4a2f802766d39eec0c4776260b9d49cab8a1af210e7e1375f138e36847cb4d6

[Original push](https://github.com/faberline/surface/actions/runs/46269471618)
· [Original PR](https://github.com/faberline/surface/actions/runs/46269498798)
· [Local runtime](https://github.com/faberline/surface/tree/93e8c99a18902550eee3f1be105f130b39aa3a7d/docs/evidence/md3/tab-badges-v0189-runtime)

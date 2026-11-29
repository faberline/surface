# Surface v0.1.88 candidate checks

The original push and PR workflows checked candidate 1fe803066feeebcdb8fd720b5dd0db5e6063015f against
base 87d3d45f5628acffb97d92fa5620c83c1e8c38ac. Both tested source tree a018a7f7334d7bf08def1f888a78c1ca1eed4c2c.

Each ran all eight browser and bridge suites and 399 Material steps.
The Material suite passed 33911 checks in the push and 33911
in the PR workflow. M399 and M400 cover Tooltip motion and Reduce Motion.

Use Python 3.12 and Pillow to check the original reports and PNGs.

    python3 -E -B push/hosted.py --verify push --config-sha 79e271b3a1ea09bac455d16b72fe0219231fd9431f40f58cb0ac7afb2a1970aa --manifest-sha ddf63941d6b0fae4804eff3f13e8797cda2e4b7a84094c796852f4e22672c0d9
    python3 -E -B pr/hosted.py --verify pr --config-sha 47b5c4e80d2fc8908e6b90766790ddad4b739ab70ccc50867090ae100750a3db --manifest-sha 721901d4cbf8f83a63607e2a573fff7af90dfacbf99805d4b9522c7a1aa77c16

[Original push](https://github.com/faberline/surface/actions/runs/46257909416)
· [Original PR](https://github.com/faberline/surface/actions/runs/46257916487)
· [Local runtime](https://github.com/faberline/surface/tree/897a32f67ea52ba6b3319a0c909906206a7883ad/docs/evidence/md3/tooltip-motion-v0188-runtime)

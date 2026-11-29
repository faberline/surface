# Surface v0.1.86 candidate checks

The original push and PR workflows checked candidate 2886285c995ae779c845036669a1dfcb375029e9 against
base ea11da53f14ab6dcd93a412026879e1b9458e124. Both tested source tree cc901f3106452523f57e8d3819b5983946b4f72b.

Each ran all eight browser and bridge suites and 395 Material steps.
The Material suite passed 33242 checks in the push and 33242
in the PR workflow. Material steps M394 through M396 cover Checkbox
forced colors and the three error states.

Use Python 3.12 and Pillow to read the selected original screenshots,
reports and logs again.

    python3 -E -B push/hosted.py --verify push --config-sha 67f28d52e20d0f5c39afd50a20208eb9b879dc59eafffc342e1464504271c1da --manifest-sha c7cf9d965028e590d7ed2ac6bbf9bc64c845fb01a96badf781128ccdf173483f
    python3 -E -B pr/hosted.py --verify pr --config-sha ad9e0b8bf6b4af11e28bf76899f3eab97e85733e1771ec6579a3677fbf133be0 --manifest-sha 6b588a7ed5697c1af5b5d89cd7fe2c0a1c960e2b2000269ff9023806584af21e

[Original push](https://github.com/faberline/surface/actions/runs/46235387509)
· [Original PR](https://github.com/faberline/surface/actions/runs/46235392195)

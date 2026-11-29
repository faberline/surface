# Surface v0.1.87 candidate checks

The original push and PR workflows checked candidate 963a73171e744d66b8777b81d6915f6bee76f1c0 against
base c12ff5dc82ee3a7cec6d07f445dc5768f87241c0. Both tested source tree 6590fcf377706f76f186b38839ee97d4fc1b20a2.

Each ran all eight browser and bridge suites and 397 Material steps.
The Material suite passed 33801 checks in the push and 33801
in the PR workflow. Material steps M397 and M398 cover Switch forced colors
and thumb dragging.

Use Python 3.12 and Pillow to read the selected original screenshots,
reports and logs again.

    python3 -E -B push/hosted.py --verify push --config-sha 1402323116b8dd14b6531eec7a4382f70656b71c8084993b460e76d7251d1340 --manifest-sha ddd4fca6930e6860469939914e97d50ce212f55b260100b1388a65e006e613e6
    python3 -E -B pr/hosted.py --verify pr --config-sha 198d306e6468fdf039a654fe1320cb3aeff78c75c737c8ad9d9142a3bcab4244 --manifest-sha 7b821c2e50e670ae89a784e16dc3c19f78ba1f20cf31068c6d6fc0a8651a4153

[Original push](https://github.com/faberline/surface/actions/runs/46245595507)
· [Original PR](https://github.com/faberline/surface/actions/runs/46245602099)

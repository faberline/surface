# Surface v0.1.96 App bar badges integrated candidate CI

These are original first-attempt packets for the integrated q96 tree `f76553f5235ea3a4c035844d5752e1060ee95f52`. The candidate includes the previous macOS key-layout and media-viewer main changes. The push checkout keeps the two ordered parents. The PR checkout keeps the exact GitHub synthetic merge tree. The later main packet records the one-parent squash.

The browser packet verifies all 415 Material steps, including M415 and M416. It retains the App bar badge report and six original PNGs, plus inherited Material reports and icon-only Tabs captures. The independent local runtime snapshot is [pinned here](https://github.com/faberline/surface/tree/5411abf104727efc9ef827d182594bff3c2c1fc2/docs/evidence/md3/app-bar-badges-v0196-integrated-runtime/snapshot).

Each packet includes its first-attempt metadata, logs, original Browser ZIP and an offline readback. Recheck with `python3 -B PACKET/acquire.py verify PACKET --seal SHA256`.

- push first run 46427855437. [Run](https://github.com/faberline/surface/actions/runs/46427855437). Packet seal 24207ed3358a3bf2f52ea86811aca3f84ef969f28d6f23c42ef09d0fb29d8d50.

- pr first run 46427862832. [Run](https://github.com/faberline/surface/actions/runs/46427862832). Packet seal ec73ffb1f0bfcd498fc33f90ddeb412390e4aa53d5b6705a97abd6b63ef364af.

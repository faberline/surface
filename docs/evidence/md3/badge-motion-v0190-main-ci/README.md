# Surface v0.1.90 main verification

The original main workflow tested squash commit 499dd3979b2bf0a715bc04a290c626f85a9634c0 and source tree 152995458477230601b6cdd53b2f4751e284094a.
It passed 1638 Rust tests, all eight browser and bridge suites, 20 IME cases,
and all 403 ordered Material steps. The Material suite passed 34068 checks.
The sealed reports include the Badge motion proof and the original selected PNGs.
The archived package verifies the original uploaded ZIP digest and size.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha f53094ccc6eaa51abe7fe0a0be7d4c87148ea4a5ed6f872cbb6570e775ea4007 --manifest-sha b3b692e8faf47187c4c206b52389b1d2c4e163b1deffe1a3ddb13da3da6abb30

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46297365089)

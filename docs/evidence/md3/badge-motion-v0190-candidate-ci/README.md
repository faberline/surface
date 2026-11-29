# Surface v0.1.90 Badge motion candidate CI

The original push and PR workflows checked candidate ce406bdba28599fda0e95f7e2fb5c0dc6f455b35 against base 4f4b2d354f173a4e902c99110b8edcd961bc2e3f.
Both used source tree 152995458477230601b6cdd53b2f4751e284094a and 728 source files. Each ran eight suites, 20 IME
cases, and all 403 ordered Material steps (M1–M404, with M23 omitted). The
Material suite passed 34068 checks in the push and 34068 in the PR.
The independent Browser reader verifies Badge motion in M403 and M404.

The original candidate source and selected runtime package are retained at
[b7f20772e9b63bf80379c4106a1dba2dc7067215](https://github.com/faberline/surface/tree/b7f20772e9b63bf80379c4106a1dba2dc7067215/docs/evidence/md3/badge-motion-v0190-runtime).
Use Python 3.12 and Pillow to check the original reports and PNGs.

    python3 -E -B push/hosted.py --verify push --config-sha 0859117657fb062bd87e485b92e51b392c5d17d80ae9e31db523f48b745da97a --manifest-sha ee4a755c4b26a863e32b6800fa4e5c8f659bd55e968f542a43162a02ccd09fca
    python3 -E -B pr/hosted.py --verify pr --config-sha f1ed035a11fd21b284390f6128c3f5094377d5e32f080f947d6e4be25c172eed --manifest-sha 133aa8d85a216ec3638c72705484e8caaf3ff7fad9aad8cc6e7aa15d1f4958bf

[Original push](https://github.com/faberline/surface/actions/runs/46289892664)
· [Original PR](https://github.com/faberline/surface/actions/runs/46289897321)

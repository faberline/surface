# Surface v0.1.92 Badge candidate CI

The original GitHub push and pull request workflows tested source 44defd0e44c6da6b0e5d28a44a9a5939d6edf0ff. Both used source tree 5de3ba361ef02f423905eefbeaa0320267490df6 and base b5a454c87ae9823584d4c24b03c0f6e3f75595c0. Each package contains the original browser artifact ZIP, original job logs, source manifest, and workflow metadata.

- [First push workflow](https://github.com/faberline/surface/actions/runs/46327617468)
- [First pull request workflow](https://github.com/faberline/surface/actions/runs/46327626257)

Both ran eight suites and verified 407 ordered Material steps and 20 IME cases. The Badge reader verifies the original M407 and M408 report and samples pixels from the original PNGs.

Each package has an offline reader. Run python3 -B acquire.py verify . --seal followed by its SHA256SUMS digest.

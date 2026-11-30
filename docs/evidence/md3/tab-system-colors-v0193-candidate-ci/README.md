# Surface v0.1.93 Tab system-color candidate CI

The original GitHub push and pull request workflows tested source c93a8f805543bafb2ce193c4a11c8e1144585670. Both used source tree 2afa4f8ced0b907a42ec30f64de8ce35d6199815 and base d82b9aa8c13f714e80974296fb6e363f59b12e18. Each package contains the original browser artifact ZIP, original job logs, source manifest, and workflow metadata.

- [First push workflow](https://github.com/faberline/surface/actions/runs/46337877782)
- [First pull request workflow](https://github.com/faberline/surface/actions/runs/46337888831)

Both ran eight suites and verified 409 ordered Material steps and 20 IME cases. The Tabs reader verifies the original M409 and M410 report and samples pixels from three original WebGPU PNGs.

Each package has an offline reader. Run python3 -B acquire.py verify . --seal followed by its SHA256SUMS digest.

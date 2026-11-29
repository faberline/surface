# Original Snackbar checks for PR #260

The first push and pull request workflows tested the original Snackbar
candidate 948a334946171313f628de011cc925b66f6fff10. Both runs passed 1,609
Rust tests, three Wasm checks and eight browser and bridge suites. The
Material suite passed 391 steps and 32,757 checks. Each archive contains
the build and browser logs, source pins, typed reports and original PNGs.

The verifiers matched the original GitHub ZIP size and digest before
archiving the selected reports and images. These runs cover the original
step numbers M391 and M392. The follow-on v0.1.85 candidate uses its own
source pins and test runs.

Use Python 3.12 and Pillow to read back the two archives.

    python3 -E -B push/hosted.py --verify push \
      --config-sha 441466b3e6bf38743f9b099713411540014f03d1f66edfc668e66cdf85fdea2b \
      --manifest-sha 0982645fb037aa4d3db9ba4275944e505f62da15d00232b0bdbaa202bd0a1dae
    python3 -E -B pr/hosted.py --verify pr \
      --config-sha 73cd3aa2b007b95b748311054d41ba9e34e3a8e7d8422f851a5353b5167aef02 \
      --manifest-sha 8ed4bf47766f8818f04f82a5a55acd9dba27be87f4187ec87fd2b20a476f9971

[Original push run](https://github.com/faberline/surface/actions/runs/46216339357)
· [Original PR run](https://github.com/faberline/surface/actions/runs/46216345784)

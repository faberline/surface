# Surface v0.1.91 main verification

The original main workflow tested squash commit b5a454c87ae9823584d4c24b03c0f6e3f75595c0 and source tree dea43b705fb118653a7341e104104cfc5536095f.
It passed 1642 Rust tests, all eight browser and bridge suites, 20 IME cases,
and all 405 ordered Material steps. The Material suite passed 34377 checks.
The sealed reports include the Tab page swipe proof and the original selected PNGs.
The archived package verifies the original uploaded ZIP digest and size.

    python3 -E -B portable/hosted-main.py --verify portable --config-sha 73e2bbf1d290870df21bfe02e18a784e2b250d1cc418feeefa94e15a7a30d4d1 --manifest-sha 361ede9b9fe781f52aff3678908910dbd3c31f9b7003b6cac06f4e294061ae50

[Original GitHub workflow](https://github.com/faberline/surface/actions/runs/46325431893)

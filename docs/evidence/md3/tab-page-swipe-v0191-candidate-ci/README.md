# Surface v0.1.91 Tab page swipe candidate CI

The original push and PR workflows checked candidate a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9 against base 499dd3979b2bf0a715bc04a290c626f85a9634c0.
Both used source tree dea43b705fb118653a7341e104104cfc5536095f and 729 source files. Each ran eight suites, 20 IME
cases, and all 405 ordered Material steps (M1–M406, with M23 omitted). The
Material suite passed 34377 checks in the push and 34377 in the PR.
The independent Browser reader verifies Tab page swipe in M405 and M406.

The original candidate source and selected runtime package are retained at
[e5ce9a875f106a155679b746ecf7c14a6e2bea13](https://github.com/faberline/surface/tree/e5ce9a875f106a155679b746ecf7c14a6e2bea13/docs/evidence/md3/tab-page-swipe-v0191-runtime).
Use Python 3.12 and Pillow to check the original reports and PNGs.

    python3 -E -B push/hosted.py --verify push --config-sha 68bbaaf261d88788d35d7f9533bc6b1367dfde7e916cf2b69472eac424e3d924 --manifest-sha ad854f4a25908492e0e3f8fda715c7245769631479bcb8d2378f1aaf928d9ef2
    python3 -E -B pr/hosted.py --verify pr --config-sha 3c4846379975219e23161f6d9ee7e4fc36213d3305835b43bfa6b86c71ad5c5b --manifest-sha e7706e82da36bb1717833a906b77c32dae34af61ee04a88fc32864d780f07713

[Original push](https://github.com/faberline/surface/actions/runs/46317981953)
· [Original PR](https://github.com/faberline/surface/actions/runs/46317987259)

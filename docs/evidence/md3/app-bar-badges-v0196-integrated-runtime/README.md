# Surface v0.1.96 App Bar badge checks after integration

The tested source is commit d2227a786c471c9e20680fa98f543eac796e3d71. It joins the submitted App Bar badge change with the macOS key routing and media viewer changes already on main. The exact source is the parent of this evidence commit. The manifest identifies all 735 tracked files.

The native Gallery replay checks the count and dot in wide light LTR and compact dark RTL at 200% text. The owner actions keep focus when the badge clears. Each of six states has byte-identical screenshots across two repeats and all three Surface transports. The watcher recorded zero visible windows.

The Chrome WebGPU Material suite checks 415 steps. The snapshot includes the original App Bar badge reports and PNGs for M415 and M416, and the icon-only Tabs regression reports and PNGs for M413 and M414. It also records the full suite receipt and log digests.

From this directory, run python3 -B snapshot/verify.py verify snapshot 328d0feffe1dfb5e5b72466a4723f10c8c275cdf4bb2708898631781f8942ee2. The reader needs Pillow. For a full replay, use [snapshot/reproduce.txt](snapshot/reproduce.txt), the [tools](tools) directory, and the exact source commit.

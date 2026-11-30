# Surface v0.1.96 App bar notification badges

The tested source is commit `ea30d1c29955d3b82d4af7c31e975729e5a42049`, the parent of this evidence commit. The source manifest identifies all 731 tracked files.

The native Gallery replay checks the count and dot in wide light LTR and compact dark RTL at 200% text. The owner actions keep focus when the badge clears. All three screenshot transports and both repeats produced the same bytes for each of six states. The watcher recorded zero visible windows.

The full Chrome WebGPU Material suite passed 415 steps and 35,082 checks. The snapshot includes the App bar badge reports and original PNGs for M415 and M416, and the inherited icon-only Tabs proof for M413 and M414. It records the full suite receipt and log digests.

Verify the snapshot with Python 3 and Pillow.

```sh
python3 -B snapshot/verify.py verify snapshot 667fdd326e922b191e4353e9471b680fe9cacde03450e23641089e2f5d225391
```

For full replay, use [snapshot/reproduce.txt](snapshot/reproduce.txt). Set `TOOLS` to the [tools](tools) directory and `BUILD_SCRIPT` to `tools/build-q96-actual.sh`. Use fresh output directories and the exact source commit in the snapshot. Native spoken assistive output and physical device touch remain open.

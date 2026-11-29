# q89 Tab badges first main-run collector

After PR #265 merges, fill `config-main.example.json` with the actual squash
checkout, first original main run ID and its two job IDs. Keep attempt 1.
The local `source-q89.sha256` pins the exact 719-file q89 source. Review the
config hash before use. The collector checks exact source head/base/tree,
merged PR, squash parent, first main run, jobs, all eight suites and 401
Material steps. It validates the original artifact ZIP SHA and size and reads
inherited evidence plus the Tab badge report and PNGs.

```
python3.12 hosted-main.py --collect /tmp/surface-q89-main-original \
  --config /path/to/config-main.json --config-sha CONFIG_SHA256
python3.12 hosted-main.py --verify /tmp/surface-q89-main-original \
  --config-sha CONFIG_SHA256 --manifest-sha PACKAGE_SHA256SUMS_SHA256
```

The portable result includes `.proof.tab_badges`. No q89 main run exists in
this kit. No actual collection has been performed here.

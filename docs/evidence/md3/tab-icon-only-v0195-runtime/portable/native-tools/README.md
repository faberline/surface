# Icon-only Tabs native replay

This is an adaptation of the recovered native replay. It does not build inputs.
Use a clean, committed source candidate and binaries built from that exact source.
Supply all pins explicitly. The config creator does not infer provenance.

```
python3 create-config.py --source /absolute/source --source-commit FULL_COMMIT --source-tree FULL_TREE --source-files COUNT --binary-manifest /absolute/binary-dir/SHA256SUMS --binary-sha256 MANIFEST_SHA256 --out /absolute/config.json
./replay-native.sh check-source /absolute/config.json
./replay-native.sh check-inputs /absolute/config.json
./replay-native.sh run /absolute/config.json /absolute/new-output
```

The manifest must contain exactly two executable files in its directory:
`surface-material-gallery` and `surface-devtools`, in `sha256sum` format.
`check-inputs` checks source pins, clean status, manifest hash and binary hashes.
It cannot prove the binaries were built from that source; retain build provenance.

The replay expects `tabs-demo-icons-show` and the original fixed/scrollable
controls and tab IDs. Opening the route allows up to 128 Tab transitions;
other focus traversals retain the original limit of 36. It runs wide light fixed and compact dark RTL 200% text
scrollable profiles twice. It checks keyboard selection, semantics, independent
pixel samples, screenshot parity across Page.screenshot, CLI and MCP, and zero
visible Gallery windows at sampled points. It checks repeat equality. A failed
assumption stops the run. Review the transcript and images as well.

`verify CONFIG OUTPUT SHA256SUMS_HASH` rechecks a live run; `verify-archive`
checks an archive without live inputs. Neither establishes build provenance.
No browser, physical touch, or spoken screen reader evidence is produced.

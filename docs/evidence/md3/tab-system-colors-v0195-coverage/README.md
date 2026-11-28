# Tab system-color coverage update

The updated Tabs row starts from exact source `f953d16c6bcd5311580506a1996d93497676304b` and produces tree
`e372f23d262a3abee47ec32d75ded6bc2ff76fb4`. Replay the local change with `git apply --index coverage.patch` and
compare `git write-tree` with the recorded tree. The replay checked all 722
tracked files.

The record covers fixed, scrollable and badged Tabs. Icon-only Tabs still
need Gallery and runtime coverage. The compact large-text screenshot shows
some fixed labels exceed the recommended two lines. Spoken screen-reader
output remains unverified.

[Tab system-color runtime evidence](https://github.com/faberline/surface/tree/36bb0e0e53d04d3a3fd877721ae4ebcbdc6d424a/docs/evidence/md3/tab-system-colors-v0195-runtime)
· [Prior Badge coverage](https://github.com/faberline/surface/tree/70da6e4c8cf4b8cd6d7ae33de9aa45125906eab5/docs/evidence/md3/badges-v0194-coverage)
· [Prior Badge runtime](https://github.com/faberline/surface/tree/2dad832f87991f450ad3d730557eabf3a9798ff6/docs/evidence/md3/badges-v0194-runtime)

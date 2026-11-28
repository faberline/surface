# Badge acknowledgement coverage

The runtime tested source `d9dead149d42edfa8d1337d3b1d981f9d6d6ec6b`. The coverage commit is
`9caf9398837f9d41698d1d58268931a0755bbf9f` with tree `0683d52482f9c57719a17a6ea7469d810f210e6c`. Badge retains Partial status.
The native and Chrome records verify optional acknowledgement motion.

Restore the exact runtime source and apply `coverage.patch`
with `git apply --index`. Check the tree with `git write-tree`.
The replay checked all 721 files against the archived `source.sha256`.

[Runtime and source](https://github.com/faberline/surface/tree/c934176a06cc7c3363b2af9368799542aa9d21e8/docs/evidence/md3/badge-motion-v0192-runtime)
· [Previous coverage](https://github.com/faberline/surface/tree/531ae89419558b0229072a2556342abd6e66d36f/docs/evidence/md3/tab-badges-v0191-coverage)

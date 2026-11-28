# Hero carousel controls coverage update

The updated Carousel row starts from exact source `f022865217f676f662781b8a885c534383d1fb93` and produces tree
`6ef6b5baf8ec1878fff37fa99a2b8eb7c4b7de49`. Replay the local change with `git apply --index coverage.patch` and
compare `git write-tree` with the recorded tree. The replay checked all 722
tracked files.

The record covers shared Hero controls, including input, focus, RTL,
Reduce Motion and original PNGs. The Carousel row remains partial.

[Hero carousel controls runtime evidence](https://github.com/faberline/surface/tree/4875a2ade141e2702beda835e9987609ddbde222/docs/evidence/md3/hero-carousel-controls-v0196-runtime)
· [Prior Tab coverage](https://github.com/faberline/surface/tree/d006510cce95cd9778a77c7a93bc3d3f18d3868e/docs/evidence/md3/tab-system-colors-v0195-coverage)
· [Prior Tab runtime](https://github.com/faberline/surface/tree/36bb0e0e53d04d3a3fd877721ae4ebcbdc6d424a/docs/evidence/md3/tab-system-colors-v0195-runtime)

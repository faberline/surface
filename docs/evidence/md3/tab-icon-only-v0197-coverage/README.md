# Icon-only Tabs coverage update

The updated Tabs row starts from exact source `0db9dc867da16ac8c10f80d1d9651230e194d6f3` and produces tree
`c8e628bd49db6a8774a2e27b134af7c1128043d2`. Replay the local change with `git apply --index coverage.patch` and
compare `git write-tree` with the recorded tree. The replay checked all 722
tracked files.

The record covers named icon-only tabs, linked panels and projected
accessibility. Fixed label wrapping at 200% text remains open.

[Icon-only Tabs runtime evidence](https://github.com/faberline/surface/tree/769fe26fe0c2f7dc9159e42005e95da2481497aa/docs/evidence/md3/tab-icon-only-v0197-runtime)
· [Prior Carousel coverage](https://github.com/faberline/surface/tree/46c593fa6e1c451562b518f23340c9f3a9f137b6/docs/evidence/md3/hero-carousel-controls-v0196-coverage)
· [Prior Carousel runtime](https://github.com/faberline/surface/tree/4875a2ade141e2702beda835e9987609ddbde222/docs/evidence/md3/hero-carousel-controls-v0196-runtime)

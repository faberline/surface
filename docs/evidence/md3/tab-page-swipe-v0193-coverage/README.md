# Tab page swipe coverage

The tested source is `e94c84429572e8970f633d9b4fbc6b491bc513cf`. The updated coverage is in
commit `f122fecc37bebfe65bf812d148a856a31c7bd5fd` with tree `bf9a24976fe0279106adc05e48211151d1394368`.

Restore the runtime source and apply `coverage.patch` with
`git apply --index`. Compare `git write-tree` to the
recorded tree. A fresh replay checked all 722 source files.

[Runtime and tested source](https://github.com/faberline/surface/tree/42ef2b017e3c81d55394da40e28b72c078367baa/docs/evidence/md3/tab-page-swipe-v0193-runtime)
· [Prior coverage](https://github.com/faberline/surface/tree/6ff68957397358bbd69450829f48a439c6adc012/docs/evidence/md3/badge-motion-v0192-coverage)

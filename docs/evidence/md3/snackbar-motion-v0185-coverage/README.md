# Snackbar motion coverage

Snackbar remains partial. Native and WebGPU tests now cover exit motion,
focus return and Reduce Motion for the v0.1.85 candidate. Spoken assistive
output and other compact placements need more evidence.

Apply coverage.patch to 42dc700f9471ba5b9e208901e004882ca20c2fff with git apply --index. The resulting
tree is f8e9cde18fb721bece79a8bd2121fd0a3d6df704. The offline replay checked all 718 tracked files.

[Snackbar runtime](https://github.com/faberline/surface/tree/f276d77bc9373cec96438864492fa1f40176f8f6/docs/evidence/md3/snackbar-motion-v0185-runtime)
· [Radio coverage](https://github.com/faberline/surface/tree/7c58da4b32d203480ef24391e553cfb114ffe39f/docs/evidence/md3/radio-standalone-v0184-coverage)

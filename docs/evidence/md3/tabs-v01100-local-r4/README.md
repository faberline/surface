# Tabs v0.1.100 local Browser replay

The runner came from `646b843c78e416699e73a448a9dd28b3d4608e6a` and tree `803be4b2f6c3722aef3494e5fdb46ea5aa9e1d06`. The four Gallery Web
files match the previously tested application bytes. The 26 affected Rust
tests, formatting, native check and two Wasm package checks passed.

M421 and M422 open the Gallery scene before checking its exact
Gallery viewport before trusted keyboard input. The driver closes finished
pages before it opens another page. This run used one guarded headless
Chrome for smoke, IME and Material. It recorded no visible windows or
processes left after cleanup.

```text
case smoke ... ok (19 steps, 34 checks, 1.7s)
case ime ... ok (20 steps, 77 checks, 0.7s)
case material ... ok (423 steps, 35979 checks, 623.4s)
```

The read-only Chrome target samples reached 115
open pages in the older local Cards replay with the same old driver. The
Tabs replay reached 5 pages with the updated
driver. At M422 the samples showed 112 and 3 pages. These local measurements show retained pages in the old driver.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B browser/verification/readback.py --baseline browser/baseline browser/captures
python3 -B browser/verification/tools/verify_tab_divider.py browser/captures
```

The build commands are in `build/build.sh`. The Chrome invocation and
input hashes are in `browser/invocation.json`.

- [Native, Metal and original stock application evidence](https://github.com/faberline/surface/tree/24bb6735d846675b7f7f17d3d6511e17c6e3627c/docs/evidence/md3/tabs-v01100-local)
- [Original GitHub PR viewport failure](https://github.com/faberline/surface/tree/77d44ed81982834cdbaf4c3bddc2093d5571fdf5/docs/evidence/md3/tabs-v01100-r2-original-pr-failure)
- [Original GitHub push viewport failure](https://github.com/faberline/surface/tree/77d44ed81982834cdbaf4c3bddc2093d5571fdf5/docs/evidence/md3/tabs-v01100-r2-original-push-failure)

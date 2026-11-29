# Surface Badge motion draft proof

Source `ce406bdba28599fda0e95f7e2fb5c0dc6f455b35` has tree `152995458477230601b6cdd53b2f4751e284094a` and 728 files. It is based on the merged #272 head `4f4b2d354f173a4e902c99110b8edcd961bc2e3f`. The successful original Browser replay passed 403 ordered steps and 34,068 checks. The earlier draft attempt failed at inherited M351 on its older source revision and is retained as failure history only. The native receipt has 8 screenshots across 4 runs, with three matching capture transports and zero visible windows. Compiled binaries are not included.

This is a local draft proof. It does not claim published release evidence.

Use Python 3.12 with Pillow. Verify the sealed archive with:

```sh
python3.12 -B readback.py --root . --seal <package-seal>
```

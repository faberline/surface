# Surface v0.1.79 main verification

The archive pins the first actual main run after PR #255. It keeps both
hosted job logs, the original Browser ZIP receipt, and the original Divider
and earlier menu screenshots selected from that ZIP. The verifier reads
the original Divider geometry, semantics, focus return, and theme pixels.

Use Python 3.12 and Pillow. Read back the sealed package from its directory.

```sh
python3 -E -B hosted-main.py --verify . --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA
```

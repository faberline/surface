# Surface v0.1.78 main verification

The archive pins the first actual main run after the review of PR #254.
It keeps both hosted job logs, the original Browser ZIP receipt and selected
unaltered reports and PNGs. The Browser job runs Chrome WebGPU with SwiftShader
and checks the resolved system colors in both choice menu styles.

Use Python 3.12 and Pillow. Read back the sealed package from its directory.

```sh
python3 -E -B hosted-main.py --verify . --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA
```

#!/usr/bin/env python3
"""Verify the primary and secondary tab divider pixels in original WebGPU PNGs."""

import hashlib
import json
import math
from pathlib import Path
import sys

from PIL import Image


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_dividers(artifacts):
    report_path = artifacts / "material-tabs.json"
    report = json.loads(report_path.read_text())
    require(report["page_errors"] == [], "Tabs runtime reported page errors")
    result = {}
    for theme in ("light", "dark"):
        case = report["fixed"][theme]
        capture = f"fixed-{theme}"
        require(case["capture"] == capture, f"unexpected {theme} capture")
        file = artifacts / f"material-tabs-{capture}.png"
        scale = case["dpr"]
        left, top, width, height = case["canvas"]
        outline = tuple(case["outline_variant"])
        surface = tuple(case["surface_variant"])
        require(len(outline) == len(surface) == 3, f"invalid {theme} palette colors")
        if theme == "light":
            require(outline != surface, "the light palette does not distinguish the two roles")
        require(len(case["divider_samples"]) == len(case["bars"]) == 2,
                f"expected both families in the {theme} capture")
        with Image.open(file) as original:
            require(original.format == "PNG" and original.width == width * scale,
                    f"original {theme} PNG dimensions differ")
            png = original.convert("RGB")
            samples = {}
            for kind, bar, divider in zip(("primary", "secondary"), case["bars"],
                                          case["divider_samples"], strict=True):
                x, y = divider["point"]
                dx, dy, dw, dh = divider["rect"]
                require(abs(dw - bar[2]) <= .75 and abs(dh - 1.) <= .75
                        and dx <= x < dx + dw and dy <= y < dy + dh
                        and 0 <= x < width and 0 <= y < height,
                        f"invalid {theme} {kind} divider geometry")
                point = math.floor((left + x) * scale), math.floor((top + y) * scale)
                actual = png.getpixel(point)
                require(actual == outline,
                        f"{theme} {kind} PNG at {point}: expected {outline}, found {actual}")
                samples[kind] = {"point": point, "rgb": actual}
        result[theme] = {"file": file.name, "sha256": hashlib.sha256(file.read_bytes()).hexdigest(),
                         "samples": samples}
    return {"report_sha256": hashlib.sha256(report_path.read_bytes()).hexdigest(), "themes": result}


if __name__ == "__main__":
    print(json.dumps(read_dividers(Path(sys.argv[1])), indent=2))

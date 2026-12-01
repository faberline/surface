"""Compare settled original Tabs captures before and after rendered tracking."""
import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image

CASES = {
    "wide_picture": ("tabs-demo-overview", 56, 57),
    "compact_picture": ("tabs-demo-history", 168, 169),
}


def read_sample(root, name):
    report = json.loads((root / "browser-material-tab-label-fitting.json").read_text())
    record = report[name]
    left, top, width, height = record["label"]
    x, y, _, _ = record["canvas"]
    dpr = record["dpr"]
    edge = tuple(round(value * dpr)
                 for value in (x + left, y + top, x + left + width, y + top + height))
    path = root / record["file"]
    with Image.open(path) as image:
        crop = image.convert("RGB").crop(edge)
        ink = tuple(record["color"])
        marked = [(i % crop.width, i // crop.width)
                  for i, rgb in enumerate(crop.get_flattened_data()) if rgb == ink]
        assert marked, f"{name}: selected label ink not found"
        min_x, max_x = min(x for x, _ in marked), max(x for x, _ in marked)
        assert len(marked) == record["pixels"], f"{name}: original PNG differs from report"
        return {"label": record["id"], "rect": record["label"], "ink_pixels": len(marked),
                "ink_span_px": max_x - min_x + 1, "color": list(ink),
                "png_sha256": hashlib.sha256(path.read_bytes()).hexdigest()}


def compare(before, after):
    result = {}
    for key, (name, width_before, width_after) in CASES.items():
        standard = read_sample(before, key)
        tracked = read_sample(after, key)
        assert standard["label"] == name == tracked["label"]
        assert standard["rect"][2] == width_before and tracked["rect"][2] == width_after
        assert standard["rect"][:2] == tracked["rect"][:2] and standard["rect"][3] == tracked["rect"][3]
        assert standard["color"] == tracked["color"]
        assert standard["png_sha256"] != tracked["png_sha256"]
        assert tracked["ink_span_px"] > standard["ink_span_px"]
        result[key] = {"baseline": standard, "tracked": tracked}
    return {"status": "PASS", "labels": result}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline_artifacts", type=Path)
    parser.add_argument("tracked_artifacts", type=Path)
    args = parser.parse_args()
    print(json.dumps(compare(args.baseline_artifacts, args.tracked_artifacts), indent=2))


if __name__ == "__main__":
    main()

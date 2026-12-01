#!/usr/bin/env python3
"""Read every original native Extended FAB frame and its rendered pixels."""

import argparse
import hashlib
from itertools import product
import json
from pathlib import Path

from PIL import Image, ImageChops


COMMIT = "49824333b6b6599396daed8699bbe04ff8ed93bb"
TREE = "6ae36c13953da90c3bd8cb1c411b7ad5fcf8ad00"
ACTION = "extended-fab-action"
NAME = "新增專案筆記"
PALETTES = ("tonal-primary", "tonal-secondary", "tonal-tertiary", "primary", "secondary", "tertiary")
SIZES = {"small": (56, 16, 24), "medium": (80, 20, 28), "large": (96, 28, 36)}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def near(left, right, tolerance=5):
    return max(abs(a - b) for a, b in zip(left, right, strict=True)) <= tolerance


def verify(run):
    seal = run / "SHA256SUMS"
    inventory = [f"{sha(path)}  {path.relative_to(run).as_posix()}"
                 for path in sorted(run.rglob("*")) if path.is_file() and path != seal]
    assert seal.read_text().splitlines() == inventory, "The original runtime packet seal differs"
    report = json.loads((run / "report.json").read_text())
    assert (report["source_commit"], report["source_tree"]) == (COMMIT, TREE)
    assert report["reduced_motion"] is True and report["window_samples"] and not any(report["window_samples"])
    assert report["keyboard"]["before"] is None and report["keyboard"]["focused"] == ACTION
    assert report["keyboard"]["after"] == "已新增 1 則筆記"
    records = report["records"]
    keys = ("theme", "palette", "size", "text_only", "lowered")
    actual = {tuple(row[k] for k in keys): row for row in records}
    expected = set(product(("light", "dark"), PALETTES, SIZES, (False, True), (False, True)))
    assert len(records) == len(actual) == 144 and set(actual) == expected

    shadows = {}
    for key, record in actual.items():
        theme, palette, size, text_only, lowered = key
        stem = f"{theme}-{palette}-{size}-{'text' if text_only else 'icon'}-{'lowered' if lowered else 'standard'}"
        assert (record["frame"], record["image"]["file"]) == (stem + ".json", stem + ".png")
        frame = json.loads((run / record["frame"]).read_text())
        controls = [node for node in frame["dom"]["nodes"] if node["role"] == "Button" and node["name"] == NAME]
        assert len(controls) == 1 and controls[0]["stable_id"] == ACTION and controls[0]["disabled"] is False
        nodes = {node["stable_id"]: node for node in frame["dom"]["nodes"] if node.get("stable_id")}
        style = nodes[ACTION + "-face"]["style"]
        height, radius, icon_size = SIZES[size]
        geom = record["geometry"]
        face = geom["face"]
        assert near((face["height"], geom["radius"]), (height, radius), 0.75)
        assert (ACTION + "-icon" in nodes) != text_only
        if not text_only:
            icon = geom["icon"]
            assert near((icon["width"], icon["height"]), (icon_size, icon_size), 0.75)
        path = run / record["image"]["file"]
        assert sha(path) == record["image"]["sha256"]
        x, y, w, h = (face[part] for part in ("x", "y", "width", "height"))
        with Image.open(path) as source:
            assert source.format == "PNG" and source.size == (1100, 880)
            picture = source.convert("RGB")
        assert near(picture.getpixel((int(x + w / 2), int(y + 4))), style["background"][:3])
        assert not near(picture.getpixel((int(x + 2), int(y + 2))), style["background"][:3], 10)
        start = int(x + w) + 1
        shadow = picture.crop((start, int(y + h / 4), start + 8, int(y + h * 3 / 4)))
        paired = (theme, palette, size, text_only)
        if not lowered:
            shadows[paired] = (shadow, record["shadows"])
        else:
            other, other_styles = shadows[paired]
            assert other_styles != record["shadows"], stem
            assert ImageChops.difference(other, shadow).getbbox(), stem + " shadow pixels did not change"
    return {"status": "PASS", "source_commit": COMMIT, "source_tree": TREE,
            "native_variant_cases": 144, "rendered_shadow_pairs": len(shadows),
            "windows": 0, "window_samples": len(report["window_samples"]),
            "keyboard_activations": 1, "packet_sha256": sha(seal)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path)
    args = parser.parse_args()
    print(json.dumps(verify(args.run.resolve(strict=True)), indent=2))


if __name__ == "__main__":
    main()

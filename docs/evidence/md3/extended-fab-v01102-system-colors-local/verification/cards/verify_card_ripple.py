"""Independently read original Card ripple frames for both motion preferences."""
import hashlib
import json
from math import floor
from pathlib import Path
import sys

from PIL import Image

SCENES = {
    "wide": ("browser-material-card-ripple.json", "M423", "wide-light", False, 46),
    "compact": ("browser-material-card-ripple-reduced.json", "M453", "compact-dark-rtl-200", True, 0),
}
STATES = ("baseline", "early", "held")


def distance(first, second):
    return sum(abs(a - b) for a, b in zip(first, second, strict=True))


def verify(root):
    root = Path(root)
    findings = {}
    browsers = set()
    for scene, (report_name, step, profile, reduced, early_ms) in SCENES.items():
        report = json.loads((root / report_name).read_text())
        assert report["steps"] == [step] and not report["errors"]
        browsers.add(report["browser"])
        row = report[scene]
        assert row["profile"] == profile and row["reduced_motion"] is reduced
        assert row["early_ms"] == early_ms and row["held_ms"] == 300
        assert row["dpr"] == 2
        assert row["activations_after"] == row["activations_before"] + 1
        x, y, w, h = row["card"]
        assert row["near"] == [x + 8, y + h / 2]
        assert row["far"] == [x + w - 8, y + h / 2]
        assert row["corner"] == [x + 1, y + 1]
        origin = row["canvas"][:2]
        points = [tuple(floor((a + b) * row["dpr"]) for a, b in zip(origin, row[where], strict=True))
                  for where in ("near", "far", "corner")]
        originals = {}
        pixels = {}
        for state, filename in zip(STATES, row["images"], strict=True):
            assert filename == f"material-card-ripple-{profile}-{state}.png"
            path = root / filename
            with Image.open(path) as image:
                rgb = image.convert("RGB")
                assert rgb.width == row["canvas"][2] * 2
                pixels[state] = [list(rgb.getpixel(point)) for point in points]
            assert pixels[state] == row[state], (profile, state)
            originals[state] = hashlib.sha256(path.read_bytes()).hexdigest()
        base, early, held = (pixels[state] for state in STATES)
        assert distance(early[0], base[0]) >= 5 and distance(held[1], base[1]) >= 5
        assert distance(early[2], base[2]) <= 4 and distance(held[2], base[2]) <= 4
        if reduced:
            assert early == held and distance(early[1], base[1]) >= 5
        else:
            assert distance(early[1], base[1]) <= 4 and distance(early[1], held[1]) >= 5
        findings[profile] = {"step": step, "points": points, "pixels": pixels,
                             "original_png_sha256": originals}
    assert len(browsers) == 1
    return {"status": "PASS", "browser": browsers.pop(), "profiles": findings}


if __name__ == "__main__":
    print(json.dumps(verify(Path(sys.argv[1])), indent=2))


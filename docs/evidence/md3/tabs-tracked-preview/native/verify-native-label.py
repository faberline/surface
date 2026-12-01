"""Compare selected Tab label dimensions from original native stock replays."""
import hashlib
import json
from math import ceil, floor, isclose
from pathlib import Path
import sys

from PIL import Image

PROFILES = {"wide-light": 1, "compact-dark-rtl-200": 2}
TAB_LABEL = "tabs-demo-activity-label"
PHASE = "activity-selected"


def read(root, repeat, profile, scale):
    path = root / f"repeat-{repeat}" / profile
    frame = json.loads((path / f"{PHASE}.json").read_text())
    index, label = next((i, node) for i, node in enumerate(frame["dom"]["nodes"])
                        if node.get("stable_id") == TAB_LABEL)
    assert label["text"] == "最新活動"
    style = label["style"]
    assert style["font_size"] == 14 * scale and style["line_height"] == 20 * scale
    assert style["font_weight"] == 500 and isclose(style["letter_spacing"], .1 * scale, abs_tol=1e-7)
    bounds = frame["layout"]["nodes"][index]["bounds"]
    crop_box = (ceil(bounds["x"]), ceil(bounds["y"]),
                floor(bounds["x"] + bounds["width"]), floor(bounds["y"] + bounds["height"]))
    png = path / f"{PHASE}.png"
    data = png.read_bytes()
    for suffix in ("page", "mcp", "first"):
        assert (path / f"{PHASE}-{suffix}.png").read_bytes() == data, (profile, suffix)
    with Image.open(png) as image:
        crop = image.convert("RGB").crop(crop_box)
        ink = tuple(style["foreground"][:3])
        colored = [(i % crop.width, i // crop.width) for i, pixel in enumerate(crop.get_flattened_data())
                   if all(abs(a - b) <= 6 for a, b in zip(pixel, ink))]
        assert len(colored) >= 16, (profile, "label has no readable ink")
        xs, ys = zip(*colored)
    return {"width_dp": bounds["width"], "height_dp": bounds["height"],
            "text_sp": style["font_size"], "line_sp": style["line_height"],
            "tracking_sp": style["letter_spacing"], "weight": style["font_weight"],
            "ink_pixels": len(colored), "relative_pixel_span": [min(xs), max(xs), min(ys), max(ys)],
            "png_sha256": hashlib.sha256(data).hexdigest()}


def compare(before, after):
    out = {}
    for profile, scale in PROFILES.items():
        pair = {}
        for name, root in (("baseline", before), ("tracked", after)):
            first = read(root, 1, profile, scale)
            assert read(root, 2, profile, scale) == first, (profile, name, "repeat differs")
            pair[name] = first
        assert pair["tracked"]["png_sha256"] != pair["baseline"]["png_sha256"]
        assert pair["tracked"]["width_dp"] > pair["baseline"]["width_dp"], (profile, pair)
        out[profile] = pair
    return {"status": "PASS", "profiles": out}


if __name__ == "__main__":
    print(json.dumps(compare(Path(sys.argv[1]), Path(sys.argv[2])), indent=2))

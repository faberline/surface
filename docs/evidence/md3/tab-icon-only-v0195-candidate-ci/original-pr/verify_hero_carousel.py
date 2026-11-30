"""Read the original Hero carousel focus pixels from the Chrome PNGs."""
from collections import Counter
from math import floor
from pathlib import Path

from PIL import Image, ImageChops

from evidence_common import data, digest, require

REPORT = "browser-material-hero-controls.json"


def read_pair(artifacts, label, paint, width):
    canvas = paint["canvas"]
    viewport = paint["viewport"]
    scale = paint["dpr"]
    require(canvas[2:] == [width, 760] and viewport == [width, 804] and scale == 2,
            f"{label} viewport geometry differs")
    x, y, w, h = paint["button"]
    probe = paint["sample"]
    require(w >= 48 and h >= 40 and probe == [x + w / 3, y - 4, w / 3, 6],
            f"{label} source focus probe differs")
    left, top, pw, ph = probe
    box = tuple(floor(value * scale + .5) for value in (
        canvas[0] + left, canvas[1] + top,
        canvas[0] + left + pw, canvas[1] + top + ph))
    crops = []
    originals = {}
    for state in ("unfocused", "focused"):
        path = artifacts / f"material-carousel-hero-{label}-{state}.png"
        with Image.open(path) as image:
            require(image.format == "PNG" and image.size == (width * 2, 804 * 2),
                    f"{label} {state} original size differs")
            require(0 <= box[0] < box[2] <= image.width
                    and 0 <= box[1] < box[3] <= image.height,
                    f"{label} focus probe falls outside the PNG")
            crops.append(image.convert("RGB").crop(box))
        originals[state] = digest(path)
    before, after = crops
    require(Counter(before.getdata()) != Counter(after.getdata()),
            f"{label} focus did not change the original outline colors")
    changes = sum(pixel != (0, 0, 0) for pixel in
                  ImageChops.difference(before, after).getdata())
    require(changes >= 8, f"{label} focus changed too few pixels")
    return {"originals": originals, "outline_pixels_changed": changes, "probe_px": list(box)}


def verify_hero_carousel(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["errors"] == [[], []],
            "Hero carousel Chrome identity or page errors differ")
    wide = report["wide"]
    compact = report["compact"]
    require(wide["focus_at_end"] == "carousel-hero-prev" and wide["active_at_end"] == 5,
            "Hero carousel focus did not move to the previous action at the end")
    start, later = compact["offsets"]
    require(later > start and compact["focus_after_next"] == "carousel-hero-next",
            "Compact RTL Hero carousel did not advance and retain focus")
    return {"report_sha256": digest(path), "frames": {
        "wide": read_pair(artifacts, "light-ltr", wide["paint"], 960),
        "compact": read_pair(artifacts, "compact-dark-rtl", compact["paint"], 320),
    }}

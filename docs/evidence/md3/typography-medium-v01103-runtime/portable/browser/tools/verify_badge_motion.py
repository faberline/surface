"""Repeat the original pixel check for each WebGPU Badge motion phase."""
import json
from math import ceil, floor
from pathlib import Path

from PIL import Image

from evidence_common import digest, require

REPORT = "browser-material-badge-motion.json"
PREFIX = "material-badge-motion-"


def decode(artifacts, name, size):
    path = artifacts / (PREFIX + name + ".png")
    with Image.open(path) as png:
        require(png.format == "PNG" and png.size == size, f"unexpected original PNG: {path}")
        return png.convert("RGB"), digest(path)


def pixels(image, canvas, badge):
    x, y, width, height = badge
    require(width > 0 and height > 0, "empty badge paint probe")
    points = []
    for row in range(ceil(height)):
        for col in range(ceil(width)):
            point = (floor((canvas[0] + x + col + 0.5) * 2),
                     floor((canvas[1] + y + row + 0.5) * 2))
            require(0 <= point[0] < image.width and 0 <= point[1] < image.height,
                    f"badge pixel probe left the PNG: {point}")
            points.append(image.getpixel(point))
    return points


def changed(first, second):
    require(len(first) == len(second), "badge sampling grids differ")
    return sum(a != b for a, b in zip(first, second))


def verify_badge_motion(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = json.loads(path.read_text())
    require(report["browser"] == browser and report["steps"] == ["M401", "M402"]
            and report["errors"] == [], "unexpected Badge motion report")
    normal = report["normal"]
    require(normal["normal_exit_removed_face"] and normal["pointer_acknowledged"]
            and normal["reopened_pixels_match"], "normal Badge exit or reverse route differs")
    require(normal["canvas"][2:] == [640, 620], "wrong light canvas")
    frames, images = {}, {}
    for name in ("light-full", "light-exit-mid", "light-reopened", "light-cleared"):
        image, images[name] = decode(artifacts, name, (1280, 1328))
        frames[name] = pixels(image, normal["canvas"], normal["badge"])
    mid = changed(frames["light-full"], frames["light-exit-mid"])
    reopened = changed(frames["light-full"], frames["light-reopened"])
    cleared = changed(frames["light-reopened"], frames["light-cleared"])
    require(mid == normal["mid_fade_changed_pixels"] and mid > 0 and reopened <= 2
            and cleared == normal["cleared_changed_pixels"] and cleared > 0,
            "normal paint phases do not match the original screenshots")

    reduced = report["reduced"]
    require(reduced["viewport"] == [320, 580] and reduced["text_scale"] == 2
            and reduced["direction"] == "rtl" and reduced["reduced_motion"] is True
            and reduced["canvas"][2:] == [320, 580], "wrong compact motion profile")
    full, images["dark-rtl-200-full"] = decode(artifacts, "dark-rtl-200-full", (640, 1248))
    gone, images["dark-rtl-200-cleared"] = decode(artifacts, "dark-rtl-200-cleared", (640, 1248))
    snap = changed(pixels(full, reduced["canvas"], reduced["badge"]),
                   pixels(gone, reduced["canvas"], reduced["badge"]))
    require(snap == reduced["cleared_changed_pixels"] and snap > 0,
            "Reduce Motion paint does not match the original screenshots")
    return {"report_sha256": digest(path), "mid_fade_pixels": mid,
            "reopened_pixel_difference": reopened, "cleared_pixels": cleared,
            "reduce_motion_cleared_pixels": snap, "images": images}

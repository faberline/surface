"""Read back forced-color Tab ink from each original WebGPU PNG."""

from math import floor
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require

REPORT = "browser-material-tab-system-colors.json"


def point(image, canvas, scale, position):
    x, y = position
    return list(image.getpixel((floor((canvas[0] + x) * scale),
                                floor((canvas[1] + y) * scale))))


def count_color(image, canvas, scale, rect, color):
    x, y, width, height = rect
    edges = ((canvas[0] + x) * scale, (canvas[1] + y) * scale,
             (canvas[0] + x + width) * scale, (canvas[1] + y + height) * scale)
    left, top, right, bottom = (floor(edge + .5) for edge in edges)
    require(0 <= left < right <= image.width and 0 <= top < bottom <= image.height,
            "Tab original probe is outside the PNG")
    return sum(pixel == tuple(color) for pixel in image.crop((left, top, right, bottom)).getdata())


def verify_tab_system_colors(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    original = data(path)
    require(original["browser"] == browser and original["steps"] == ["M409", "M410"]
            and original["errors"] == [] and original["compact_errors"] == [], "Tab system color report identity differs")
    results = {}
    for key, profile, width, height in (
        ("plain", "wide-light", 960, 800),
        ("scrollable", "scrollable-light", 960, 800),
        ("badged", "compact-dark-rtl-200", 320, 960),
    ):
        item = original[key]
        name = f"material-tabs-system-colors-{profile}.png"
        require(item["file"] == name and item["canvas"][2:] == [width, height],
                "Tab system color viewport differs")
        image_path = artifacts / name
        with Image.open(image_path) as raw:
            require(raw.format == "PNG" and raw.width == item["viewport"][0] * item["dpr"],
                    "Tab source PNG size differs")
            image = raw.convert("RGB")
        canvas = item["canvas"]
        scale = item["dpr"]
        for target, color in (("focus", "canvas_foreground"), ("underline", "canvas_foreground"),
                              ("panel", "canvas_background")):
            require(point(image, canvas, scale, item[target]) == item[color],
                    f"Tab {target} does not paint {color}")
        require([probe["id"] for probe in item["disabled"]] == ["tabs-demo-lock", "tabs-demo-private"],
                "missing disabled Tab proof")
        inks = [
            count_color(image, canvas, scale, probe["label"], item["gray_text"])
            for probe in item["disabled"]
        ]
        require(inks == [probe["pixels"] for probe in item["disabled"]]
                and min(inks) > 8, "disabled ink original PNG differs")
        count = count_color(image, canvas, scale, item["panel_label"], item["canvas_foreground"])
        require(count == item["panel_label_pixels"] and count > 8, "linked panel text PNG differs")
        results[key] = {"sha256": digest(image_path), "gray_text": item["gray_text"],
                        "disabled_pixels": inks, "panel_text_pixels": count}
    return {"report_sha256": digest(path), "frames": results}

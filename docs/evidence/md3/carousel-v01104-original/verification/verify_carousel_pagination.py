#!/usr/bin/env python3
"""Read the Carousel page marker, pointer layers and focus from the original PNGs."""

from hashlib import sha256
from math import floor, isfinite
from pathlib import Path

from PIL import Image

from evidence_common import data, require


PROFILES = {"wide-light-hero": (960, 12, 48), "compact-dark-rtl-full-screen": (320, 6, -48)}
STATES = ("initial", "hover", "press", "landed", "focus")


def near(a, b):
    return isfinite(a) and isfinite(b) and abs(a - b) < 0.75


def property_value(node, name):
    return next((item["value"]["value"] for item in node.get("properties", [])
                 if item["name"] == name), None)


def center(bounds):
    x, y, w, h = bounds
    return x + w / 2, y + h / 2


def verify(paths):
    directory = Path(paths).resolve(strict=True)
    report = data(directory / "browser-material-carousel-pagination.json")
    require(report["browser"].startswith(("Chrome/", "HeadlessChrome/")), "missing Chrome version")
    require([p["profile"] for p in report["profiles"]] == list(PROFILES), "unexpected pagination profiles")
    profiles = {}
    for item in report["profiles"]:
        name = item["profile"]
        width, per_row, step = PROFILES[name]
        group_x, group_y, group_width, group_height = item["group"]
        require(near(group_width, width) and near(group_height, 48 * (12 / per_row)),
                f"{name} group geometry")
        require(item["dpr"] == 2 and item["width"] == width, f"{name} tested dimensions")
        require(len(item["dots"]) == 12, f"{name} real dot count")
        for index, bounds in enumerate(item["dots"]):
            row, col = divmod(index, per_row)
            x, y, w, h = bounds
            row_start = group_x + (width - abs(step) * per_row) / 2
            expected_x = row_start + (col if step > 0 else per_row - 1 - col) * abs(step)
            require(near(x, expected_x) and near(y, group_y + 48 * row)
                    and all(near(length, 48) for length in (w, h)), f"{name} dot {index} bounds")
        pictures = {}
        digests = {}
        for state in STATES:
            path = directory / f"material-carousel-pagination-{name}-{state}.png"
            with Image.open(path) as image:
                require(image.format == "PNG" and image.width == width * 2, f"{path.name} PNG size")
                pictures[state] = image.convert("RGB")
            digests[state] = sha256(path.read_bytes()).hexdigest()
        require(len({image.size for image in pictures.values()}) == 1, f"{name} image sizes differ")
        canvas_x, canvas_y, _, _ = item["canvas"]

        def sample(state, probe):
            x, y = probe
            pixels = pictures[state]
            px, py = floor((canvas_x + x) * 2), floor((canvas_y + y) * 2)
            require(0 <= px < pixels.width and 0 <= py < pixels.height, f"{name} {state} probe outside")
            return list(pixels.getpixel((px, py)))

        def inspect(state, dot_index, reported):
            rect = item["dots"][dot_index]
            x, y = center(rect)
            actual = {"bounds": rect, "center": sample(state, (x, y)),
                      "outline": sample(state, (x + 3, y)), "surface": sample(state, (x + 12, y)),
                      "focus_probes": [{"point": [x, rect[1] + dy],
                                        "rgb": sample(state, (x, rect[1] + dy))} for dy in range(1, 9)]}
            require(actual == reported, f"{name} original raster differs from report: {state} dot {dot_index}")
            return actual

        start, other = [inspect("initial", index, record)
                        for index, record in zip((0, 11), item["initial"], strict=True)]
        prior, landed = [inspect("landed", index, record)
                         for index, record in zip((0, 11), item["landed"], strict=True)]
        require(start["center"] != start["surface"] and other["center"] == other["surface"]
                and other["outline"] != other["surface"] and prior["center"] == prior["surface"]
                and landed["center"] == start["center"], f"{name} fill, outline or direct jump")
        last_x, last_y = center(item["dots"][11])
        hover, press = (sample(state, (last_x + 12, last_y)) for state in ("hover", "press"))
        require(hover == item["hover"] and press == item["press"]
                and other["surface"] != hover != press, f"{name} hover/press state layers")
        focus = inspect("focus", 1, item["focus"])
        require(any(probe["rgb"] == landed["center"] for probe in focus["focus_probes"]),
                f"{name} opaque primary keyboard focus")
        group, disabled, focused = item["ax"]
        for node, role, label in ((group, "group", "選擇輪播項目"),
                                  (disabled, "button", "沙丘，第 4 張，共 12 張"),
                                  (focused, "button", "湖畔，第 5 張，共 12 張")):
            require(node["ignored"] is False and node["role"]["value"] == role
                    and node["name"]["value"] == label, f"{name} named Chrome AX {role}")
        require(property_value(disabled, "disabled") is True and property_value(focused, "focused") is True,
                f"{name} disabled and focused Chrome AX state")
        profiles[name] = {"rows": 12 // per_row, "dot_bounds": item["dots"], "primary": landed["center"],
                          "hover": hover, "press": press, "png_sha256": digests}
    return {"status": "PASS", "browser": report["browser"], "profiles": profiles}

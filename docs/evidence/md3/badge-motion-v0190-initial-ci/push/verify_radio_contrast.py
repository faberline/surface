"""Read original Radio PNGs and check the browser's color receipts."""

import json
import math
from pathlib import Path

from PIL import Image
from evidence_common import digest, require

REPORT = "browser-material-radio-forced.json"
NORMAL = "material-radio-contrast-normal.png"
FORCED = "material-radio-contrast-forced.png"


def box(value):
    require(isinstance(value, list) and len(value) == 4 and all(
        type(n) in (int, float) and math.isfinite(n) for n in value
    ) and min(value[2:]) > 0, "invalid Radio bounds")
    return value


def pixel(image, canvas, rect, from_top=None):
    x, y, width, height = box(rect)
    scale = image.width / canvas[2]
    col = math.floor((canvas[0] + x + width / 2) * scale)
    row = math.floor((canvas[1] + y + (height / 2 if from_top is None else from_top)) * scale)
    return list(image.getpixel((col, row)))


def count_ink(image, canvas, rect, color):
    x, y, width, height = box(rect)
    scale = image.width / canvas[2]
    edges = [(canvas[0] + x), (canvas[1] + y),
             (canvas[0] + x + width), (canvas[1] + y + height)]
    crop = [math.floor(edge * scale + .5) for edge in edges]
    require(0 <= crop[0] < crop[2] <= image.width and 0 <= crop[1] < crop[3] <= image.height,
            "the original Radio label crop escapes the PNG")
    return sum(pixel == tuple(color) for pixel in image.crop(crop).getdata())


def ax_property(node, key):
    return next((prop["value"]["value"] for prop in node["properties"] if prop["name"] == key), None)


def read_image(path):
    with Image.open(path) as original:
        require(original.format == "PNG", f"not an original PNG: {path.name}")
        return original.convert("RGB")


def verify_radio(artifacts, browser):
    artifacts = Path(artifacts)
    report_path = artifacts / REPORT
    report = json.loads(report_path.read_text())
    require(report["browser"] == browser and report["passed"] is True
            and report["errors"] == [], "the Radio Browser report failed")
    journey = report["forced_colors"]
    normal, forced, selected = (journey[key] for key in ("normal", "forced", "input"))
    require(normal["capture"] == NORMAL and forced["capture"] == FORCED,
            "Radio screenshot names differ")
    normal_canvas, forced_canvas = box(normal["canvas"]), box(forced["canvas"])
    require(normal_canvas == forced_canvas and normal_canvas[2:] == [960, 800],
            "live Forced Colors changed Radio viewport geometry")
    require(normal["geometry"]["row"] == forced["unchecked_geometry"]["row"],
            "live Forced Colors changed the first checked target")
    normal_image = read_image(artifacts / NORMAL)
    forced_image = read_image(artifacts / FORCED)
    require(pixel(normal_image, normal_canvas, normal["geometry"]["dot"])
            == normal["dot"] == normal["state"]["palette"]["primary"][:3],
            "the original normal Radio PNG does not paint Primary")
    checks = {
        "ring_rgb": (forced["geometry"]["ring"], 1.),
        "dot_rgb": (forced["geometry"]["dot"], None),
        "focus_rgb": (forced["geometry"]["focus_ring"], 1.5),
        "unchecked_ring": (forced["unchecked_geometry"]["ring"], 1.),
        "disabled_rgb": (forced["disabled_geometry"]["ring"], 1.),
    }
    for name, (rect, offset) in checks.items():
        require(pixel(forced_image, forced_canvas, rect, offset) == forced[name],
                f"the original forced Radio PNG differs at {name}")
    count = count_ink(forced_image, forced_canvas, forced["disabled_geometry"]["label"], forced["disabled_rgb"])
    require(count == forced["disabled_label_pixels"] and count > 0,
            "the original disabled label does not paint its reported ink")
    colors = forced["preference"]["system_colors"]
    css = forced["css_witness"]
    require(forced["preference"]["mode"] == "forced" and journey["restored_mode"] == "normal"
            and css["selected_item"] == colors["selected_item"]
            and css["disabled_text"]["rgba"] == colors["disabled_text"],
            "the browser system roles or live restoration differ")
    if colors["selected_item"] is not None:
        pair = colors["selected_item"]
        require(forced["ring_rgb"] == pair["background"][:3]
                and forced["dot_rgb"] == pair["foreground"][:3], "the selected indicator differs from its host pair")
    if colors["disabled_text"] is not None:
        require(forced["disabled_rgb"] == colors["disabled_text"][:3], "GrayText sample differs")
    accessibility = forced["accessibility"]
    nodes = accessibility["nodes"]
    require(selected["accessibility"] == accessibility
            and selected["selected"] == selected["focus"] == "radio-demo-monthly"
            and selected["requests"] == 1 and len(nodes) == 4,
            "the controlled keyboard selection receipt differs")
    require(ax_property(nodes[1], "disabled") is True
            and ax_property(nodes[2], "checked") == "false"
            and ax_property(nodes[3], "checked") == "true"
            and ax_property(nodes[3], "focused") is True, "Chrome Radio focus or checked state differs")
    return {"report_sha256": digest(report_path),
            "screenshots": {name: digest(artifacts / name) for name in (NORMAL, FORCED)},
            "paint": {name: forced[name] for name in checks}, "disabled_label_pixels": count,
            "selected_item": colors["selected_item"], "disabled_text": colors["disabled_text"],
            "selection": selected["selected"], "mode_after_reset": journey["restored_mode"]}

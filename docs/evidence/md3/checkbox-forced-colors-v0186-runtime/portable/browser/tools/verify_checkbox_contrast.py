"""Independently read original q86 Checkbox normal and forced-colors PNGs."""
import json
import math
from pathlib import Path

from PIL import Image
from evidence_common import digest, require

REPORT = "browser-material-checkbox-forced.json"
NORMAL = "material-checkbox-contrast-normal.png"
FORCED = "material-checkbox-forced.png"
IDS = ["checkbox-demo-all", "checkbox-demo-notes", "checkbox-demo-attachments",
       "checkbox-demo-locked", "checkbox-demo-consent"]
NAMES = ["同步全部", "筆記", "附件", "已鎖定的專案", "允許在行動網路上同步大型附件"]


def rect(value, label):
    require(isinstance(value, list) and len(value) == 4 and all(
        type(n) in (int, float) and math.isfinite(n) for n in value
    ) and value[2] > 0 and value[3] > 0, f"invalid {label} bounds")
    return value


def image(path):
    with Image.open(path) as raw:
        require(raw.format == "PNG", f"not an original PNG: {path.name}")
        result = raw.convert("RGB")
        result.load()
        return result


def crop(im, canvas, bounds):
    x, y, w, h = rect(bounds, "Checkbox")
    scale = im.width / canvas[2]
    coords = [math.floor(v * scale + .5) for v in
              (canvas[0] + x, canvas[1] + y, canvas[0] + x + w, canvas[1] + y + h)]
    require(0 <= coords[0] < coords[2] <= im.width and 0 <= coords[1] < coords[3] <= im.height,
            "Checkbox bounds escape the original screenshot")
    return im.crop(coords)


def pixel(im, canvas, bounds, from_top):
    x, y, w, h = rect(bounds, "Checkbox pixel")
    scale = im.width / canvas[2]
    return list(im.getpixel((math.floor((canvas[0] + x + w / 2) * scale),
                             math.floor((canvas[1] + y + from_top) * scale))))


def rgb(value, label):
    require(isinstance(value, list) and len(value) in (3, 4)
            and all(type(n) is int and 0 <= n <= 255 for n in value), f"invalid {label}")
    return value[:3]


def ax_property(node, key):
    return next((p["value"]["value"] for p in node["properties"] if p["name"] == key), None)


def verify_checkbox(artifacts, browser):
    artifacts = Path(artifacts)
    report_path = artifacts / REPORT
    report = json.loads(report_path.read_text())
    require(report["browser"] == browser and report["passed"] is True and report["errors"] == [],
            "Checkbox forced-colors report failed")
    proof = report["forced_colors"]
    normal, forced = proof["normal"], proof["forced"]
    require(normal["capture"] == NORMAL and forced["capture"] == FORCED,
            "Checkbox capture names differ")
    nc, fc = rect(normal["canvas"], "normal canvas"), rect(forced["canvas"], "forced canvas")
    require(nc == fc and nc[2:] == [960, 800], "forced colors changed the Checkbox canvas")
    require(proof["restored_mode"] == "normal" and normal["mode"] == "normal"
            and forced["preference"]["mode"] == "forced", "contrast mode did not restore")
    ni, fi = image(artifacts / NORMAL), image(artifacts / FORCED)
    require(pixel(ni, nc, normal["geometry"]["art"], 1.) == normal["fill"],
            "normal Checkbox face is not Primary")
    normal_pixels = sum(p == tuple(normal["fill"]) for p in crop(ni, nc, normal["geometry"]["art"]).getdata())
    require(normal_pixels == normal["fill_pixels"] and normal_pixels > 100,
            "original normal PNG does not reproduce Primary face pixels")

    colors = forced["preference"]["system_colors"]
    pair = colors["selected_item"]
    if isinstance(pair, dict):
        bg, fg = rgb(pair["background"], "SelectedItem"), rgb(pair["foreground"], "SelectedItemText")
        fallback = False
    else:
        bg = rgb(forced["preference"]["theme"]["primary"], "Primary fallback")
        fg = rgb(forced["preference"]["theme"]["on_primary"], "On Primary fallback")
        fallback = True
    paint = forced["paint"]
    require(paint["selected_background"] == bg and paint["selected_foreground"] == fg,
            "selected item role or fallback differs")
    mark_reads = {}
    for key, identifier in (("checked", IDS[1]), ("mixed", IDS[0])):
        entry = next(x for x in forced["marks"] if x["id"] == identifier)
        box = crop(fi, fc, forced["geometry"][key]["art"])
        face = sum(px == tuple(bg) for px in box.getdata())
        mark = sum(px == tuple(fg) for px in box.getdata())
        require(face == entry["face_pixels"] and mark == entry["mark_pixels"] and face > 100 and mark > 4,
                f"original PNG does not reproduce {key} face and mark")
        mark_reads[key] = {"face_pixels": face, "mark_pixels": mark}

    samples = {
        "disabled_outline": ("disabled", "disabled_outline", 1.),
        "focus_ring": ("checked", "focus_ring", 1.5),
        "error_outline": ("error", "error_outline", 1.),
        "unchecked_outline": ("unchecked", "unchecked_outline", 1.),
    }
    outline_pixels = {}
    for key, (geom, color, offset) in samples.items():
        bounds = (forced["geometry"][geom]["ring"] if key == "focus_ring"
                  else forced["geometry"][geom]["art"])
        require(pixel(fi, fc, bounds, offset) == paint[color],
                f"original forced PNG differs at {key}")
        count = sum(px == tuple(paint[color]) for px in crop(fi, fc, bounds).getdata())
        require(count > 0, f"original forced PNG has no {key} pixels")
        outline_pixels[key] = count
    disabled = colors["disabled_text"]
    if isinstance(disabled, list):
        require(paint["disabled_outline"] == rgb(disabled, "GrayText"), "GrayText fallback differs")
    else:
        require(paint["disabled_outline"] != rgb(forced["preference"]["theme"]["surface"], "Canvas"),
                "disabled fallback is not visible")
    disabled_ink = sum(px == tuple(paint["disabled_outline"])
                       for px in crop(fi, fc, forced["geometry"]["disabled"]["label"]).getdata())
    require(disabled_ink == paint["disabled_label_pixels"] and disabled_ink > 0,
            "disabled label ink differs from original PNG")

    css = forced["css_witness"]
    require(css["selected_item"] == pair and css["disabled_text"]["rgba"] == disabled,
            "CSS system-color witness differs from the reported preference")
    nodes = forced["nodes"]
    expected = ["mixed", "true", "false", "mixed", "false"]
    require(len(nodes) == 5, "wrong Checkbox AX node count")
    for i, (node, name) in enumerate(zip(nodes, NAMES)):
        require(node["role"]["value"] == "checkbox" and node["name"]["value"] == name,
                f"wrong accessible checkbox name or role: {IDS[i]}")
        require(ax_property(node, "checked") == expected[i], f"wrong checked/mixed AX state: {IDS[i]}")
        disabled = ax_property(node, "disabled") is True
        require(disabled == (i == 3), f"wrong disabled AX state: {IDS[i]}")
    require(ax_property(nodes[1], "focused") is True, "checked Checkbox did not retain focus")
    error = forced["error_description"]
    require(error["dom"]["invalid"] == "true" and error["chrome_invalid"] is True
            and error["chrome_description"] == "請勾選後再繼續。", "error description semantics differ")
    return {"report_sha256": digest(report_path),
            "screenshots": {name: digest(artifacts / name) for name in (NORMAL, FORCED)},
            "normal_primary_pixels": normal_pixels, "selected_item": pair,
            "selected_item_fallback_used": fallback, "selected_marks": mark_reads,
            "disabled_outline": paint["disabled_outline"], "disabled_label_pixels": disabled_ink,
            "outline_pixels": outline_pixels, "focus_ring": paint["focus_ring"],
            "error_outline": paint["error_outline"], "unchecked_outline": paint["unchecked_outline"],
            "accessibility_nodes": len(nodes),
            "restored_mode": proof["restored_mode"]}

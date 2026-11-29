"""Check the original Tab badge report and original Chrome WebGPU PNGs."""
import json
from math import floor
from pathlib import Path

from PIL import Image

from evidence_common import digest, require

REPORT = "browser-material-tabs-badges.json"
ACTIVITY = "tabs-demo-activity"
ALL = "tabs-demo-all"


def read_png(artifacts, proof, filename, dimensions, owner, name, viewport):
    require(proof["owner"] == owner and proof["accessible_name"] == name,
            "the localized badge name or tab owner differs")
    require(proof["screenshot"] == filename, "unexpected screenshot path")
    x, y, width, height = proof["badge"]
    cx, cy, cw, ch = proof["cell"]
    require(x + 0.75 >= cx and y + 0.75 >= cy and x + width <= cx + cw + 0.75
            and y + height <= cy + ch + 0.75 and width > 0 and height > 0,
            "the badge must fit its tab target")
    sample_x, sample_y = proof["sample"]
    require(x <= sample_x < x + width and y <= sample_y < y + height,
            "the sample must come from inside the badge")
    canvas = proof["canvas"]
    require(canvas[2:] == list(viewport), "the report has the wrong canvas dimensions")
    image_path = artifacts / filename
    with Image.open(image_path) as png:
        require(png.format == "PNG" and png.size == dimensions, "bad original PNG dimensions")
        point = (floor((canvas[0] + sample_x) * 2), floor((canvas[1] + sample_y) * 2))
        paint = list(png.convert("RGB").getpixel(point))
    require(paint == proof["paint"] == proof["expected"], "original badge color differs")
    return {"sha256": digest(image_path), "paint": paint, "device_pixel": list(point)}


def verify_tab_badges(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = json.loads(path.read_text())
    require(report["steps"] == ["M401", "M402"] and report["browser"] == browser
            and report["errors"] == [], "unexpected Tab badge report schema")
    light = report["light"]
    compact = report["compact"]
    require(light["selection_requests"] == compact["selection_requests"] == 1
            and light["cleared"] == ACTIVITY and compact["cleared"] == ALL and compact["content_activations"] == 1,
            "a notification should clear on exactly one accepted selection")
    require(compact["width"] == 320 and compact["text_scale"] == 2 and compact["rtl"] is True,
            "the compact profile did not use 320 dp dark RTL and larger text")
    require(all(abs(width - 6) <= 0.75 for width in light["dot"]["badge"][2:]),
            "the notification dot should be 6 dp in both axes")
    for proof, rtl in ((light["count"], False), (compact["count"], True)):
        bx, _, bw, _ = proof["badge"]
        lx, _, lw, _ = proof["label"]
        gap = lx - (bx + bw) if rtl else bx - (lx + lw)
        require(abs(gap - 4) <= 1, f"inline label gap differs: {gap}")
    checks = (
        (light["dot"], "material-tabs-badge-dot-light.png", (1920, 1688),
         ACTIVITY, "最新活動，有更新", (960, 800)),
        (light["count"], "material-tabs-badge-count-light.png", (1920, 1688),
         ALL, "全部，7 則新訊息", (960, 800)),
        (compact["count"], "material-tabs-badge-count-dark-rtl-200.png", (640, 1688),
         ALL, "全部，7 則新訊息", (320, 800)),
    )
    images = {entry[1]: read_png(artifacts, *entry) for entry in checks}
    return {"report_sha256": digest(path), "images": images,
            "keyboard_cleared": ACTIVITY, "pointer_cleared": ALL}

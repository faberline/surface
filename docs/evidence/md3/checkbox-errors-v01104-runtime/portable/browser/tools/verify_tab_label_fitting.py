"""Read back measured label geometry and original WebGPU text pixels."""
import math
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require

REPORT = "browser-material-tab-label-fitting.json"
IDS = (
    "tabs-demo-overview", "tabs-demo-lock", "tabs-demo-activity", "tabs-demo-people",
    "tabs-demo-history", "tabs-demo-all", "tabs-demo-private", "tabs-demo-unread",
    "tabs-demo-mentions", "tabs-demo-archived",
)


def rect(values):
    require(isinstance(values, list) and len(values) == 4
            and all(type(value) in (int, float) and math.isfinite(value) for value in values),
            "missing or invalid Tab geometry")
    return values


def verify_tab_label_fitting(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M415", "M416"]
            and report["errors"] == [], "adaptive Tab Browser receipt differs")
    frames = {}
    for key, width, height, name, selected in (
        ("wide", 960, 800, "fitting-wide-light-200", IDS[0]),
        ("compact", 320, 960, "fitting-compact-dark-rtl-200", IDS[4]),
    ):
        rows = report[key]
        require(tuple(row["id"] for row in rows) == IDS, "missing, repeated, or reordered Tab labels")
        bounds = {}
        for row in rows:
            left, top, tab_width, tab_height = rect(row["tab"])
            x, y, label_width, label_height = rect(row["label"])
            require(tab_width >= 48 and tab_height >= 48 and label_width > 0
                    and 0 < label_height <= 81
                    and x >= left - 1 and y >= top - 1
                    and x + label_width <= left + tab_width + 1
                    and y + label_height <= top + tab_height + 1,
                    f"Tab {row['id']} has an undersized target or a label outside its own cell")
            bounds[row["id"]] = row["label"]
        frame = report[f"{key}_picture"]
        original = artifacts / f"material-tabs-{name}.png"
        require(frame["file"] == original.name and frame["id"] == selected
                and rect(frame["label"])[2:] == bounds[selected][2:]
                and rect(frame["canvas"])[2:] == [width, height] and frame["dpr"] == 2,
                "selected Tab screenshot geometry differs")
        x, y, w, h = rect(frame["label"])
        left, top = rect(frame["canvas"])[:2]
        edges = [(left + x) * 2, (top + y) * 2, (left + x + w) * 2, (top + y + h) * 2]
        box = tuple(math.floor(edge + .5) for edge in edges)
        with Image.open(original) as image:
            require(image.format == "PNG" and image.size == (width * 2, (height + 44) * 2),
                    "original PNG viewport differs")
            require(0 <= box[0] < box[2] <= image.width and 0 <= box[1] < box[3] <= image.height,
                    "Tab text probe is outside the original PNG")
            pixels = sum(pixel == tuple(frame["color"])
                         for pixel in image.crop(box).convert("RGB").getdata())
        require(pixels == frame["pixels"] and pixels > 50, "original Tab label pixels differ")
        frames[key] = {"sha256": digest(original), "selected": selected,
                       "selected_pixels": pixels, "max_label_height": max(r[3] for r in bounds.values())}
    return {"report_sha256": digest(path), "frames": frames}

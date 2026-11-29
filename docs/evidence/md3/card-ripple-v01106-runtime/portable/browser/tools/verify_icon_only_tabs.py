"""Verify icon and indicator paint directly from the original Chrome PNGs."""
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require
from verify_tab_system_colors import count_color, point

REPORT = "browser-material-tab-icon-only.json"


def verify_icon_only_tabs(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M411", "M412"]
            and report["errors"] == [[], []], "icon-only Tabs browser report differs")
    frames = {}
    for key, width, height, label in (
        ("fixed", 960, 800, "icon-only-fixed-light"),
        ("scroll", 320, 960, "icon-only-scroll-dark-rtl-200"),
    ):
        item = report[key]
        name = f"material-tabs-{label}.png"
        require(item["file"] == name and item["canvas"][2:] == [width, height],
                f"{key} canvas differs")
        require(item["viewport"] == [width, height + 44] and item["dpr"] == 2,
                f"{key} viewport or device scale differs")
        require(item["icon"][2:] == [24, 24], f"{key} icon geometry differs")
        image_path = artifacts / name
        with Image.open(image_path) as raw:
            require(raw.format == "PNG"
                    and raw.size == (width * 2, (height + 44) * 2),
                    f"{key} original PNG geometry differs")
            image = raw.convert("RGB")
        canvas, scale = item["canvas"], item["dpr"]
        pixels = count_color(image, canvas, scale, item["icon"], item["primary"])
        require(pixels == item["icon_pixels"] and pixels > 20,
                f"{key} original icon pixels differ")
        require(point(image, canvas, scale, item["indicator"]) == item["primary"],
                f"{key} original selected indicator pixel differs")
        require(point(image, canvas, scale, item["focus"]) == item["focus_ink"],
                f"{key} original keyboard focus pixel differs")
        frames[key] = {"sha256": digest(image_path), "icon_pixels": pixels,
                       "primary": item["primary"]}
    return {"report_sha256": digest(path), "frames": frames}

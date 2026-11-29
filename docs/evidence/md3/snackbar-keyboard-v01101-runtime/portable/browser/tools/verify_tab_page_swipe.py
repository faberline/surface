"""Read the three original Tab page swipe PNGs at the reported paint probes."""

from math import floor
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require

REPORT = "browser-material-tab-page-swipe.json"


def frame(artifacts, info, name, canvas_size, roles):
    screenshot = f"material-tab-page-swipe-{name}.png"
    require(info["screenshot"] == screenshot, "unexpected original PNG path")
    require(info["canvas"][2:] == list(canvas_size) and info["roles"] == roles,
            "Tab page viewport or roles differ")
    canvas_x, canvas_y, _, _ = info["canvas"]
    x, y, width, height = info["bounds"]
    points = [[x + width * fraction, y + height - 15] for fraction in (0.15, 0.85)]
    require(all(abs(supplied - expected) < 0.001
                for p, q in zip(info["points"], points)
                for supplied, expected in zip(p, q)), "paint sample geometry differs")
    path = artifacts / screenshot
    with Image.open(path) as png:
        require(png.format == "PNG" and png.width == canvas_size[0] * 2,
                "original PNG dimensions differ")
        image = png.convert("RGB")
        pixels = [list(image.getpixel((floor((canvas_x + px) * 2),
                                       floor((canvas_y + py) * 2)))) for px, py in points]
    require(pixels == info["samples"] and
            all(abs(actual - expected) <= 2 for p, q in zip(pixels, info["expected"])
                for actual, expected in zip(p, q)), "original Tab page paint does not match")
    return {"sha256": digest(path), "pixels": pixels, "roles": roles}


def verify_tab_page_swipe(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M403", "M404"]
            and report["errors"] == [[], []], "Tab page swipe identity or errors differ")
    primary, secondary = report["primary"], report["secondary"]
    require(primary["cancelled"] is True and primary["end_limit"] is True,
            "primary cancel or end limit differs")
    pan = primary["vertical_pan"]
    require(pan["start_y"] - pan["end_y"] > 30,
            "trusted vertical pan did not move the page area")
    require(secondary["selection"] == ["tabs-demo-overview", "tabs-demo-all"]
            and secondary["keyboard_action"] is True, "secondary selection or action differs")
    proof = {
        "preview": frame(artifacts, primary["preview"], "light-preview", (960, 800),
                         ["primary_container", "tertiary_container"]),
        "arrived": frame(artifacts, primary["arrived"], "light-arrived", (960, 800),
                         ["tertiary_container", "tertiary_container"]),
        "compact": frame(artifacts, secondary["arrived"], "dark-rtl-200-arrived", (320, 960),
                         ["primary_container", "primary_container"]),
    }
    require(proof["preview"]["pixels"][0] != proof["preview"]["pixels"][1]
            and proof["preview"]["pixels"][1] == proof["arrived"]["pixels"][0],
            "the original pixels did not change from preview to the accepted panel")
    return {"report_sha256": digest(path), "frames": proof}

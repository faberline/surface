"""Read the observed App bar badge, label and action artwork from the PNGs."""
from math import ceil, floor
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require

REPORT = "browser-material-app-bar-badges.json"


def scan(image, rect, rgb, scale):
    x, y, width, height = rect
    left = max(0, ceil(x * scale))
    top = max(0, ceil(y * scale))
    right = min(image.width, floor((x + width) * scale))
    bottom = min(image.height, floor((y + height) * scale))
    require(left < right and top < bottom, "App bar paint sample is empty")
    count = 0
    min_x, min_y, max_x, max_y = right, bottom, 0, 0
    for py in range(top, bottom):
        for px in range(left, right):
            actual = image.getpixel((px, py))
            if sum(abs(a - b) for a, b in zip(actual, rgb, strict=True)) > 8:
                continue
            count += 1
            min_x, min_y = min(min_x, px), min(min_y, py)
            max_x, max_y = max(max_x, px + 1), max(max_y, py + 1)
    extent = [min_x / scale, min_y / scale,
              (max_x - min_x) / scale, (max_y - min_y) / scale] if count else None
    return count, extent


def verify_app_bar_badges(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M415", "M416"]
            and report["errors"] == [[], []], "App bar badge Browser report differs")
    captures = {}
    for key, profile, width, height in (
        ("wide", "light", 960, 800), ("compact", "dark-rtl-200", 320, 960),
    ):
        item = report[key]
        scale = item["dpr"]
        require(item["viewport"] == [width, height + 44] and scale == 2
                and item["rtl"] is (key == "compact"), f"{key} profile differs")
        names = [f"material-app-bar-badges-{profile}-{suffix}.png"
                 for suffix in ("pending", "dot", "cleared")]
        require(item["files"] == names, f"{key} original files differ")
        frames = []
        for name in names:
            with Image.open(artifacts / name) as raw:
                require(raw.format == "PNG" and raw.size == (width * 2, (height + 44) * 2),
                        f"{name} original image format or size differs")
                frames.append(raw.convert("RGB"))
        pending, dot, cleared = frames
        fills, count_area = scan(pending, item["count_area"], item["fill"], scale)
        ink, _ = scan(pending, item["count_text"], item["ink"], scale)
        dot_pixels, dot_box = scan(dot, item["bar"], item["fill"], scale)
        empty, _ = scan(cleared, item["bar"], item["fill"], scale)
        before, _ = scan(pending, item["icon"], item["icon_color"], scale)
        after, _ = scan(cleared, item["icon"], item["icon_color"], scale)
        require(fills == item["count_fill_pixels"] and count_area == item["count"]
                and ink == item["count_ink_pixels"] and fills > 48 and ink > 12,
                f"{key} capped count paint differs")
        require(dot_box == item["dot"] and dot_pixels > 4 and empty == 0
                and all(abs(side - 6) <= 1 for side in dot_box[2:]),
                f"{key} dot or cleared paint differs")
        require(before == item["before_icon_pixels"] and after == item["after_icon_pixels"]
                and after > 20 and before * 5 >= after * 4,
                f"{key} count obscures the owner artwork")
        require("1,234" in item["inbox_name"] and "1,234" not in item["cleared_name"],
                f"{key} owner status receipt differs")
        captures[key] = {"originals": {name: digest(artifacts / name) for name in names},
                         "count_ink_pixels": ink, "dot_px": dot_pixels,
                         "action_icon_pixels": [before, after]}
    return {"report_sha256": digest(path), "frames": captures}

"""Read back Snackbar keyboard receipts and original inline-feedback pixels."""
import math
from pathlib import Path

from PIL import Image, ImageChops

from evidence_common import data, digest, require

REPORT = "material-snackbar-keyboard-feedback.json"
IMAGES = (
    "material-snackbar-shortcut-action.png",
    "material-snackbar-inline-before.png",
    "material-snackbar-inline-after.png",
)


def measured_box(canvas, rect, scale, image):
    x, y, width, height = rect
    left, top = canvas[:2]
    edges = ((left + x) * scale, (top + y) * scale,
             (left + x + width) * scale, (top + y + height) * scale)
    require(all(math.isfinite(edge) for edge in edges), "invalid inline bounds")
    rounded = tuple(math.floor(edge + .5) for edge in edges)
    x1, y1, x2, y2 = rounded
    require(0 <= x1 < x2 <= image.width and 0 <= y1 < y2 <= image.height,
            "inline feedback missing from original PNG viewport")
    return rounded


def verify_snackbar_keyboard(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M417", "M418"]
            and report["errors"] == [], "Snackbar keyboard report identity differs")
    require(report["first"] != report["second"]
            and all(report[k] is True for k in ("outside_escape_kept_open", "action_escape", "close_escape"))
            and report["focus_restored"] == "snackbar-show-undo",
            "Snackbar keyboard input or focus receipt differs")
    require(report["passive_message"] == report["inline_after_expiry"] == "變更已儲存",
            "passive text and retained local feedback differ")
    state = report["state"]
    require(state["visible"] is None and state["presented_id"] is None
            and state["dismissed"] == 2 and state["expired"] == 1 and state["acted"] == 0,
            "Snackbar queue after explicit dismissal and expiry differs")
    canvas, scale = report["canvas"], report["dpr"]
    # The 804px page includes the 44px Gallery toolbar above the canvas.
    require(canvas == [0, 44, 960, 760] and scale == 2, "Snackbar profile differs")
    viewport_pixels = (round((canvas[0] + canvas[2]) * scale),
                       round((canvas[1] + canvas[3]) * scale))
    images = []
    for name in IMAGES:
        with Image.open(artifacts / name) as raw:
            require(raw.format == "PNG" and raw.size == viewport_pixels, "original Snackbar PNG size differs")
            images.append(raw.convert("RGB"))
    bounds = measured_box(canvas, report["inline_after_bounds"], scale, images[2])
    require(bounds == measured_box(canvas, report["inline_before_bounds"], scale, images[1]),
            "inline feedback moved when the Snackbar expired")
    after = images[2].crop(bounds)
    # After expiry the row has no overlap. Derive the text bounds from its ink.
    colors = after.getcolors(maxcolors=256)
    require(colors is not None and len(colors) >= 16, "inline feedback ink is missing")
    count, background = max(colors)
    require(count > sum(count for count, _ in colors) * .8, "inline background is not uniform")
    ink = ImageChops.difference(after, Image.new("RGB", after.size, background)).getbbox()
    require(ink is not None, "no inline text bounding box")
    left, top, right, bottom = ink
    require(right - left >= 48 and 8 <= bottom - top < after.height and right < after.width,
            "inline ink does not occupy a text-shaped region")
    origin_x, origin_y = bounds[:2]
    comparable = (origin_x + left, origin_y + top, origin_x + right, origin_y + bottom)
    require(images[1].crop(comparable).tobytes() == images[2].crop(comparable).tobytes(),
            "inline text pixels changed or were obscured before Snackbar expiry")
    return {"report_sha256": digest(path), "originals": {name:digest(artifacts / name) for name in IMAGES},
            "viewport_pixels": list(viewport_pixels), "inline_ink_box": list(comparable),
            "same_inline_text_pixels": True}

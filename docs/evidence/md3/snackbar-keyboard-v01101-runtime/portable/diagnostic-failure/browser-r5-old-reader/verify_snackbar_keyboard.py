"""Read back Snackbar keyboard receipts and original inline-feedback pixels."""
import math
from pathlib import Path

from PIL import Image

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
    require(canvas[2:] == [960, 804] and scale == 2, "Snackbar profile differs")
    images = []
    for name in IMAGES:
        with Image.open(artifacts / name) as raw:
            require(raw.format == "PNG" and raw.size == (1920, 1696), "original Snackbar PNG size differs")
            images.append(raw.convert("RGB"))
    crops = []
    for image, key in zip(images[1:], ("inline_before_bounds", "inline_after_bounds"), strict=True):
        crops.append(image.crop(measured_box(canvas, report[key], scale, image)))
    before, after = crops
    require(before.size == after.size and before.tobytes() == after.tobytes(),
            "inline feedback paint changed when the Snackbar expired")
    require(len(after.getcolors(maxcolors=2) or ()) != 1,
            "the screenshot shows a uniform inline feedback region")
    return {"report_sha256": digest(path), "originals": {name:digest(artifacts / name) for name in IMAGES},
            "inline_size": list(after.size), "same_inline_pixels": True}

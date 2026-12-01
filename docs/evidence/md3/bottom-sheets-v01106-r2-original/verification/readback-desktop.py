#!/usr/bin/env python3
"""Read the saved M462/M463 desktop Bottom Sheets report and PNG pixels.

This checks saved files only. Reported clicks, keyboard actions, focus, and
layout are records from the original Browser run; Pillow does not repeat them.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path

REPORT = "browser-material-bottom-sheet-desktop.json"
CANVAS_ORIGIN = (0, 44)
SCALE = 2
PAGE_PIXELS = (2560, 2048)  # 1280x1024 page at device scale 2.
GAP = [635, 968, 10, 8]  # Canvas-local dp; interior crop is 6x4 dp.
OPEN_CAPTURE = "material-bottom-sheet-desktop-modal-gap-scrim.png"
CLOSED_CAPTURE = "material-bottom-sheet-desktop-modal-gap-closed.png"
BASE_CAPTURE = "material-bottom-sheet-desktop-modal-gap-before.png"
PNG_NAMES = (
    "material-bottom-sheet-desktop-standard-partial.png",
    "material-bottom-sheet-desktop-standard-expanded.png",
    "material-bottom-sheet-desktop-modal-expanded.png",
    BASE_CAPTURE,
    OPEN_CAPTURE,
    CLOSED_CAPTURE,
)


def need(condition, message):
    if not condition:
        raise ValueError(message)


def file_digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_json(path):
    need(path.is_file() and not path.is_symlink(), "missing or linked report: " + str(path))
    return json.loads(path.read_text())


def bounds(value, label):
    need(
        isinstance(value, list)
        and len(value) == 4
        and all(type(number) in (int, float) and math.isfinite(number) for number in value),
        "invalid bounds: " + label,
    )
    need(value[2] > 0 and value[3] > 0, "empty bounds: " + label)
    return value


def corners(value, label):
    need(isinstance(value, dict), "missing detached corners: " + label)
    names = ("top_left", "top_right", "bottom_left", "bottom_right")
    for name in names:
        radius = value.get(name)
        need(type(radius) in (int, float) and math.isfinite(radius) and radius > 0,
             f"{label} corner {name} is not rounded")


def open_png(root, name):
    try:
        from PIL import Image
    except ImportError as error:
        raise RuntimeError("Pillow is required to read the saved PNG captures") from error
    path = root / name
    need(path.is_file() and not path.is_symlink(), "missing original PNG: " + str(path))
    with Image.open(path) as image:
        need(image.format == "PNG", "capture is not PNG: " + name)
        need(image.mode in ("RGB", "RGBA"), "unexpected PNG mode: " + name)
        need(image.size == PAGE_PIXELS, "desktop page dimensions differ: " + name)
        pixels = image.convert("RGB")
    return pixels, file_digest(path)


def crop(pixels, rect):
    x, y, width, height = rect
    left = math.ceil((CANVAS_ORIGIN[0] + x + 2) * SCALE)
    top = math.ceil((CANVAS_ORIGIN[1] + y + 2) * SCALE)
    right = math.floor((CANVAS_ORIGIN[0] + x + width - 2) * SCALE)
    bottom = math.floor((CANVAS_ORIGIN[1] + y + height - 2) * SCALE)
    need(0 <= left < right <= pixels.width, "gap crop is outside the PNG width")
    need(0 <= top < bottom <= pixels.height, "gap crop is outside the PNG height")
    return pixels.crop((left, top, right, bottom))


def rgb_differences(before, after):
    need(before.size == after.size, "paired gap crop dimensions differ")
    pairs = list(zip(before.getdata(), after.getdata()))
    need(bool(pairs), "gap crop is empty")
    darkened = sum(any(a > b for a, b in zip(old, new)) for old, new in pairs)
    brightened = sum(any(a < b for a, b in zip(old, new)) for old, new in pairs)
    strictly_darker = all(all(new < old for old, new in zip(old, new)) for old, new in pairs)
    return {"pixels": len(pairs), "darkened_pixels": darkened,
            "brightened_pixels": brightened, "all_channels_darkened": strictly_darker}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, help="folder with the original report and PNGs")
    args = parser.parse_args()
    root = args.artifacts.resolve(strict=True)
    report_path = root / REPORT
    report = read_json(report_path)

    need(report.get("steps") == ["M462", "M463"], "desktop step order differs")
    need(isinstance(report.get("browser"), str) and report["browser"].startswith("Chrome/"),
         "recorded browser identity differs")
    errors = report.get("errors")
    need(isinstance(errors, list) and len(errors) == 2 and all(not row for row in errors),
         "recorded browser errors or tab count differ")

    standard = report.get("standard_light")
    need(isinstance(standard, dict), "missing standard_light report group")
    need(standard.get("profile") == {
        "viewport": [1280, 980], "theme": "light", "direction": "ltr", "presentation": "standard"
    }, "recorded standard profile differs")
    need(standard.get("initial") == {"desktop_detached": False, "edge_inset": 0},
         "recorded default attached state differs")
    resized = standard.get("resized", {})
    need(resized.get("viewport") == [1280, 900] and resized.get("desktop_detached") is True
         and resized.get("edge_inset") == 16, "recorded resize persistence differs")
    standard_images = {}
    for key, filename in (("partial", PNG_NAMES[0]), ("expanded", PNG_NAMES[1])):
        row = standard.get(key, {})
        actual_bounds = bounds(row.get("bounds"), "standard " + key)
        need(row.get("edge_inset") == 16, "recorded standard gap differs: " + key)
        need(abs(actual_bounds[1] + actual_bounds[3] - 964) <= 0.75,
             "recorded standard panel is not 16 dp above the viewport bottom: " + key)
        corners(row.get("corners"), "standard " + key)
        need(row.get("capture") == filename, "standard capture name differs: " + key)
        standard_images[filename] = open_png(root, filename)[1]
    need(type(standard["partial"].get("outside_action_count")) is int
         and standard["partial"]["outside_action_count"] > 0,
         "recorded standard outside action is missing")
    need(standard.get("restored_focus") == "bottom-sheet-demo-open",
         "recorded standard focus restoration differs")

    modal = report.get("modal_dark_rtl")
    need(isinstance(modal, dict), "missing modal_dark_rtl report group")
    need(modal.get("profile") == {
        "viewport": [1280, 980], "theme": "dark", "direction": "rtl", "presentation": "modal"
    }, "recorded modal profile differs")
    modal_bounds = bounds(modal.get("expanded", {}).get("bounds"), "modal expanded")
    need(modal["expanded"].get("edge_inset") == 16, "recorded modal edge inset differs")
    need(abs(modal_bounds[1] + modal_bounds[3] - 964) <= 0.75,
         "recorded modal panel is not 16 dp above the viewport bottom")
    need(abs(modal_bounds[0] + modal_bounds[2] / 2 - 640) <= 0.75
         and modal_bounds[2] <= 640.75, "recorded modal width or centering differs")
    corners(modal["expanded"].get("corners"), "modal expanded")
    need(modal["expanded"].get("capture") == PNG_NAMES[2], "modal capture name differs")
    gap = modal.get("bottom_gap", {})
    need(gap.get("probe") == GAP, "recorded bottom gap probe differs")
    need(gap.get("scrim_capture") == OPEN_CAPTURE and gap.get("closed_capture") == CLOSED_CAPTURE,
         "recorded open/closed gap filenames differ")
    need(type(gap.get("changed_pixels")) is int and 0 < gap["changed_pixels"] <= 96,
         "recorded gap pixel count is outside the 6x4 dp crop")
    blocked = modal.get("blocked_action", {})
    need(blocked.get("modal_dismissed") is True
         and blocked.get("main_actions_before") == blocked.get("main_actions_after"),
         "recorded modal outside action was not blocked")
    need(modal.get("focus_after_outside_dismissal") == "bottom-sheet-demo-open",
         "recorded modal focus restoration differs")
    need(modal.get("closed", {}).get("presentation") == "modal",
         "recorded final modal state is missing")

    image_hashes = dict(standard_images)
    gap_images = {}
    for name in (PNG_NAMES[2], BASE_CAPTURE, OPEN_CAPTURE, CLOSED_CAPTURE):
        pixels, digest = open_png(root, name)
        image_hashes[name] = digest
        if name in (BASE_CAPTURE, OPEN_CAPTURE, CLOSED_CAPTURE):
            gap_images[name] = crop(pixels, GAP)
    baseline = gap_images[BASE_CAPTURE]
    opened = gap_images[OPEN_CAPTURE]
    closed = gap_images[CLOSED_CAPTURE]
    open_vs_base = rgb_differences(baseline, opened)
    open_vs_closed = rgb_differences(closed, opened)
    need(open_vs_base["all_channels_darkened"],
         "open modal scrim did not darken every sampled RGB channel against the closed baseline")
    need(open_vs_closed["all_channels_darkened"],
         "open modal scrim did not darken every sampled RGB channel against the closed capture")
    need(open_vs_base["darkened_pixels"] > 0 and open_vs_closed["darkened_pixels"] > 0,
         "no positive RGB darkening at the actual bottom gap")

    report_sha = file_digest(report_path)
    print(json.dumps({
        "status": "PASS",
        "steps": report["steps"],
        "browser": report["browser"],
        "report_sha256": report_sha,
        "png_sha256": image_hashes,
        "page_png_dimensions": list(PAGE_PIXELS),
        "bottom_gap_probe_canvas_dp": GAP,
        "bottom_gap_crop_pixels": list(opened.size),
        "independent_pixel_checks": {
            "open_vs_closed_baseline": open_vs_base,
            "open_vs_dismissed_capture": open_vs_closed,
        },
        "recorded_runtime_fields": [
            "keyboard and outside click actions",
            "focus restoration",
            "viewport geometry and resize persistence",
            "blocked underlying action",
            "browser errors",
        ],
        "limits": [
            "This reader checks saved report fields and PNG pixels only.",
            "It does not repeat Browser input or prove that recorded actions occurred.",
            "The canvas origin and device scale follow the checked-in test capture helper.",
        ],
    }, indent=2))


if __name__ == "__main__":
    main()

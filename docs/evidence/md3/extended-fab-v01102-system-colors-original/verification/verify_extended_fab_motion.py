"""Independently read Extended FAB browser motion and original pixels."""

import json
from math import floor, isclose
from pathlib import Path
import sys

from evidence_common import data, digest, require
from verify_bottom_sheet_emphasized import open_original, ordinate

COMPACT = [0, 44, 320, 720]
WIDE = [0, 44, 1100, 880]
STEP = ["M451"]


def accelerate(x):
    def curve(t, first, second):
        return 3 * (1 - t) ** 2 * t * first + 3 * (1 - t) * t ** 2 * second + t ** 3

    low, high = 0., 1.
    for _ in range(54):
        middle = (low + high) / 2
        if curve(middle, .3, .8) < x:
            low = middle
        else:
            high = middle
    return curve((low + high) / 2, 0., .2)


def close(received, expected, name, tolerance=.0006):
    require(isclose(received, expected, abs_tol=tolerance), f"{name}: {received}, expected {expected}")


def pixel(image, x, y):
    return image.getpixel((floor(x * 2), floor((y + COMPACT[1]) * 2)))


def color_distance(left, right):
    return sum(abs(a - b) for a, b in zip(left, right, strict=True))


def wide_frames(root, report):
    movement = report["movement"]
    collapsed = 1. - ordinate(80 / 400)
    close(movement["partial_state"]["expansion"], collapsed, "wide shrink extent")
    close(movement["partial_state"]["label_opacity"], 1. - ordinate((80 - 50) / 100),
          "wide label opacity after the 50 ms delay")
    width = 56 + (movement["expanded"][2] - 56) * collapsed
    close(movement["partial"][2], width, "wide measured shrink width", .75)

    reverse = collapsed + (1 - collapsed) * ordinate(80 / 400)
    width = 56 + (movement["expanded"][2] - 56) * reverse
    close(movement["reversing"][2], width, "wide measured retargeted width", .75)

    visibility = report["visibility"]
    close(visibility["exit_state"]["visibility_opacity"], 1 - accelerate(100 / 150),
          "wide exit opacity")
    close(visibility["exit_state"]["visibility_scale"], 1 - .6 * accelerate(100 / 250),
          "wide exit scale")
    entry = ordinate(230 / 500)
    close(visibility["entry_state"]["visibility_opacity"], entry, "wide entry opacity")
    close(visibility["entry_state"]["visibility_scale"], .4 + .6 * entry, "wide entry scale")
    files = ["wheel-morph-middle", "visibility-exit", "visibility-entry"]
    result = {}
    for name in files:
        path = root / f"material-extended-fab-{name}.png"
        open_original(path, WIDE)
        result[name] = digest(path)
    return result


def compact_frames(root, report):
    prefix = "material-extended-fab-exact-compact"
    ready = root / f"{prefix}-shown.png"
    gone = root / f"{prefix}-hidden.png"
    full_image = open_original(ready, COMPACT)
    empty = open_original(gone, COMPACT)
    x, y, width, height = report["full"]
    require(width == 288 and height == 132 and x >= 0 and y >= 0 and x + width <= 320 and y + height <= 720,
            "the compact face does not fit the scaled RTL viewport")
    opaque = pixel(full_image, x + width / 2, y + 6)
    require(list(opaque) == report["opaque"] and max(opaque) < 140,
            "the original compact full face is missing dark tonal paint")
    out = {"shown": digest(ready), "hidden": digest(gone)}
    for name in ("exit", "entry"):
        item = report[name]
        if name == "exit":
            opacity = 1 - accelerate(100 / 150)
            scale = 1 - .6 * accelerate(100 / 250)
        else:
            opacity = ordinate(100 / 500)
            scale = .4 + .6 * opacity
        close(item["scale"], scale, f"compact {name} scale")
        close(item["opacity"], opacity, f"compact {name} opacity")
        left, top, w, h = item["face"]
        close(w, width * scale, f"compact {name} face width", .75)
        close(h, height * scale, f"compact {name} face height", .75)
        probe = (left + w / 2, top + 6)
        require(list(probe) == item["probe"] and 0 <= probe[0] < 320 and 0 <= probe[1] < 720,
                f"compact {name} patch location differs")
        expected_name = f"{prefix}-{name}-100.png"
        require(item["image"] == expected_name, f"compact {name} original PNG name differs")
        path = root / expected_name
        frame = open_original(path, COMPACT)
        actual = pixel(frame, *probe)
        require(list(actual) == item["pixel"] and color_distance(actual, opaque) >= 12
                and color_distance(actual, pixel(empty, *probe)) >= 12,
                f"compact {name} PNG lacks the intermediate face paint")
        out[name] = digest(path)
    hidden = report["separated"]
    close(hidden["visibility_opacity"], 0, "compact fade ends at 150 ms")
    close(hidden["visibility_scale"], 1 - .6 * accelerate(150 / 250), "scale still moving at 150 ms")
    reduced = report["after_reduce"]
    require(reduced["visible"] is True and reduced["visibility_scale"] == 1
            and reduced["visibility_opacity"] == 1 and report["hide_focus"] == "extended-fab-toggle-visibility"
            and report["actions"] == 2 and reduced["actions"] == 2,
            "compact focus transfer, action count, or Reduce Motion differs")
    return out


def verify(directory):
    root = Path(directory).resolve(strict=True)
    base = data(root / "browser-material-extended-fab.json")
    report = data(root / "browser-material-extended-fab-exact-visibility.json")
    require(report["steps"] == STEP and base["browser"] == report["browser"]
            and report["browser"].startswith(("Chrome/", "HeadlessChrome/")),
            "actual browser identity or steps are missing")
    return {"status": "PASS", "browser": report["browser"], "steps": STEP,
            "wide_png_sha256": wide_frames(root, base), "compact_png_sha256": compact_frames(root, report)}


if __name__ == "__main__":
    print(json.dumps(verify(sys.argv[1]), indent=2, sort_keys=True))


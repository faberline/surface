#!/usr/bin/env python3
"""Re-read saved Snackbar Browser PNGs and recorded layout and semantics."""

import argparse
from collections import Counter
import hashlib
import json
from math import floor, isfinite
from pathlib import Path
import re

from PIL import Image


MESSAGE = "已將跨部門協作專案移到另一個工作區。你可以復原這項變更。"
SAVED = "變更已儲存"
UNDO = "專案已移到封存"
REPORTS = (
    "browser-material-snackbar.json",
    "material-snackbar-motion.json",
    "material-snackbar-keyboard-feedback.json",
)
FRAME_SIZES = {
    "dark-rtl-compact-200": (640, 728),
    "inline-after": (1920, 1608),
    "inline-before": (1920, 1608),
    "light-action": (1920, 1608),
    "light-long": (1920, 1608),
    "light-text": (1920, 1608),
    "motion-dark-rtl-200": (640, 1528),
    "motion-light-exit": (1920, 1608),
    "motion-light-rest": (1920, 1608),
    "shortcut-action": (1920, 1608),
}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def safe_file(root, name):
    path = root / name
    need(path.is_file() and not path.is_symlink() and path.resolve().parent == root, f"missing or unsafe {name}")
    return path


def load(root):
    checksums = {}
    reports = []
    frames = {}
    for name in REPORTS:
        data = safe_file(root, name).read_bytes()
        checksums[name] = hashlib.sha256(data).hexdigest()
        reports.append(json.loads(data))
    for label, size in FRAME_SIZES.items():
        name = f"material-snackbar-{label}.png"
        path = safe_file(root, name)
        checksums[name] = hashlib.sha256(path.read_bytes()).hexdigest()
        with Image.open(path) as png:
            need(png.format == "PNG" and png.size == size, f"{label} PNG dimensions differ")
            frames[label] = png.convert("RGB")
    return reports, frames, checksums


def rect(value):
    need(isinstance(value, list) and len(value) == 4
         and all(type(n) in (int, float) and isfinite(n) for n in value)
         and value[2] > 0 and value[3] > 0, f"bad recorded bounds: {value}")
    return tuple(value)


def contains(outer, inner):
    x, y, w, h = outer
    ix, iy, iw, ih = inner
    return x <= ix and y <= iy and ix + iw <= x + w and iy + ih <= y + h


def rgb_sample(frame, canvas, point):
    canvas_x, canvas_y = canvas[:2]
    x, y = point
    return frame.getpixel((floor((canvas_x + x) * 2), floor((canvas_y + y) * 2)))


def crop(frame, canvas, area):
    cx, cy = canvas[:2]
    x, y, w, h = area
    box = tuple(round(v * 2) for v in (cx + x, cy + y, cx + x + w, cy + y + h))
    need(contains((0, 0, *frame.size), (box[0], box[1], box[2] - box[0], box[3] - box[1])),
         "measured crop falls outside PNG")
    return frame.crop(box)


def counts(image):
    # getdata is available in the oldest Pillow used for tied evidence replays.
    values = image.get_flattened_data() if hasattr(image, "get_flattened_data") else image.getdata()
    return Counter(values)


def color(value):
    need(isinstance(value, list) and len(value) == 3
         and all(type(v) is int and 0 <= v <= 255 for v in value), "stored fill sample differs")
    return tuple(value)


def luminance(c):
    return (0.2126 * c[0]) + (0.7152 * c[1]) + (0.0722 * c[2])


def check_layout(record):
    compact = record["compact"]
    panel, body, action, dismiss = (rect(compact[key]) for key in ("panel", "body", "action", "dismiss"))
    need(contains((0, 0, 320, 320), panel) and all(contains(panel, item) for item in (body, action, dismiss)),
         "compact panel or controls exceed the recorded viewport")
    light_panel, light_body = (rect(compact[key]) for key in ("light_panel", "light_body"))
    need(panel[3] > light_panel[3] and body[3] > max(40, light_body[3])
         and min(action[2:]) >= 48 and min(dismiss[2:]) >= 48
         and min(action[1], dismiss[1]) >= body[1] + body[3] - 1
         and dismiss[0] + dismiss[2] <= action[0] + 1
         and max(action[1], dismiss[1]) < min(action[1] + action[3], dismiss[1] + dismiss[3]),
         "collapsed text or RTL control row differs")
    ax = record["accessibility"]
    need(ax["status"] == MESSAGE and ax["action"] == "復原工作區移動" and ax["dismiss"] == "關閉通知"
         and ax["announcements"] == [SAVED, UNDO, UNDO, MESSAGE, MESSAGE],
         "recorded accessibility labels or live-region order differ")
    state = record["state"]
    need((state["acted"], state["dismissed"], state["expired"], state["pending"], state["visible"],
          state["rtl"], state["text_scale"]) == (2, 2, 1, 0, None, True, 2),
         "recorded queue or compact state differs")
    return panel, light_panel


def check_motion(record, frames, compact, light_panel):
    need(record["steps"] == ["M392", "M393"] and not record["errors"], "motion run status differs")
    rest, exit_box, dark = (rect(record[key]) for key in ("light_rest", "light_exit", "dark_rtl_200"))
    canvases = [rect(value) for value in record["canvases"]]
    need(canvases == [(0, 44, 960, 760), (0, 44, 960, 760), (0, 44, 320, 720)]
         and (exit_box[0], exit_box[2], exit_box[3]) == (rest[0], rest[2], rest[3])
         and rest[1] < exit_box[1] and 0 < record["exit_progress"] < 1
         and contains((0, 0, *canvases[2][2:]), dark),
         "recorded motion geometry differs")
    light_fill, dark_fill = color(record["light_fill"]), color(record["dark_fill"])
    need(luminance(dark_fill) - luminance(light_fill) > 120, "light and dark inverse paint differ too little")
    points = [(box[0] + 8, box[1] + 8) for box in (rest, exit_box, dark)]
    shot_names = ("motion-light-rest", "motion-light-exit", "motion-dark-rtl-200")
    for name, canvas, point, expected in zip(shot_names, canvases, points, (light_fill, light_fill, dark_fill), strict=True):
        need(rgb_sample(frames[name], canvas, point) == expected, f"original painted fill differs: {name}")
    need(rgb_sample(frames[shot_names[1]], canvases[1], points[0]) != light_fill,
         "original light exit image still paints the old probe")
    need(rgb_sample(frames["dark-rtl-compact-200"], (0, 44, 320, 320), (compact[0] + 8, compact[1] + 8)) == dark_fill,
         "original compact screenshot has different inverse fill")
    need(rgb_sample(frames["light-long"], (0, 44, 960, 760), (light_panel[0] + 8, light_panel[1] + 8)) == light_fill,
         "original wide screenshot has different inverse fill")
    state = record["state"]
    need((state["motion_progress"], state["visible"], state["presented_id"], state["dismissed"],
          state["acted"], state["expired"]) == (0, None, None, 2, 0, 0), "recorded reduced-motion outcome differs")
    return light_fill, dark_fill


def check_keyboard(record, frames, fill):
    need(record["steps"] == ["M419", "M420"] and not record["errors"]
         and record["first"] != record["second"]
         and all(re.fullmatch(r"gallery-snackbar-[0-9]+", record[key]) for key in ("first", "second"))
         and all(record[key] is True for key in ("outside_escape_kept_open", "action_escape", "close_escape"))
         and record["focus_restored"] == "snackbar-show-undo"
         and record["passive_message"] == record["inline_after_expiry"] == SAVED
         and record["dpr"] == 2,
         "recorded keyboard and passive feedback differ")
    state = record["state"]
    need((state["acted"], state["dismissed"], state["expired"], state["pending"], state["visible"]) == (0, 2, 1, 0, None),
         "recorded dismissal triggered an action or omitted expiry")
    canvas = rect(record["canvas"])
    before = rect(record["inline_before_bounds"])
    after = rect(record["inline_after_bounds"])
    need(canvas == (0, 44, 960, 760) and before == after, "inline feedback moved")
    prior_colors = counts(crop(frames["inline-before"], canvas, before))
    later_colors = counts(crop(frames["inline-after"], canvas, after))
    foreground = sum(n for pixel, n in later_colors.items() if luminance(pixel) < 70)
    need(prior_colors[fill] > 5000 and later_colors[fill] < prior_colors[fill] / 20 and foreground > 150,
         "original captures do not show vanished panel paint and surviving dark inline text ink")
    return {"before_panel_fill_pixels": prior_colors[fill], "after_panel_fill_pixels": later_colors[fill],
            "after_dark_ink_pixels": foreground}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    args = parser.parse_args()
    reports, frames, hashes = load(args.artifacts.resolve(strict=True))
    panel, light_panel = check_layout(reports[0])
    light, dark = check_motion(reports[1], frames, panel, light_panel)
    inline = check_keyboard(reports[2], frames, light)
    print(json.dumps({"status": "PASS", "sha256": hashes, "fill": {"light": light, "dark": dark},
                      "inline_pixels": inline,
                      "scope": "Original PNG pixels and recorded layout and semantics only."}, indent=2))


if __name__ == "__main__":
    main()

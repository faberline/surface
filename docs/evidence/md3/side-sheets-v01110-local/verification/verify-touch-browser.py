#!/usr/bin/env python3
"""Check saved Side Sheet touch captures and recorded Chrome WebGPU state."""

import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image, ImageChops


PREFIX = "material-side-sheet-compact-detached-dark-rtl-"
NAMES = [PREFIX + suffix + ".png" for suffix in (
    "before-vertical-touch", "vertical-touch-move", "vertical-touch-release",
    "vertical-touch-cancel",
)]


def need(condition, message):
    if not condition:
        raise ValueError(message)


def source(folder, name):
    path = folder / name
    need(path.is_file() and not path.is_symlink() and path.resolve().parent == folder,
         f"missing original artifact: {name}")
    return path


def mass(left, right):
    return sum(count for ink, count in enumerate(ImageChops.difference(left, right).convert("L").histogram())
               if ink > 8)


def px(rect):
    x, y, w, h = rect
    return tuple(round(v * 2) for v in (x, y + 44, x + w, y + h + 44))


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("artifacts", type=Path)
    args = cli.parse_args()
    folder = args.artifacts.resolve(strict=True)
    file = source(folder, "browser-material-side-sheet.json")
    data = json.loads(file.read_text())
    compact = data["compact"]
    touch = compact["vertical_touch"]
    need(not data["errors"] and touch["captures"] == NAMES, "required Chrome frame inventory differs")
    need(touch["panel"] == compact["narrow"] and touch["header"] == compact["header"]
         and touch["panel"] == [16, 16, 256, 548] and touch["header"] == [16, 16, 256, 192],
         "saved detached geometry differs")
    need(touch["start_last_y"] - touch["last_during_y"] > 16
         and abs(touch["last_during_y"] - touch["last_after_release_y"]) < 1
         and touch["cancel_start_y"] - touch["cancel_preview_y"] > 8
         and abs(touch["cancel_start_y"] - touch["cancel_restored_y"]) < 1
         and abs(touch["cancel_start_y"] - touch["last_after_release_y"]) < 1,
         "saved offset does not retain on release and restore on cancel")
    states = [touch[name] for name in ("before", "during", "after_release", "after_cancel")]
    need(all(state["open"] is True and state["dragging"] is False
             and all(state[key] == states[0][key] for key in ("main_actions", "panel_actions", "dismissals"))
             for state in states), "a recorded vertical touch changed the modal or an action")
    events = touch["trusted_pointer_events"]
    expected = {"pointerdown", "pointermove", "pointerup", "pointercancel"}
    need({e["kind"] for e in events if e["device"] == "touch" and e["trusted"] is True} == expected,
         "recorded trusted touch sequence is incomplete")

    originals = {}
    checksums = {file.name: hashlib.sha256(file.read_bytes()).hexdigest()}
    for name in NAMES:
        path = source(folder, name)
        checksums[name] = hashlib.sha256(path.read_bytes()).hexdigest()
        with Image.open(path) as picture:
            need(picture.format == "PNG" and picture.size == (640, 1248),
                 f"unexpected saved Chrome viewport: {name}")
            originals[name] = picture.convert("RGB")
    x, y, w, h = touch["panel"]
    header = px((x + 12, y + 12, w - 24, touch["header"][3] - 24))
    content = px((x + 12, y + touch["header"][3] + 8, w - 24, h - touch["header"][3] - 20))
    before, during, released, canceled = (originals[name] for name in NAMES)
    fixed_header = [mass(before.crop(header), image.crop(header)) for image in (during, released, canceled)]
    moved_ink = [mass(before.crop(content), image.crop(content)) for image in (during, released, canceled)]
    restored_ink = mass(released.crop(content), canceled.crop(content))
    need(max(fixed_header) <= 80 and min(moved_ink) > 2500
         and restored_ink < min(moved_ink) / 10, "saved paint does not show stable heading and content rollback")
    print(json.dumps({"status": "PASS", "files": checksums, "header_changed_pixels": fixed_header,
                      "content_changed_pixels": moved_ink, "cancel_vs_release_changed_pixels": restored_ink,
                      "evidence": "Saved pixels and recorded Chrome-emulated touch, not physical touch."}, indent=2))


if __name__ == "__main__":
    main()

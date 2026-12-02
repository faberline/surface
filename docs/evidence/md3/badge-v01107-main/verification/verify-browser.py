#!/usr/bin/env python3
"""Read original Chrome Badge frames with independent pixel scans."""

import argparse
import hashlib
import json
import math
from pathlib import Path

from PIL import Image


BASIC_FILES = (
    "light-hidden",
    "light-ltr-dot",
    "light-standalone",
    "light-ltr-count",
    "light-overflow",
    "dark-rtl-dot-200",
    "dark-rtl-label-200",
)
MOTION_FILES = (
    "light-full",
    "light-exit-mid",
    "light-reopened",
    "light-cleared",
    "dark-rtl-200-full",
    "dark-rtl-200-cleared",
)
SHORT_PROFILES = {
    "light": "light",
    "compact": "dark-rtl-200",
    "forced": "forced-rtl-200",
    "restored": "restored-rtl-200",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def original(root, name, hashes):
    path = root / name
    require(path.parent == root and path.is_file() and not path.is_symlink(), f"missing original {name}")
    hashes[name] = hashlib.sha256(path.read_bytes()).hexdigest()
    with Image.open(path) as image:
        require(image.format == "PNG" and image.mode in ("RGB", "RGBA"), f"invalid PNG {name}")
        return image.convert("RGB")


def near_color_count(image, rect, color, scale):
    x, y, width, height = rect
    left, top = math.ceil(x * scale), math.ceil(y * scale)
    right, bottom = math.floor((x + width) * scale), math.floor((y + height) * scale)
    require(0 <= left < right <= image.width and 0 <= top < bottom <= image.height,
            "short-label color probe falls outside its PNG")
    crop = image.crop((left, top, right, bottom))
    return sum(sum(abs(a - b) for a, b in zip(pixel, color)) <= 8
               for pixel in crop.get_flattened_data())


def badge_grid(before, after, profile):
    require(before.size == after.size, "motion image sizes differ")
    x, y, width, height = profile["badge"]
    ox, oy, canvas_width, canvas_height = profile["canvas"]
    scale = before.width / (ox + canvas_width)
    require(scale == 2 and before.height == (oy + canvas_height) * scale,
            "motion canvas does not match captured viewport")
    columns = [math.floor((ox + x + column + .5) * scale) for column in range(math.ceil(width))]
    rows = [math.floor((oy + y + row + .5) * scale) for row in range(math.ceil(height))]
    require(columns and rows and min(columns) >= 0 and min(rows) >= 0
            and max(columns) < before.width and max(rows) < before.height,
            "motion badge probe falls outside its PNG")
    return sum(before.getpixel((px, py)) != after.getpixel((px, py))
               for py in rows for px in columns)


def verify_motion(root, report, hashes):
    require(report["steps"] == ["M403", "M404"] and not report["errors"], "recorded motion suite differs")
    pictures = {key: original(root, f"material-badge-motion-{key}.png", hashes) for key in MOTION_FILES}
    normal, reduced = report["normal"], report["reduced"]
    require(normal["pointer_acknowledged"] and normal["normal_exit_removed_face"]
            and normal["reopened_pixels_match"], "recorded normal motion differs")
    require(reduced["reduced_motion"] and reduced["direction"] == "rtl" and reduced["text_scale"] == 2
            and reduced["viewport"] == [320, 580], "recorded reduced profile differs")
    full = pictures["light-full"]
    fade = badge_grid(full, pictures["light-exit-mid"], normal)
    reverse = badge_grid(full, pictures["light-reopened"], normal)
    clear = badge_grid(full, pictures["light-cleared"], normal)
    reduced_clear = badge_grid(pictures["dark-rtl-200-full"], pictures["dark-rtl-200-cleared"], reduced)
    require(fade == normal["mid_fade_changed_pixels"] and fade > 12, "independent fade probe differs")
    require(reverse <= 2 and clear == normal["cleared_changed_pixels"] and clear > 12,
            "independent reverse or clear probe differs")
    require(reduced_clear == reduced["cleared_changed_pixels"] and reduced_clear > 0,
            "independent reduced clear probe differs")
    return {"fade": fade, "reopened": reverse, "clear": clear, "reduced_clear": reduced_clear}


def verify_short(root, report, hashes):
    require(report["steps"] == ["M407", "M408"] and not report["errors"] and report["owner_focus_restored"],
            "recorded short-label suite differs")
    results = {}
    for key, suffix in SHORT_PROFILES.items():
        probe = report[key]
        name = f"material-badge-short-label-{suffix}.png"
        require(probe["file"] == name and probe["device_pixel_ratio"] == 2, "short-label capture identity differs")
        require(probe["label"] == "本週新訊" and probe["accessible_name"] == "收件匣，本週新訊與提醒",
                "recorded shortened label or full owner name differs")
        image = original(root, name, hashes)
        require(image.size == tuple(v * 2 for v in probe["viewport"]), "short-label PNG viewport differs")
        fill = near_color_count(image, probe["face"], probe["fill"], 2)
        ink = near_color_count(image, probe["ink_probe"], probe["ink"], 2)
        require((fill, ink) == (probe["fill_pixels"], probe["ink_pixels"]) and fill > 48 and ink > 12,
                f"independent short-label pixels differ for {key}")
        results[key] = {"fill_pixels": fill, "ink_pixels": ink, "fill": probe["fill"], "ink": probe["ink"]}

    canvas = report["system_canvas"]
    require(results["forced"]["fill"] == canvas["foreground"][:3]
            and results["forced"]["ink"] == canvas["background"][:3], "forced Canvas colors differ")
    for role in ("fill", "ink"):
        require(results["restored"][role] == results["compact"][role], f"restored {role} differs")
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    root = parser.parse_args().artifacts.resolve(strict=True)
    read = lambda name: json.loads((root / f"browser-material-badge{name}.json").read_text())
    basic, motion, short = read(""), read("-motion"), read("-short-label")
    require(motion["browser"] == short["browser"] and motion["browser"].startswith("Chrome/"),
            "Chrome identity differs")
    require(basic["interaction"]["count"] > 999 and basic["interaction"]["painted"] == "999+",
            "recorded overflow differs")
    hashes = {}
    for name in BASIC_FILES:
        original(root, f"material-badge-{name}.png", hashes)
    motion_counts = verify_motion(root, motion, hashes)
    short_counts = verify_short(root, short, hashes)
    print(json.dumps({
        "status": "PASS",
        "browser": motion["browser"],
        "independent_motion_pixels": motion_counts,
        "independent_short_label_pixels": short_counts,
        "png_sha256": hashes,
        "recorded_runtime_only": ["basic variants and overflow", "input and focus", "accessibility names"],
        "limits": ["baseline PNG hashes do not independently identify glyphs or replay actions"],
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Verify saved Side Sheet Metal frames and guard data without launching an app."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re

from PIL import Image


HERE = Path(__file__).resolve().parent
PROFILES = {
    "wide-standard-coplanar": ([960, 804], False),
    "wide-standard-coplanar-reduced": ([960, 804], True),
    "compact-modal-detached-dark-rtl-200": ([320, 580], False),
    "compact-modal-detached-dark-rtl-200-reduced": ([320, 580], True),
}
PHASES = {
    False: [
        ("closed-before", 0.0), ("open-start", 0.0), ("open-mid", 137.5),
        ("open-end", 300.0), ("close-start", 300.0),
        ("close-mid", 437.5), ("close-end", 650.0),
    ],
    True: [
        ("closed-before", 0.0), ("open-immediate", 0.0),
        ("close-immediate", 0.0),
    ],
}
BG_LIGHT = [242, 236, 244]
PANEL_LIGHT = [253, 247, 255]
BG_DARK = [33, 31, 36]
PAINT_DARK = [29, 27, 32]
PAINT_DARK_ALT = [24, 22, 26]
PAINT_DARK_END = [22, 21, 24]
PAINT_DARK_CLOSE = [32, 30, 35]
PIXEL_CHECKS = {
    "wide-standard-coplanar": {
        "points": [[735, 402], [704, 402]],
        "frames": {
            "closed-before": [BG_LIGHT, BG_LIGHT], "open-start": [BG_LIGHT, BG_LIGHT],
            "open-mid": [PANEL_LIGHT, BG_LIGHT], "open-end": [PANEL_LIGHT, PANEL_LIGHT],
            "close-start": [PANEL_LIGHT, PANEL_LIGHT], "close-mid": [BG_LIGHT, BG_LIGHT],
            "close-end": [BG_LIGHT, BG_LIGHT],
        },
    },
    "wide-standard-coplanar-reduced": {
        "points": [[704, 402]],
        "frames": {"closed-before": [BG_LIGHT], "open-immediate": [PANEL_LIGHT],
                   "close-immediate": [BG_LIGHT]},
    },
    "compact-modal-detached-dark-rtl-200": {
        "points": [[32, 319], [241, 290], [275, 290]],
        "frames": {
            "closed-before": [BG_DARK, BG_DARK, BG_DARK],
            "open-start": [BG_DARK, BG_DARK, BG_DARK],
            "open-mid": [PAINT_DARK, PAINT_DARK_ALT, PAINT_DARK_ALT],
            "open-end": [PAINT_DARK, PAINT_DARK, PAINT_DARK_END],
            "close-start": [PAINT_DARK, PAINT_DARK, PAINT_DARK_END],
            "close-mid": [PAINT_DARK, PAINT_DARK_CLOSE, PAINT_DARK_CLOSE],
            "close-end": [BG_DARK, BG_DARK, BG_DARK],
        },
    },
    "compact-modal-detached-dark-rtl-200-reduced": {
        "points": [[160, 290], [275, 290]],
        "frames": {"closed-before": [BG_DARK, BG_DARK],
                   "open-immediate": [PAINT_DARK, PAINT_DARK_END],
                   "close-immediate": [BG_DARK, BG_DARK]},
    },
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def close_number(actual, expected, tolerance=0.5):
    return (isinstance(actual, (int, float)) and math.isfinite(actual)
            and abs(actual - expected) <= tolerance)


def check_bounds(frame, key, expected):
    value = frame[key]
    if expected is None:
        require(value is None, f"{frame['profile']}/{frame['label']} retained {key}")
        return
    require(isinstance(value, dict) and value.get("bounds") is not None,
            f"{frame['profile']}/{frame['label']} omitted {key} bounds")
    actual = value["bounds"]
    require(len(actual) == 4 and all(close_number(a, e) for a, e in zip(actual, expected)),
            f"{frame['profile']}/{frame['label']} {key} bounds differ: {actual}")


def check_pixels(frames, images):
    checked = {}
    for profile, specification in PIXEL_CHECKS.items():
        rows = [frame for frame in frames if frame["profile"] == profile]
        expected_frames = specification["frames"]
        require({row["label"] for row in rows} == set(expected_frames),
                f"pixel state labels differ for {profile}")
        points = specification["points"]
        result = {}
        for row in rows:
            width, height = row["size"]
            pixels = images[row["png"]]
            expected = expected_frames[row["label"]]
            require(len(points) == len(expected), f"pixel probe count differs for {profile}/{row['label']}")
            values = []
            for (x, y), color in zip(points, expected):
                require(0 <= x < width and 0 <= y < height, "pixel probe is outside its PNG")
                offset = (y * width + x) * 3
                actual = list(pixels[offset:offset + 3])
                require(actual == color,
                        f"pixel paint differs at {profile}/{row['label']} ({x},{y}): {actual}")
                values.append(actual)
            result[row["label"]] = values
        checked[profile] = {"points": points, "rgb_by_frame": result}
    return checked


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--guard", required=True, type=Path)
    parser.add_argument("--binary-sha256", required=True)
    args = parser.parse_args()
    require(re.fullmatch(r"[0-9a-f]{64}", args.binary_sha256) is not None,
            "invalid pinned binary digest")

    guard = json.loads(args.guard.resolve(strict=True).read_text())
    require(guard.get("binary_sha256") == args.binary_sha256 and guard.get("status") == 0
            and isinstance(guard.get("samples"), list) and guard["samples"]
            and all((type(sample) is int and sample == 0)
                    or (type(sample) is list and not sample) for sample in guard["samples"])
            and guard.get("errors") == [],
            "guard must show the pinned binary exited cleanly with no owned windows")

    root = args.out.resolve(strict=True)
    require(root.is_dir() and not root.is_symlink(), "capture output must be a real directory")
    report = json.loads((root / "report.json").read_text())
    require(report.get("backend") == "Metal" and "backend: Metal" in report.get("adapter", ""),
            "capture report does not identify a Metal adapter")

    expected = []
    for profile, (_, reduced) in PROFILES.items():
        expected.extend((profile, label, time_ms, reduced, PROFILES[profile][0])
                        for label, time_ms in PHASES[reduced])
    frames = report.get("frames")
    require(isinstance(frames, list) and len(frames) == 20,
            "capture report must contain exactly 20 frames")
    require([(row.get("profile"), row.get("label")) for row in frames]
            == [(p, label) for p, label, _, _, _ in expected],
            "capture frame order or profile set differs")
    expected_pngs = {f"{profile}-{label}.png" for profile, label, _, _, _ in expected}
    actual_pngs = {path.name for path in root.iterdir() if path.suffix.lower() == ".png"}
    require(actual_pngs == expected_pngs, "capture directory must contain exactly the 20 expected PNGs")

    hashes, images = {}, {}
    for row, (profile, label, time_ms, reduced, size) in zip(frames, expected):
        name = f"{profile}-{label}.png"
        require(row.get("png") == name and row.get("size") == size
                and row.get("reduced_motion") is reduced and close_number(row.get("time_ms"), time_ms, 0.001),
                f"frame metadata differs: {profile}/{label}")
        path = root / name
        require(path.is_file() and not path.is_symlink(), f"original PNG missing or unsafe: {name}")
        digest = sha(path)
        with Image.open(path) as image:
            require(image.format == "PNG" and image.mode == "RGBA" and list(image.size) == size,
                    f"PNG format, mode, or dimensions differ: {name}")
            images[name] = image.convert("RGB").tobytes()
        hashes[name] = digest

    by_profile_label = {(row["profile"], row["label"]): row for row in frames}
    for profile, (size, reduced) in PROFILES.items():
        closed = by_profile_label[(profile, "closed-before")]
        require(closed["panel"] is None and closed["close"] is None,
                f"closed endpoint retained a panel in {profile}")
        require(closed["main_status"] == "頁面更新 0 次",
                f"main action status changed before motion in {profile}")
        if not reduced:
            open_start = by_profile_label[(profile, "open-start")]
            open_mid = by_profile_label[(profile, "open-mid")]
            open_end = by_profile_label[(profile, "open-end")]
            close_start = by_profile_label[(profile, "close-start")]
            close_mid = by_profile_label[(profile, "close-mid")]
            close_end = by_profile_label[(profile, "close-end")]
            compact = size[0] == 320
            start_x, mid_x, end_x = (-256.0, -17.274597, 16.0) if compact else (960.0, 735.274597, 704.0)
            y, width, height = (16.0, 256.0, 548.0) if compact else (0.0, 256.0, 804.0)
            check_bounds(open_start, "panel", [start_x, y, width, height])
            check_bounds(open_mid, "panel", [mid_x, y, width, height])
            check_bounds(open_end, "panel", [end_x, y, width, height])
            check_bounds(close_start, "panel", [end_x, y, width, height])
            closing_x = -222.725403 if compact else 928.725403
            check_bounds(close_mid, "panel", [closing_x, y, width, height])
            check_bounds(close_end, "panel", None)
            require(open_start["panel"]["id"] == "sheet-demo-panel"
                    and open_end["header"]["bounds"][0] == end_x
                    and open_end["content"]["bounds"][0] == end_x,
                    f"panel, header, or content identity/position differs in {profile}")
            if compact:
                require(all(row["focused"] == "sheet-demo-panel-close"
                            for row in (open_start, open_mid, open_end)),
                        "compact modal did not focus its Close control while open")
            else:
                require(all(row["focused"] == "sheet-demo-open"
                            for row in (open_start, open_mid, open_end)),
                        "wide nonmodal sheet unexpectedly changed focus")
            require(close_end["focused"] == "sheet-demo-open",
                    f"close did not restore opener focus in {profile}")
        else:
            immediate_open = by_profile_label[(profile, "open-immediate")]
            immediate_close = by_profile_label[(profile, "close-immediate")]
            compact = size[0] == 320
            x, y, width, height = (16.0, 16.0, 256.0, 548.0) if compact else (704.0, 0.0, 256.0, 804.0)
            check_bounds(immediate_open, "panel", [x, y, width, height])
            check_bounds(immediate_close, "panel", None)
            require(immediate_close["focused"] == "sheet-demo-open",
                    f"reduced-motion close did not restore opener focus in {profile}")
        require(all(row["main_status"] == closed["main_status"]
                    for row in frames if row["profile"] == profile),
                f"Side Sheet motion activated the unrelated main action in {profile}")

    probes = check_pixels(frames, images)
    print(json.dumps({
        "status": "PASS",
        "backend": report["backend"],
        "guard_binary_sha256": guard["binary_sha256"],
        "clean_exit": guard["status"] == 0,
        "zero_window_samples": len(guard["samples"]),
        "frames": len(frames),
        "original_png_sha256": hashes,
        "expected_pixel_paint_states": probes,
        "focus_and_geometry": "matched saved Runtime fields; not an independent accessibility or clock measurement",
        "limits": [
            "offscreen Metal does not prove physical touch or spoken screen-reader output",
            "this verifier checks saved evidence and does not launch or inspect the binary",
        ],
    }, indent=2))


if __name__ == "__main__":
    main()

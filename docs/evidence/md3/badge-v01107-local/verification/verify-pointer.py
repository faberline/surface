#!/usr/bin/env python3
"""Check pointer records and the original painted Badge overlap."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re

from PIL import Image

OWNER = "badge-pointer-owner"
NAME = "收件匣，1234 則未讀"
PROFILES = {
    "wide-light": ([640, 620], False, False, 1, (186, 26, 26, 255)),
    "compact-dark-rtl-200": ([320, 620], True, True, 2, (255, 180, 171, 255)),
}
EVENTS = [
    "overlap_click",
    "adjacent_click",
    "cancel_then_release",
    "outside_badge_click",
]


def require(condition, message):
    if not condition:
        raise ValueError(message)


def rect(bounds, size):
    require(len(bounds) == 4 and all(math.isfinite(v) for v in bounds), "invalid bounds")
    x, y, width, height = bounds
    require(width > 0 and height > 0, "empty bounds")
    require(0 <= x < x + width <= size[0] and 0 <= y < y + height <= size[1],
            "bounds outside the viewport")
    return bounds


def contains(bounds, point):
    x, y, w, h = bounds
    px, py = point
    return x <= px < x + w and y <= py < y + h


def intersection(a, b):
    x = max(a[0], b[0])
    y = max(a[1], b[1])
    right = min(a[0] + a[2], b[0] + b[2])
    bottom = min(a[1] + a[3], b[1] + b[3])
    return [x, y, right - x, bottom - y]


def verify_case(root, case):
    label = case["profile"]
    size, dark, rtl, scale, color = PROFILES[label]
    require((case["viewport"], case["dark"], case["rtl"], case["text_scale"])
            == (size, dark, rtl, scale), "profile properties differ")
    owner = rect(case["owner_bounds"], size)
    face = rect(case["face_bounds"], size)
    overlap = rect(case["overlap"], size)
    require(all(abs(a - b) <= 0.01 for a, b in zip(overlap, intersection(owner, face))),
            "independent overlap differs")

    inside = case["overlap_point"]
    adjacent = case["adjacent_point"]
    outside = case["outside_owner_badge_point"]
    require(contains(owner, inside) and contains(face, inside), "wrong overlap point")
    require(contains(owner, adjacent) and not contains(face, adjacent), "wrong owner-only point")
    require(outside is not None and contains(face, outside) and not contains(owner, outside),
            "wrong Badge-only point")

    events = case["events"]
    require([event["kind"] for event in events] == EVENTS, "event sequence differs")
    require([event["count"] for event in events] == [1, 2, 2, 2], "action counts differ")
    require(events[-1]["performed"] and case["final_count"] == 2, "missing outside probe")
    require(case["owner_name"] == NAME and case["focus_after_accepted_clicks"] == OWNER,
            "owner name or focus differs after accepted clicks")
    require(case["face_excluded_from_runtime_accessibility"]
            and case["owner_bounds_stable"] and case["face_bounds_stable"],
            "decorative semantics or stable bounds differ")

    x, y, width, height = overlap
    crop = (math.ceil(x), math.ceil(y), math.floor(x + width), math.floor(y + height))
    hashes = {}
    fill = {}
    for state in ("initial", "final"):
        name = case[state + "_png"]
        require(name == f"{label}-{state}.png", "PNG name differs")
        file = root / name
        require(file.is_file() and not file.is_symlink(), "missing original PNG")
        with Image.open(file) as image:
            require(image.format == "PNG" and image.mode == "RGBA" and list(image.size) == size,
                    "PNG format or size differs")
            fill[state] = sum(pixel == color for pixel in image.crop(crop).get_flattened_data())
        require(fill[state] >= 8, "actual Error fill is missing from the overlap")
        hashes[name] = hashlib.sha256(file.read_bytes()).hexdigest()

    return {
        "profile": label,
        "owner_bounds": owner,
        "face_bounds": face,
        "overlap_point": inside,
        "outside_owner_probe_performed": True,
        "error_fill_pixels": fill,
        "png_sha256": hashes,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--guard", type=Path, required=True)
    parser.add_argument("--binary-sha256", required=True)
    args = parser.parse_args()
    root = args.out.resolve(strict=True)
    require(re.fullmatch("[0-9a-f]{64}", args.binary_sha256), "invalid binary pin")
    guard = json.loads(args.guard.read_text())
    require(guard["binary_sha256"] == args.binary_sha256 and guard["status"] == 0,
            "guard binary or exit differs")
    require(guard["samples"] and not any(guard["samples"]) and not guard["errors"],
            "zero-window observation differs")
    report = json.loads((root / "report.json").read_text())
    require("backend: Metal" in report["adapter"] and "not stock Gallery" in report["scope"],
            "adapter or scope differs")
    cases = report["cases"]
    require(len(cases) == len(PROFILES) and {case["profile"] for case in cases} == PROFILES.keys(),
            "profile inventory differs")
    result = {
        "status": "PASS",
        "independent_png_checks": [verify_case(root, case) for case in cases],
        "recorded_runtime_only": ["pointer dispatch and action counts", "cancellation and focus",
                                  "Runtime accessibility and bounds stability"],
        "guard": {"binary_sha256": args.binary_sha256, "window_samples": len(guard["samples"])},
        "limits": ["The images establish painted overlap. The fixture records input and semantics.",
                   "This replay uses a dedicated Rust Runtime specimen with synthetic inputs.",
                   "Physical touch and spoken screen-reader output did not run."],
    }
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

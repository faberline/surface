#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Read the original M424 Extended FAB ripple report and six PNGs."""
import hashlib
import json
from math import floor
from pathlib import Path
import sys

from PIL import Image

REPORT = "browser-material-extended-fab-ripple.json"
IMAGES = (
    "material-extended-fab-ripple-compact-dark-rtl-200-baseline.png",
    "material-extended-fab-ripple-compact-dark-rtl-200-early.png",
    "material-extended-fab-ripple-compact-dark-rtl-200-held.png",
    "material-extended-fab-ripple-compact-dark-rtl-200-cancelled.png",
    "material-extended-fab-ripple-compact-dark-rtl-200-reduced-baseline.png",
    "material-extended-fab-ripple-compact-dark-rtl-200-reduced-pressed.png",
)


def distance(left, right):
    return sum(abs(a - b) for a, b in zip(left, right, strict=True))


def verify(directory):
    root = Path(directory).resolve(strict=True)
    report = json.loads((root / REPORT).read_text())
    def require(ok, message):
        if not ok:
            raise AssertionError(message)
    require(report.get("browser", "").startswith(("Chrome/", "HeadlessChrome/")), "Chrome version missing")
    require(report.get("profile") == "compact-dark-rtl-200", "M424 profile differs")
    require(report.get("errors") == [], "M424 browser errors are present")
    require(report.get("reduced_motion") is True, "M424 reduced motion was not enabled")
    require(report.get("images") == list(IMAGES), "M424 original PNG inventory differs")
    require(report.get("device_pixel_ratio") == 2, "M424 device pixel ratio differs")
    canvas = report.get("canvas")
    require(canvas == [0.0, 44.0, 320.0, 720.0], "M424 viewport differs")
    probes = report.get("probes")
    require(probes == {"near": [24.0, 638.0], "far": [296.0, 638.0],
                       "corner": [17.0, 573.0]}, "M424 probe geometry differs")
    fill = report["baseline"][0]
    require(report["baseline"][1] == fill, "M424 baseline face is not uniform")
    require(report["cancel_events"] == [
        {"phase": "pointerdown", "device": "touch"},
        {"phase": "pointercancel", "device": "touch"},
    ], "M424 trusted touch cancellation sequence differs")
    require(report["actions_before_and_after_cancel"] == 0, "M424 canceled touch activated the FAB")

    points = {
        key: (floor((canvas[0] + value[0]) * 2), floor((canvas[1] + value[1]) * 2))
        for key, value in probes.items()
    }
    actual = {}
    digests = {}
    point_names = ("near", "far", "corner")
    expected_arrays = {
        "baseline": dict(zip(point_names, report["baseline"], strict=True)),
        "early": dict(zip(point_names, report["early"], strict=True)),
        "held": dict(zip(point_names, report["held"], strict=True)),
        "cancelled": {"near": report["cancelled_probe"]},
        "reduced-baseline": dict(zip(point_names[:2], report["reduced_baseline"], strict=True)),
        "reduced-pressed": dict(zip(point_names[:2], report["reduced_pressed"], strict=True)),
    }
    for image_name, label in zip(IMAGES, expected_arrays, strict=True):
        path = root / image_name
        require(path.is_file() and not path.is_symlink(), f"missing or unsafe M424 PNG: {image_name}")
        with Image.open(path) as source:
            require(source.format == "PNG" and source.size == (640, 1528),
                    f"M424 PNG dimensions differ: {image_name}")
            rgb = source.convert("RGB")
            pixels = {key: list(rgb.getpixel(point)) for key, point in points.items()}
        expected = expected_arrays[label]
        for key, pixel in expected.items():
            require(pixels[key] == pixel, f"{image_name} {key} pixel differs from report")
        actual[label] = pixels
        digests[image_name] = hashlib.sha256(path.read_bytes()).hexdigest()

    base = actual["baseline"]
    early = actual["early"]
    held = actual["held"]
    cancelled = actual["cancelled"]
    reduced_base = actual["reduced-baseline"]
    reduced = actual["reduced-pressed"]
    require(distance(early["near"], base["near"]) >= 5
            and distance(early["far"], base["far"]) <= 4
            and distance(early["corner"], base["corner"]) <= 4,
            "M424 early ripple did not stay near its accepted origin")
    require(distance(held["far"], base["far"]) >= 5
            and distance(held["corner"], base["corner"]) <= 4,
            "M424 held ripple did not spread within its rounded face")
    require(all(distance(cancelled[key], base[key]) <= 4 for key in points),
            "M424 cancellation did not restore clear paint")
    require(all(distance(reduced_base[key], base[key]) <= 4 for key in ("near", "far")),
            "M424 reduced-motion baseline differs from the clear face")
    require(distance(reduced["near"], base["near"]) >= 5
            and distance(reduced["far"], base["far"]) >= 5
            and distance(reduced["near"], reduced["far"]) <= 3,
            "M424 reduced-motion press is not static across the face")
    return {"status": "PASS", "browser": report["browser"], "report": REPORT,
            "profile": report["profile"], "original_png_sha256": digests,
            "pixels": actual, "cancel_events": report["cancel_events"],
            "actions_after_cancel": report["actions_before_and_after_cancel"]}


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("usage: verify_extended_fab_ripple.py ARTIFACT_DIRECTORY")
    print(json.dumps(verify(sys.argv[1]), indent=2))


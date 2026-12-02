#!/usr/bin/env python3
"""Read Tooltip M460/M461 Chrome artifacts. This script never launches a browser."""

import argparse
import hashlib
import json
import math
from pathlib import Path

from PIL import Image


FILES = {
    "wide_open": "material-tooltip-persistent-wide-open.png",
    "wide_idle": "material-tooltip-persistent-wide-after-idle.png",
    "compact": "material-tooltip-persistent-compact-dark-rtl.png",
}
GALLERY_TOOLBAR_HEIGHT = 44


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def integer_rgb(value, name):
    need(
        isinstance(value, list)
        and len(value) == 3
        and all(type(channel) is int and 0 <= channel <= 255 for channel in value),
        f"{name} must be three RGB bytes",
    )
    return tuple(value)


def ax_is_nonmodal(node):
    need(isinstance(node, dict), "missing recorded Chrome dialog node")
    need(node.get("ignored") is False, "Chrome AX dialog is ignored")
    need(node.get("role", {}).get("value") == "dialog", "recorded AX role is not dialog")
    need(node.get("name", {}).get("value") == "分享設定", "recorded AX name differs")
    properties = node.get("properties")
    need(isinstance(properties, list), "recorded AX properties are missing")
    modal = [p for p in properties if p.get("name") == "modal"]
    need(not any(p.get("value", {}).get("value") is True for p in modal), "AX dialog is modal")
    return {"role": "dialog", "name": "分享設定", "modal": False}


def read_png(root, name, viewport, hashes):
    need(Path(name).name == name and name in FILES.values(), f"unexpected PNG name: {name}")
    path = root / name
    need(path.is_file() and not path.is_symlink(), f"missing or unsafe original PNG: {name}")
    with Image.open(path) as source:
        need(source.format == "PNG" and source.mode in ("RGB", "RGBA"), f"invalid PNG: {name}")
        image = source.convert("RGB")
    # Browser page height includes the 44 CSS-pixel Gallery toolbar above the canvas.
    expected = (viewport[0] * 2, (viewport[1] + GALLERY_TOOLBAR_HEIGHT) * 2)
    need(image.size == expected, f"PNG dimensions differ for {name}: {image.size} != {expected}")
    hashes[name] = sha256(path)
    return image


def popup_probe(image, popup, viewport, recorded_rgb, name):
    need(
        isinstance(popup, list)
        and len(popup) == 4
        and all(isinstance(n, (int, float)) and math.isfinite(n) for n in popup),
        f"missing finite popup bounds for {name}",
    )
    x, y, width, height = popup
    vw, vh = viewport
    need(width > 0 and height > 0, f"empty popup for {name}")
    need(x >= -0.75 and y >= -0.75 and x + width <= vw + 0.75 and y + height <= vh + 0.75,
         f"popup bounds escape the declared viewport for {name}")
    rgb = integer_rgb(recorded_rgb, f"{name}.surface_pixel")
    # The test samples at popup center, two CSS pixels below its top edge.
    px = math.floor((x + width / 2) * 2)
    py = math.floor((GALLERY_TOOLBAR_HEIGHT + y + 2) * 2)
    need(0 <= px < image.width and 0 <= py < image.height, f"sample point is outside PNG for {name}")
    actual = image.getpixel((px, py))
    need(actual == rgb, f"PNG tooltip sample differs from recorded surface pixel for {name}: {actual} != {rgb}")
    return {"popup_bounds": popup, "sample_point_px": [px, py], "rgb": list(actual)}


def require_focus(value, name):
    need(value == "tooltip-demo-rich", f"recorded focus restoration differs for {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path, help="directory with browser-material-tooltip-persistence.json and original PNGs")
    args = parser.parse_args()
    root = args.artifacts.resolve(strict=True)
    need(root.is_dir(), "artifact path is not a directory")
    report_path = root / "browser-material-tooltip-persistence.json"
    need(report_path.is_file() and not report_path.is_symlink(), "persistence JSON is missing or unsafe")
    report = json.loads(report_path.read_text())
    need(report.get("steps") == ["M460", "M461"], "wrong Material step IDs")
    need(isinstance(report.get("browser"), str) and report["browser"].startswith("Chrome/"), "missing Chrome identity")
    wide, compact = report.get("wide_light"), report.get("compact_dark_rtl")
    need(isinstance(wide, dict) and isinstance(compact, dict), "missing wide or compact report")
    need(wide.get("profile") == {"viewport": [960, 760], "dark": False, "rtl": False, "text_scale": 1}, "wide profile differs")
    need(compact.get("profile") == {"viewport": [320, 580], "dark": True, "rtl": True, "text_scale": 2, "side": "below", "caret": False}, "compact profile differs")
    need(wide.get("screenshots") == [FILES["wide_open"], FILES["wide_idle"]], "wide screenshot names differ")
    need(compact.get("screenshots") == [FILES["compact"]], "compact screenshot name differs")

    hashes = {}
    images = {
        "wide_open": read_png(root, FILES["wide_open"], [960, 760], hashes),
        "wide_idle": read_png(root, FILES["wide_idle"], [960, 760], hashes),
        "compact": read_png(root, FILES["compact"], [320, 580], hashes),
    }
    pixels = {
        "wide_open": popup_probe(images["wide_open"], wide.get("popup"), [960, 760], wide.get("surface_pixel"), "wide_open"),
        "wide_idle": popup_probe(images["wide_idle"], wide.get("popup"), [960, 760], wide.get("after_idle_pixel"), "wide_idle"),
        "compact": popup_probe(images["compact"], compact.get("popup"), [320, 580], compact.get("surface_pixel"), "compact"),
    }
    need(pixels["wide_open"]["rgb"] != pixels["compact"]["rgb"], "light and dark recorded surface colors are identical")
    need(pixels["wide_open"]["rgb"] == pixels["wide_idle"]["rgb"], "wide tooltip surface sample changed after idle")
    need(wide.get("idle_ms") == 10_000, "wide idle duration differs")
    need(wide.get("errors") == [] and compact.get("errors") == [], "recorded page errors are present")

    nonmodal = {
        "wide": ax_is_nonmodal(wide.get("ax_dialog")),
        "compact": ax_is_nonmodal(compact.get("ax_dialog")),
    }
    need(wide.get("outside_focus_allowed") is True
         and wide.get("outside_escape_focus") == "tooltip-demo-body-action",
         "wide Escape did not preserve outside keyboard focus")
    for key in ("escape_focus_restored_to", "action_focus_restored_to"):
        require_focus(wide.get(key), f"wide {key}")
    require_focus(compact.get("escape_focus_restored_to"), "compact Escape")
    need(wide.get("body_actions_after_mouse") == wide.get("actions_after_action") == 1,
         "wide mouse or rich action count differs")
    need(compact.get("body_touch_viewport") == [320, 760]
         and compact.get("body_actions_after_touch") == 1 and compact.get("actions_unchanged") == 0,
         "compact Body touch viewport or action counts differ")

    events = compact.get("trusted_touch_events")
    need(isinstance(events, list), "trusted touch events are missing")
    blank_mouse = wide.get("blank_mouse")
    blank_touch = compact.get("blank_touch")
    for coords, label in ((blank_mouse, "blank mouse"), (blank_touch, "blank touch")):
        need(isinstance(coords, list) and len(coords) == 2 and all(
            isinstance(value, (int, float)) and math.isfinite(value) for value in coords
        ), f"{label} coordinates are missing")
    downs = [event for event in events if event.get("kind") == "pointerdown" and event.get("trusted") is True]
    ups = [event for event in events if event.get("kind") == "pointerup" and event.get("trusted") is True]
    need(len(downs) == len(ups) == 2, "recorded blank and Body touch pointer events differ")

    print(json.dumps({
        "status": "PASS",
        "browser": report["browser"],
        "steps": report["steps"],
        "original_png_sha256": hashes,
        "independent_png_checks": {
            "sampled_tooltip_surface_rgb": pixels,
            "light_dark_samples_differ": True,
            "wide_sample_unchanged_after_idle": True,
            "compact_popup_within_viewport": True,
            "compact_declares_flipped_below_and_caret_disabled": True,
        },
        "recorded_test_results": {
            "nonmodal_accessibility": nonmodal,
            "focus_restore_and_outside_focus": {
                "wide_outside_focus_allowed": wide["outside_focus_allowed"],
                "wide_escape_outside": wide["outside_escape_focus"],
                "wide_escape": wide["escape_focus_restored_to"],
                "wide_action": wide["action_focus_restored_to"],
                "compact_escape": compact["escape_focus_restored_to"],
            },
            "outside_and_action_counts": {
                "wide_body_after_mouse": wide["body_actions_after_mouse"],
                "wide_action_after_enter": wide["actions_after_action"],
                "compact_body_after_touch": compact["body_actions_after_touch"],
                "compact_rich_action_unchanged": compact["actions_unchanged"],
            },
            "trusted_touch_pointerdown": len(downs),
            "trusted_touch_pointerup": len(ups),
            "blank_mouse_coordinates": blank_mouse,
            "blank_touch_coordinates": blank_touch,
            "body_touch_viewport": compact["body_touch_viewport"],
            "wide_persistent_idle_ms": wide["idle_ms"],
            "page_errors": {"wide": wide["errors"], "compact": compact["errors"]},
        },
        "not_recorded_by_M460_M461": ["Reduce Motion result", "compact anchor bounds for an independent flip calculation", "caret pixel bounds"],
        "limits": [
            "Recorded interaction and accessibility fields are audited from JSON; this reader does not send input or inspect a live browser.",
            "RGB checks prove that the saved PNG contains the test-recorded surface sample at its popup probe. They do not independently read the Material theme or prove input behavior.",
            "Caret absence and below placement are read from saved fields. The JSON has no caret or anchor bounds for a separate pixel geometry check.",
        ],
    }, indent=2))


if __name__ == "__main__":
    main()

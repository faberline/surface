#!/usr/bin/env python3
"""Read and verify pinned Native Radio receipts without launching an app."""
import argparse
import hashlib
import importlib.util
import json
import math
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / "carousel-audit/matrix"
sys.path.insert(0, str(MATRIX / "tools"))
from gallery_transport import read_png, require
from native_runtime import digest
from render_helpers import layout, node

ACTUAL = {
    "commit": "f85687dd4c135b323a12af4d36e2ea84c63f72e1",
    "tree": "f605ee07d1807e421a19a32281a1dff0f96e05cd",
    "parent": "1a63eaf0bf8ae1c6200522f400fc5711f0b69e64",
    "manifest_sha256": "7cad89a766368ae3eba76175f651dd4de4f7d63c947d8fdd4d92941e9a177185",
    "source_files": 801,
}
PREVIEW_PINS = {
    "native": {
        "commit": "7f136de0b296795a927aa1bcd915814a3f7f3425",
        "tree": "e7b1fc91c0e2da30215131299ac2243f20c706a3",
        "parent": "cc03c1c9a64b1448a1f72bf7327e63c6e1d05ab9",
        "source_manifest_sha256": "ef2cb051cc8bbde21b3dbf0d38e8d2fa2ea36ae9f4c91375fcd88d0de76f5bde",
        "source_files": 799,
        "gallery_sha256": "60232ab0b492aa39762a4a46bf8aee7eb27eedacfcf52b3fc87e10bb5588ae42",
        "cli_sha256": "1ce468be3393f452ce84c5fdc405d5efb8c29341baa8285a89197834efc631b8",
    },
    "forced": {
        "commit": "d267394b6fd87a033b5f63a6fcf8d898d1ad328e",
        "tree": "7057133cb033a63832f50c21920ba2e9013c703e",
        "parent": "6935867f090e6851cca5a169b5870a07a58a9310",
        "source_manifest_sha256": "79de355e5895bf53f4b9b4cc90d8479b99b36ba0c014e29b9fc90a20470c2ffa",
        "source_files": 801,
        "gallery_sha256": "cbf1ffd8483fcf34ee48956abda3b99e7861e7e4cee1eeb13c2b15c0fcc29412",
        "cli_sha256": "6f1a34dbb2de0b4f90625588dcf0f6b8a37a058fd90a73229bbf5020e45de872",
    },
}
NAMES = {
    "radio-demo-daily": "每天",
    "radio-demo-locked": "即時通知",
    "radio-demo-weekly": "每週一通知",
    "radio-demo-monthly": "每月",
}
OPTIONS = tuple(NAMES)
GROUP = "radio-demo-frequency"
WEEKLY = "radio-demo-weekly"
LOCKED = "radio-demo-locked"
PALETTE = {
    "canvas": {"background": [248, 247, 250, 255], "foreground": [28, 23, 38, 255]},
    "selected_item": {"background": [63, 24, 97, 255], "foreground": [237, 239, 254, 255]},
    "disabled_text": [119, 56, 71, 255],
    "radio_selected_item": {"background": [106, 50, 142, 255],
                             "foreground": [255, 250, 255, 255]},
}


def git(source, *args):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(source), *args],
                                  text=True).strip()


def check_source(source, manifest):
    require(git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
            == [ACTUAL["commit"], ACTUAL["tree"], ACTUAL["parent"]],
            "actual candidate commit/tree/parent differs")
    require(not git(source, "status", "--porcelain", "--untracked-files=all"),
            "actual source checkout is dirty")
    require(digest(manifest) == ACTUAL["manifest_sha256"], "actual manifest SHA-256 differs")
    rows = {}
    for line in manifest.read_text().splitlines():
        fields = line.split("  ", 1)
        require(len(fields) == 2, "invalid source manifest line")
        sha, name = fields
        path = Path(name)
        require(re.fullmatch(r"[0-9a-f]{64}", sha) and not path.is_absolute()
                and ".." not in path.parts and name not in rows,
                "unsafe or duplicate source manifest row")
        rows[name] = sha
    tracked = [name for name in git(source, "ls-files", "-z").split("\0") if name]
    require(sorted(rows) == sorted(tracked) and len(rows) == ACTUAL["source_files"],
            "manifest does not cover exactly 801 tracked paths")
    for name, sha in rows.items():
        path = source / name
        require(path.is_file() and not path.is_symlink() and digest(path) == sha,
                "source file differs from manifest: " + name)
    return {"commit": ACTUAL["commit"], "tree": ACTUAL["tree"], "parent": ACTUAL["parent"],
            "manifest_sha256": ACTUAL["manifest_sha256"], "source_files": len(rows)}


def read_report(path):
    report_path = path / "report.json" if path.is_dir() else path
    require(report_path.is_file() and not report_path.is_symlink(), "receipt report is missing")
    return report_path.parent.resolve(), json.loads(report_path.read_text())


def check_evidence_pins(report, kind, preview):
    pins = report.get("pins")
    require(isinstance(pins, dict), kind + " receipt has no source pins")
    expected = PREVIEW_PINS[kind] if preview else {
        "commit": ACTUAL["commit"], "tree": ACTUAL["tree"], "parent": ACTUAL["parent"],
        "source_manifest_sha256": ACTUAL["manifest_sha256"], "source_files": ACTUAL["source_files"],
    }
    for key, value in expected.items():
        require(pins.get(key) == value, kind + " receipt pin mismatch: " + key)
    for key in ("gallery_sha256", "cli_sha256"):
        require(re.fullmatch(r"[0-9a-f]{64}", pins.get(key, "")) is not None,
                kind + " receipt is missing a binary digest: " + key)
    return pins


def safe_file(folder, name):
    require(isinstance(name, str) and name and Path(name).name == name,
            "receipt filename is not a basename")
    path = folder / name
    require(path.is_file() and not path.is_symlink(), "receipt file missing or unsafe: " + name)
    return path


def verify_transport(folder, screenshot, expected_size, label):
    require(screenshot.get("format") == "png" and screenshot.get("scale") == 1.0,
            label + " screenshot metadata differs")
    require([screenshot.get("width"), screenshot.get("height")] == list(expected_size),
            label + " screenshot dimensions differ")
    transports = screenshot.get("transport_pngs")
    require(isinstance(transports, dict) and set(transports) == {"Page.screenshot", "CLI", "MCP"},
            label + " does not record all three screenshot transports")
    payloads, hashes = {}, {}
    for transport in ("CLI", "Page.screenshot", "MCP"):
        record = transports[transport]
        path = safe_file(folder, record.get("name"))
        value = path.read_bytes()
        sha = hashlib.sha256(value).hexdigest()
        require(sha == record.get("sha256"), label + " file hash mismatch: " + transport)
        payloads[transport], hashes[transport] = value, sha
    cli_record = transports["CLI"]
    require(screenshot.get("name") == cli_record.get("name")
            and screenshot.get("sha256") == hashes["CLI"], label + " CLI record mismatch")
    require(payloads["CLI"] == payloads["Page.screenshot"] == payloads["MCP"],
            label + " transport PNG bytes differ")
    width, height, rows = read_png(payloads["CLI"])
    require([width, height] == list(expected_size), label + " decoded PNG dimensions differ")
    return rows, {name: hashes[name] for name in ("CLI", "Page.screenshot", "MCP")}


def frame_file(folder, name):
    path = safe_file(folder, name)
    return json.loads(path.read_text())


def pixel(rows, x, y):
    x, y = int(x), int(y)
    require(0 <= y < len(rows) and 0 <= x < len(rows[y]) // 4, "PNG sample outside image")
    return list(rows[y][x * 4:x * 4 + 4])


def color_region(rows, bounds, expected, kind, stroke_width=0.0, radius=0.0):
    x, y, width, height = (bounds[key] for key in ("x", "y", "width", "height"))
    cx, cy, outer = x + width / 2, y + height / 2, min(width, height) / 2
    target = outer - stroke_width / 2 if kind == "stroke" else radius
    band, matches = 0.85, 0
    for py in range(max(0, math.floor(y)), min(len(rows), math.ceil(y + height))):
        for px in range(max(0, math.floor(x)), min(len(rows[0]) // 4, math.ceil(x + width))):
            distance = math.hypot(px + .5 - cx, py + .5 - cy)
            inside = abs(distance - target) <= band if kind == "stroke" else abs(distance - radius) <= band
            if inside and pixel(rows, px, py) == expected:
                matches += 1
    return matches


def verify_radio_semantics(frame, selected_id, focus_id, label):
    require(frame.get("interaction", {}).get("focused") == focus_id,
            label + " recorded focus differs")
    group = node(frame, GROUP)
    require(group.get("role", "").lower() == "radiogroup" and group.get("name") == "通知頻率",
            label + " named radio group differs")
    result = []
    for stable_id in OPTIONS:
        item = node(frame, stable_id)
        require(item.get("role", "").lower() == "radio"
                and item.get("name") == NAMES[stable_id], label + " Radio semantics differ: " + stable_id)
        wanted = stable_id == selected_id
        require(item.get("checked") is wanted and item.get("disabled") is (stable_id == LOCKED),
                label + " checked or disabled state differs: " + stable_id)
        option = layout(frame, stable_id)
        bounds, clip = option["bounds"], option["clip"]
        require(bounds["width"] >= 48 and bounds["height"] >= 48,
                label + " target is below 48 dp: " + stable_id)
        require(bounds["x"] >= clip["x"] - .5 and bounds["y"] >= clip["y"] - .5
                and bounds["x"] + bounds["width"] <= clip["x"] + clip["width"] + .5
                and bounds["y"] + bounds["height"] <= clip["y"] + clip["height"] + .5,
                label + " option is clipped: " + stable_id)
        label_node = node(frame, stable_id + "-label")
        require(label_node.get("role", "").lower() == "text"
                and isinstance(label_node.get("text"), str) and label_node["text"].strip(),
                label + " visible supporting label is missing")
        label_bounds = layout(frame, stable_id + "-label")["bounds"]
        require(label_bounds["width"] > 0 and label_bounds["height"] > 0,
                label + " supporting label has no layout")
        result.append({"id": stable_id, "checked": wanted, "disabled": stable_id == LOCKED,
                       "bounds": bounds, "supporting_label_bounds": label_bounds})
    return result


def normal_captures(folder, report):
    cases = report.get("cases")
    require(isinstance(cases, list) and [c.get("profile") for c in cases]
            == ["wide-light-ltr", "compact-dark-rtl-200"], "Native profile inventory differs")
    expected_captures = {
        "wide-light-ltr": {
            "selected_focused": ("wide-selected-focused", "radio-demo-weekly", "radio-demo-weekly", [960, 804]),
            "monthly": ("wide-monthly-selected", "radio-demo-monthly", "radio-demo-monthly", [960, 804]),
            "daily": ("wide-daily-selected", "radio-demo-daily", "radio-demo-daily", [960, 804]),
            "horizontal": ("wide-horizontal", "radio-demo-weekly", "radio-demo-layout", [960, 804]),
        },
        "compact-dark-rtl-200": {
            "selected_long_label": ("compact-selected-long-label", "radio-demo-weekly", "radio-demo-weekly", [320, 640]),
        },
    }
    result = []
    for case in cases:
        name = case["profile"]
        require(case.get("process_exited") is True and case.get("window_errors") == []
                and case.get("window_samples") and all(n == 0 for n in case["window_samples"]),
                "Native process/window guard missing or failed: " + name)
        require(case.get("viewport") == expected_captures[name][next(iter(expected_captures[name]))][3],
                "Native viewport differs: " + name)
        captures = case.get("captures")
        require(isinstance(captures, dict) and set(captures) == set(expected_captures[name]),
                "Native capture set differs: " + name)
        case_dir = folder / name
        checked = []
        for key, (frame_stem, selected_id, focus_id, size) in expected_captures[name].items():
            entry = captures[key]
            shot = entry.get("screenshot", {})
            rows, transport_hashes = verify_transport(case_dir, shot, size, name + "/" + key)
            require(entry.get("frame") == frame_stem + ".json", "Native frame filename differs")
            frame = frame_file(case_dir, entry.get("frame"))
            options = verify_radio_semantics(frame, selected_id, focus_id, name + "/" + key)
            require(shot.get("name") == frame_stem + ".png", "Native screenshot name differs")
            ring = layout(frame, selected_id + "-ring")["bounds"]
            dot = layout(frame, selected_id + "-dot")["bounds"]
            ring_style = node(frame, selected_id + "-ring")["style"]
            dot_style = node(frame, selected_id + "-dot")["style"]
            dot_center = pixel(rows, dot["x"] + dot["width"] / 2, dot["y"] + dot["height"] / 2)
            require(dot_center == dot_style["background"], "Native selected dot PNG pixel differs")
            stroke = color_region(rows, ring, ring_style["border_color"], "stroke",
                                  stroke_width=ring_style["border_width"])
            require(stroke >= 8, "Native selected radio ring has too few exact border pixels")
            checked.append({"capture": key, "focus": focus_id, "selected": selected_id, "options": options,
                            "dot_center_rgba": dot_center, "ring_stroke_exact_pixels": stroke,
                            "transports": transport_hashes})
        result.append({"profile": name, "captures": checked,
                       "focus_after_shift_tab": case.get("focus_after_shift_tab")})
    return result


def forced_profiles(folder, report):
    profiles = report.get("profiles")
    expected = ["wide-light-field-pair", "compact-dark-rtl-200-field-pair",
                "wide-light-radio-selected-pair", "compact-dark-rtl-200-radio-selected-pair"]
    require(isinstance(profiles, list) and [x.get("profile") for x in profiles] == expected,
            "Forced Colors profile inventory differs")
    require(report.get("status") == "PASS", "Forced Colors receipt did not record PASS")
    result = []
    for case in profiles:
        name = case["profile"]
        compact = name.startswith("compact-")
        variant = "radio-selected-pair" if name.endswith("radio-selected-pair") else "field-pair"
        expected_size = [320, 640] if compact else [960, 804]
        require(case.get("viewport") == expected_size and case.get("focus") == WEEKLY
                and case.get("process_exited") is True and case.get("window_errors") == []
                and case.get("window_samples") and all(n == 0 for n in case["window_samples"]),
                "Forced Colors viewport/focus/window/process evidence differs: " + name)
        require(case.get("requested_compact_theme_rtl_200") is compact,
                "Forced Colors compact profile declaration differs: " + name)
        require(case.get("injected_palette") == "Gallery --forced-colors " + variant,
                "Forced Colors variant declaration differs: " + name)
        case_dir = folder / name
        capture = case.get("capture", {})
        expected_png = ("compact-dark-rtl-200-weekly-focused.png" if compact
                        else "wide-weekly-focused.png")
        require(capture.get("name") == expected_png
                and case.get("raw_frame") == "raw-frame-before-assertions.json"
                and case.get("raw_diagnostics") == "raw-paint-diagnostics-before-assertions.json",
                "Forced Colors raw evidence filenames differ: " + name)
        rows, transport_hashes = verify_transport(case_dir, capture, expected_size, name)
        frame = frame_file(case_dir, case.get("raw_frame"))
        options = verify_radio_semantics(frame, WEEKLY, WEEKLY, name)
        selected_ring = layout(frame, WEEKLY + "-ring")["bounds"]
        selected_dot = layout(frame, WEEKLY + "-dot")["bounds"]
        disabled_ring = layout(frame, LOCKED + "-ring")["bounds"]
        focus_ring = layout(frame, WEEKLY + "-focus-ring")["bounds"]
        ring_style = node(frame, WEEKLY + "-ring")["style"]
        dot_style = node(frame, WEEKLY + "-dot")["style"]
        disabled_style = node(frame, LOCKED + "-ring")["style"]
        disabled_label = node(frame, LOCKED + "-label")["style"]["foreground"]
        focus_style = node(frame, WEEKLY + "-focus-ring")["style"]
        if variant == "field-pair":
            ring_color = PALETTE["canvas"]["foreground"]
            dot_color = PALETTE["canvas"]["foreground"]
            fill_color = PALETTE["selected_item"]["background"]
            require(ring_style["background"][3] == 0, "fallback ring fill must remain transparent")
        else:
            ring_color = PALETTE["radio_selected_item"]["background"]
            dot_color = PALETTE["radio_selected_item"]["foreground"]
            fill_color = ring_color
            require(ring_style["background"] == ring_color, "SelectedItem ring fill differs")
        dot_center = pixel(rows, selected_dot["x"] + selected_dot["width"] / 2,
                           selected_dot["y"] + selected_dot["height"] / 2)
        require(ring_style["border_color"] == ring_color and dot_style["background"] == dot_color
                and dot_center == dot_color, "Forced Colors selected radio style/pixel differs")
        fill_pixels = color_region(rows, selected_ring, fill_color, "fill", radius=6.5)
        ring_pixels = color_region(rows, selected_ring, ring_color, "stroke",
                                   stroke_width=ring_style["border_width"])
        disabled_pixels = color_region(rows, disabled_ring, PALETTE["disabled_text"], "stroke",
                                       stroke_width=disabled_style["border_width"])
        focus_pixels = color_region(rows, focus_ring, PALETTE["canvas"]["foreground"], "stroke",
                                    stroke_width=focus_style["border_width"])
        require((fill_pixels >= 8 if variant == "radio-selected-pair" else fill_pixels == 0)
                and ring_pixels >= 8, "Forced Colors selected ring PNG pixels differ")
        require(disabled_style["border_color"] == PALETTE["disabled_text"]
                and disabled_label == PALETTE["disabled_text"] and disabled_pixels >= 8,
                "Forced Colors disabled GrayText pixels differ")
        require(focus_style["border_width"] >= 3
                and focus_style["border_color"] == PALETTE["canvas"]["foreground"]
                and focus_pixels >= 8, "Forced Colors focus stroke pixels differ")
        diagnostics_path = safe_file(case_dir, case.get("raw_diagnostics"))
        diagnostics = json.loads(diagnostics_path.read_text())
        require(diagnostics.get("variant") == variant
                and diagnostics.get("selected", {}).get("dot_center_rgba") == dot_center
                and diagnostics.get("selected", {}).get("ring_fill_pixels", {}).get("matching_pixels") == fill_pixels,
                "saved Forced Colors paint diagnostics disagree with independent PNG samples")
        result.append({"profile": name, "variant": variant, "options": options,
                       "dot_center_rgba": dot_center, "selected_ring_fill_pixels": fill_pixels,
                       "selected_ring_stroke_pixels": ring_pixels,
                       "disabled_ring_stroke_pixels": disabled_pixels,
                       "focus_stroke_pixels": focus_pixels, "transports": transport_hashes})
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--native-receipt", type=Path, required=True,
                        help="directory containing report.json from radio-qualification-run-native.py")
    parser.add_argument("--forced-receipt", type=Path, required=True,
                        help="directory containing report.json from radio-audit/run-native-forced.py")
    parser.add_argument("--out", type=Path,
                        help="optional JSON output under receipts/radio-native-reader-*.json")
    parser.add_argument("--offline-preview-inputs", action="store_true",
                        help="accept only the two pinned older preview receipts for reader smoke; never qualification")
    args = parser.parse_args()
    args.source = args.source.resolve(strict=True)
    args.manifest = args.manifest.resolve(strict=True)
    args.native_receipt = args.native_receipt.resolve(strict=True)
    args.forced_receipt = args.forced_receipt.resolve(strict=True)
    source_pins = check_source(args.source, args.manifest)
    native_dir, native = read_report(args.native_receipt)
    forced_dir, forced = read_report(args.forced_receipt)
    native_pins = check_evidence_pins(native, "native", args.offline_preview_inputs)
    forced_pins = check_evidence_pins(forced, "forced", args.offline_preview_inputs)
    require(native.get("limits") and forced.get("limits"), "receipt limits are missing")
    native_result = normal_captures(native_dir, native)
    forced_result = forced_profiles(forced_dir, forced)
    report = {
        "status": "PREVIEW_ONLY" if args.offline_preview_inputs else "PASS",
        "qualification_eligible": not args.offline_preview_inputs,
        "source": source_pins,
        "native_receipt_pins": native_pins,
        "forced_receipt_pins": forced_pins,
        "native_profiles": native_result,
        "forced_colors_profiles": forced_result,
        "limits": [
            "Native injected palette receipts do not prove host operating system palette delivery.",
            "Saved DOM and headless key input do not prove spoken screen-reader output or physical input.",
            "Binary SHA values are read from the pinned runner receipt; this reader does not rebuild or launch either binary.",
            "Offline preview mode checks old saved artifacts only and cannot qualify the exact actual candidate.",
        ],
    }
    if args.out:
        args.out = args.out.resolve()
        require(args.out.parent == ROOT / "receipts" and args.out.name.startswith("radio-native-reader-")
                and args.out.suffix == ".json" and not args.out.exists(),
                "output must be a fresh radio-native-reader-*.json under receipts")
        args.out.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print(json.dumps(report, ensure_ascii=False, separators=(",", ":")))


if __name__ == "__main__":
    main()

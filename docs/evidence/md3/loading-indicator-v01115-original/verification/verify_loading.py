#!/usr/bin/env python3
"""Verify original Loading Indicator M465/M466 Browser artifacts offline."""

import argparse
import hashlib
import json
import math
from pathlib import Path, PurePosixPath
import re
import sys

from png_reader import read_png


DETERMINATE_REPORT = "browser-material-loading-determinate.json"
PULL_REPORT = "browser-material-loading-pull-refresh.json"
DETERMINATE_PNGS = tuple(f"material-loading-determinate-{p}.png" for p in (10, 50, 90))
PULL_PNGS = ("material-loading-pull-below.png", "material-loading-pull-busy.png")
ORIGINALS = (DETERMINATE_REPORT, PULL_REPORT) + DETERMINATE_PNGS + PULL_PNGS
PAGE_WIDTH = 960
PAGE_HEADER = 44
DETERMINATE_VIEW_HEIGHT = 820
PULL_VIEW_HEIGHT = 804
GRID = 48
INK_TOLERANCE = 8
BACKGROUND = [253, 247, 255]
VARIANTS = (
    ("loading-determinate-default", "主題預設 · 無容器", [101, 85, 143], None),
    ("loading-determinate-default-custom", "自訂色 · 無容器", [0, 104, 116], None),
    ("loading-determinate-contained", "主題預設 · 含容器", [32, 16, 71], [233, 221, 255]),
    ("loading-determinate-contained-custom", "自訂色 · 含容器", [232, 255, 248], [0, 77, 64]),
)


def need(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def safe_file(root, name):
    path = root / name
    need(not path.is_symlink() and path.is_file(), "required original artifact is missing: " + name)
    need(path.resolve().is_relative_to(root.resolve()), "artifact escaped its root: " + name)
    return path


def close_number(actual, expected, tolerance=0.0001):
    return (isinstance(actual, (int, float)) and not isinstance(actual, bool)
            and math.isfinite(actual) and abs(actual - expected) <= tolerance)


def rect(value, label):
    need(isinstance(value, list) and len(value) == 4
         and all(isinstance(x, (int, float)) and math.isfinite(x) for x in value),
         label + " must be a finite [x, y, width, height] rectangle")
    x, y, width, height = value
    need(width > 0 and height > 0, label + " has no area")
    return value


class Screenshot:
    def __init__(self, path):
        data = path.read_bytes()
        self.sha256 = sha(data)
        self.width, self.height, self.rows = read_png(data)
        need(self.width in (PAGE_WIDTH, PAGE_WIDTH * 2), "unexpected Browser PNG width")
        self.scale = self.width / PAGE_WIDTH
        need(self.scale in (1, 2), "unexpected Browser screenshot scale")

    def pixel_css(self, x, y):
        px = math.floor(x * self.scale)
        py = math.floor(y * self.scale)
        need(0 <= px < self.width and 0 <= py < self.height,
             "recorded CSS sample is outside the original PNG")
        offset = px * 4
        return list(self.rows[py][offset:offset + 3])


def color_distance(left, right):
    return sum(abs(int(a) - int(b)) for a, b in zip(left, right, strict=True))


def sample_canvas(image, x, y):
    return image.pixel_css(x, PAGE_HEADER + y)


def png_dimensions(image, view_height, name):
    expected = (PAGE_HEADER + view_height) * image.scale
    need(image.height == expected, name + " height differs from the source viewport")


def report_file(root, name):
    path = safe_file(root, name)
    try:
        value = json.loads(path.read_text())
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError(name + " is not valid JSON") from error
    need(isinstance(value, dict), name + " must contain one JSON object")
    return value, path


def verify_sha_manifest(path, actual):
    if path is None:
        return None
    path = Path(path).resolve(strict=True)
    entries = {}
    for line in path.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        need(match is not None, "SHA256SUMS row is malformed")
        relative = PurePosixPath(match[2])
        need(not relative.is_absolute() and ".." not in relative.parts
             and "\\" not in match[2], "SHA256SUMS path is unsafe")
        basename = relative.name
        need(basename not in entries, "SHA256SUMS has ambiguous original basenames")
        entries[basename] = match[1]
    for name, digest in actual.items():
        need(entries.get(name) == digest, "original SHA does not match SHA256SUMS: " + name)
    return {name: entries[name] for name in actual}


def mask(image, bounds, ink):
    x, y, width, height = rect(bounds, "indicator allocation")
    center_x, center_y = x + width / 2, y + height / 2
    hit = []
    box = [GRID, GRID, 0, 0]
    for row in range(GRID):
        for column in range(GRID):
            u = (column + 0.5) / GRID - 0.5
            v = (row + 0.5) / GRID - 0.5
            sample = sample_canvas(image, center_x + u * width, center_y + v * height)
            found = color_distance(sample, ink) <= INK_TOLERANCE
            hit.append(found)
            if found:
                box[0] = min(box[0], column)
                box[1] = min(box[1], row)
                box[2] = max(box[2], column + 1)
                box[3] = max(box[3], row + 1)
    coverage = sum(hit)
    need(coverage >= 240 and box[0] >= 3 and box[1] >= 3
         and box[2] <= GRID - 3 and box[3] <= GRID - 3,
         "actual PNG indicator ink is absent or clipped")
    return {"bits": hit, "coverage": coverage, "ink_box": box}


def verify_determinate(root, pngs):
    report, _ = report_file(root, DETERMINATE_REPORT)
    need(report.get("profile") == "wide-light", "determinate report profile differs")
    need(isinstance(report.get("browser"), str) and report["browser"],
         "determinate report has no browser identity")
    need(report.get("focus_restored_to") == "loading-determinate-show"
         and report.get("errors") == [], "determinate focus return or error report differs")
    states = report.get("states")
    need(isinstance(states, list) and [state.get("percent") for state in states] == [10, 50, 90],
         "determinate reports must contain 10%, 50%, and 90% states in order")
    all_masks = {variant[0]: [] for variant in VARIANTS}
    stable_bounds = {}
    checked_values = 0
    for state, filename in zip(states, DETERMINATE_PNGS, strict=True):
        need(state.get("capture") == filename, "determinate capture name differs")
        image = pngs[filename]
        png_dimensions(image, DETERMINATE_VIEW_HEIGHT, filename)
        variants = state.get("variants")
        need(isinstance(variants, list) and len(variants) == len(VARIANTS),
             "each progress state must report all four indicator variants")
        by_id = {item.get("id"): item for item in variants if isinstance(item, dict)}
        need(set(by_id) == {variant[0] for variant in VARIANTS},
             "determinate variant identity differs")
        value = state["percent"] / 100
        for identifier, name, ink, container in VARIANTS:
            item = by_id[identifier]
            need(item.get("name") == name and close_number(item.get("value"), value),
                 "determinate accessible name or value differs: " + identifier)
            proxy = item.get("proxy")
            need(isinstance(proxy, dict) and proxy.get("label") == name
                 and proxy.get("tab") == -1 and proxy.get("min") == "0" and proxy.get("max") == "1"
                 and close_number(float(proxy.get("now", "nan")), value),
                 "read-only progress proxy range or focus differs: " + identifier)
            need(item.get("ax_node") not in (None, ""),
                 "report has no Chrome AX node reference: " + identifier)
            body = rect(item.get("bounds"), identifier + " outer bounds")
            active = rect(item.get("active"), identifier + " active bounds")
            need(all(abs(dimension - 48) < 0.2 for dimension in body[2:])
                 and all(abs(dimension - 38) < 0.2 for dimension in active[2:])
                 and abs((active[0] + 19) - (body[0] + 24)) < 0.4
                 and abs((active[1] + 19) - (body[1] + 24)) < 0.4,
                 "48:48 / 38:38 indicator geometry differs: " + identifier)
            prior = stable_bounds.setdefault(identifier, (body, active))
            need(prior == (body, active), "indicator layout moved between progress states")
            expected_top = container if container is not None else BACKGROUND
            top = sample_canvas(image, body[0] + 24, body[1] + 3)
            corner = sample_canvas(image, body[0] + 2, body[1] + 2)
            need(color_distance(top, expected_top) <= INK_TOLERANCE
                 and color_distance(corner, BACKGROUND) <= INK_TOLERANCE,
                 "actual PNG container or corner color differs: " + identifier)
            need(item.get("top") == top and item.get("corner") == corner
                 and item.get("ink") == ink,
                 "reported paint samples differ from the original PNG: " + identifier)
            actual_mask = mask(image, body, ink)
            recorded_mask = item.get("mask")
            need(isinstance(recorded_mask, dict)
                 and recorded_mask.get("coverage") == actual_mask["coverage"]
                 and recorded_mask.get("ink_box") == actual_mask["ink_box"],
                 "reported ink mask differs from original pixels: " + identifier)
            all_masks[identifier].append(actual_mask["bits"])
            checked_values += 1
    for identifier, masks in all_masks.items():
        for before, after in zip(masks, masks[1:]):
            need(sum(left != right for left, right in zip(before, after, strict=True)) >= 10,
                 "actual contour pixels did not change with progress: " + identifier)
    return {"browser": report["browser"], "progress_states": [10, 50, 90],
            "named_progress_samples": checked_values,
            "focus_restored_to": report["focus_restored_to"],
            "image_dimensions": {name: [pngs[name].width, pngs[name].height]
                                 for name in DETERMINATE_PNGS},
            "capture_sha256": {name: pngs[name].sha256 for name in DETERMINATE_PNGS}}


def ax_value(value):
    if isinstance(value, dict) and "value" in value:
        return value["value"]
    return value


def verify_pull(root, pngs, browser):
    report, _ = report_file(root, PULL_REPORT)
    need(report.get("profile") == "wide-light" and report.get("browser") == browser,
         "pull-refresh report profile or browser differs")
    need(report.get("focus_restored_to") == "loading-pull-refresh-show"
         and report.get("errors") == [], "pull-refresh focus return or error report differs")
    handle = rect(report.get("handle"), "pull-refresh handle")
    need(handle[0] >= 0 and handle[1] >= 0 and handle[0] + handle[2] <= PAGE_WIDTH
         and handle[1] + handle[3] <= PULL_VIEW_HEIGHT and handle[3] >= 72,
         "pull-refresh handle is not visibly sized inside the captured view")
    for key, expected_name, expected_value in (
        ("below", "下拉進度", 0.5), ("threshold", "下拉進度", 1.0),
        ("busy", "重新整理中", None), ("keyboard_busy", "重新整理中", None),
    ):
        item = report.get(key)
        need(isinstance(item, dict) and item.get("name") == expected_name
             and item.get("node_id") not in (None, ""),
             "pull-refresh named accessibility sample differs: " + key)
        value = ax_value(item.get("value"))
        if expected_value is None:
            need(value is None, "busy pull-refresh state must be indeterminate: " + key)
        else:
            need(close_number(value, expected_value, 0.02),
                 "pull-refresh progress value differs: " + key)
    need(report.get("requests_after_touch") == 1 and report.get("requests_final") == 2,
         "touch and keyboard refresh request counts differ")
    events = report.get("events")
    need(isinstance(events, list), "trusted pointer events are missing")
    observed = {(item.get("type"), item.get("trusted"), item.get("pointerType"))
                for item in events if isinstance(item, dict)}
    for kind in ("pointerdown", "pointermove", "pointerup"):
        need((kind, True, "touch") in observed, "trusted emulated touch event is missing: " + kind)
    for name in PULL_PNGS:
        png_dimensions(pngs[name], PULL_VIEW_HEIGHT, name)
    return {"profile": report["profile"], "handle": handle,
            "named_progress_samples": 4,
            "requests_after_touch": 1, "requests_final": 2,
            "trusted_emulated_touch_events": ["pointerdown", "pointermove", "pointerup"],
            "focus_restored_to": report["focus_restored_to"],
            "image_dimensions": {name: [pngs[name].width, pngs[name].height]
                                 for name in PULL_PNGS},
            "capture_sha256": {name: pngs[name].sha256 for name in PULL_PNGS}}


def verify_run_observation(folder, expected_steps):
    observation_path = folder / "headless-window-observation.json"
    focused_path = folder / "focused-result.json"
    for path in (observation_path, focused_path):
        need(not path.is_symlink() and path.is_file(), "runner observation is incomplete")
    observation = json.loads(observation_path.read_text())
    focused = json.loads(focused_path.read_text())
    steps = observation.get("actual_steps")
    require_tail = ["M465", "M466"]
    need(observation.get("status") == "PASS" and observation.get("exit_status") == 0
         and observation.get("case_pass") is True
         and observation.get("actual_step_count") == expected_steps
         and isinstance(steps, list) and len(steps) == expected_steps
         and len(set(steps)) == expected_steps
         and steps[-2:] == require_tail,
         "full Material runner count, status, or Loading tail differs")
    if expected_steps == 457:
        need("M464" not in steps, "457-step preview unexpectedly includes M464")
    else:
        need(steps.count("M464") == 1, "458-step formal registry must retain M464 once")
    need(observation.get("visible_owned_windows") == []
         and observation.get("remaining_observed_processes") == []
         and observation.get("window_samples", 0) > 0,
         "runner did not prove a window-free clean exit")
    source_commit = observation.get("inputs", {}).get("source_commit")
    need(isinstance(source_commit, str) and re.fullmatch(r"[0-9a-f]{40}", source_commit),
         "runner source commit is missing")
    need(focused.get("status") == "PASS" and focused.get("passed") is True
         and focused.get("source_commit") == source_commit and focused.get("steps") == steps
         and focused.get("checks", 0) > 0
         and focused.get("visible_owned_windows") == []
         and focused.get("remaining_observed_processes") == [],
         "focused runner receipt differs from window observation")
    guards = focused.get("chrome_guard_events")
    need(isinstance(guards, list) and len(guards) == 1 and guards[0].get("allowed") is True
         and guards[0].get("role") == "chrome-primary"
         and focused.get("chrome_primary_samples", 0) > 0
         and focused.get("window_samples", 0) > 0,
         "runner did not record one allowed guarded Chrome process")
    return {"status": "PASS", "source_commit": source_commit,
            "material_steps": expected_steps, "checks": focused["checks"],
            "last_steps": require_tail, "no_visible_windows": True,
            "no_process_survivors": True}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=Path, required=True,
                        help="directory containing the original M465/M466 reports and PNGs")
    parser.add_argument("--sha256sums", type=Path,
                        help="optional original archive SHA256SUMS file")
    parser.add_argument("--runner-observation-dir", type=Path,
                        help="optional exact runner output with both summary JSON files")
    parser.add_argument("--expected-material-steps", type=int, choices=(457, 458),
                        help="required with runner observations: preview 457 or formal 458")
    args = parser.parse_args()
    artifacts = args.artifacts.resolve(strict=True)
    need(artifacts.is_dir() and not artifacts.is_symlink(), "artifact root must be a real directory")
    need((args.runner_observation_dir is None) == (args.expected_material_steps is None),
         "provide both runner observations and expected Material step count, or neither")
    originals = {}
    for name in ORIGINALS:
        path = safe_file(artifacts, name)
        originals[name] = sha(path.read_bytes())
    expected = verify_sha_manifest(args.sha256sums, originals)
    images = {name: Screenshot(safe_file(artifacts, name))
              for name in DETERMINATE_PNGS + PULL_PNGS}
    determinate = verify_determinate(artifacts, images)
    pull = verify_pull(artifacts, images, determinate["browser"])
    runner = None
    if args.runner_observation_dir is not None:
        runner = verify_run_observation(args.runner_observation_dir.resolve(strict=True),
                                        args.expected_material_steps)
    result = {
        "status": "PASS_LOADING_COMPONENT_ARTIFACTS",
        "artifact_files": list(ORIGINALS),
        "source_originals_sha256": originals,
        "sha256sums_verified": expected is not None,
        "determinate": determinate,
        "pull_refresh": pull,
        "full_material_run": runner,
        "limits": [
            "Component reports and original PNGs were checked; without runner observations this does not prove a full Material run.",
            "Browser reports do not prove native platform rendering or physical touch.",
            "CDP touch was emulated and does not prove physical-device input.",
            "Reports retain selected AX names, values, and node IDs, not full AX trees or spoken output.",
            "Chrome AX node identifiers are recorded per scenario and are not compared across progress updates.",
        ],
    }
    print(json.dumps(result, indent=2, sort_keys=True, ensure_ascii=False))


if __name__ == "__main__":
    try:
        main()
    except Exception as error:
        print("FAIL: Loading Indicator original Browser artifacts did not match the M465/M466 checks.",
              file=sys.stderr)
        detail = "input file could not be read" if isinstance(error, OSError) else str(error)
        print(type(error).__name__ + ": " + detail, file=sys.stderr)
        raise SystemExit(1)

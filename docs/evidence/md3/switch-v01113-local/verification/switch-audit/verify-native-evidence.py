#!/usr/bin/env python3
"""Independently verify sealed Switch Native and optional direct-Metal receipts.

The normal, forced-color, and direct-motion runs may use different source
snapshots. Each source is checked and reported as its own exact pin group.
Use --require-identical-source only when all supplied runs must share one pin.
This reader is offline and never launches an application.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
TOOLS = ROOT / "carousel-audit/matrix/tools"
sys.path.insert(0, str(TOOLS))
from gallery_transport import read_png

SHOW = "switch-demo-show"
PLAIN, SELECTED_ICON, BOTH_ICONS, DISABLED_OFF, DISABLED_ON = (
    "switch-demo-plain", "switch-demo-selected-icon", "switch-demo-both-icons",
    "switch-demo-disabled-off", "switch-demo-disabled-on",
)
IDS = (PLAIN, SELECTED_ICON, BOTH_ICONS, DISABLED_OFF, DISABLED_ON)
NAMES = {
    PLAIN: "通知", SELECTED_ICON: "相機", BOTH_ICONS: "行動網路同步",
    DISABLED_OFF: "位置存取", DISABLED_ON: "自動備份",
}
NORMAL_PROFILES = {
    "wide-light-ltr": ([960, 804], False, False, 1),
    "compact-dark-rtl-200": ([320, 960], True, True, 2),
}
FORCED_PROFILES = {
    "wide-light-field-pair": ([960, 804], "field-pair", False),
    "compact-dark-rtl-200-field-pair": ([320, 960], "field-pair", True),
    "wide-light-radio-selected-pair": ([960, 804], "radio-selected-pair", False),
    "compact-dark-rtl-200-radio-selected-pair": ([320, 960], "radio-selected-pair", True),
}
CANVAS = [248, 247, 250, 255]
CANVAS_TEXT = [28, 23, 38, 255]
GRAY_TEXT = [119, 56, 71, 255]
SELECTED_BG = [106, 50, 142, 255]
SELECTED_FG = [255, 250, 255, 255]
TRIPLE = {"Page.screenshot", "CLI", "MCP"}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def read_json(path):
    need(path.is_file() and not path.is_symlink(), "missing or unsafe JSON: " + str(path))
    return json.loads(path.read_text())


def child(root, name):
    path = Path(name)
    need(not path.is_absolute() and ".." not in path.parts, "unsafe receipt path: " + str(name))
    result = root / path
    current = root
    for part in path.parts:
        current = current / part
        need(not current.is_symlink(), "symlink in receipt path: " + str(name))
    need(result.is_file(), "missing receipt file: " + str(name))
    return result


def git(source, *args):
    result = subprocess.run(["git", "--no-optional-locks", "-C", str(source), *args],
                            check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return result.stdout.decode()


def git_bytes(source, *args):
    result = subprocess.run(["git", "--no-optional-locks", "-C", str(source), *args],
                            check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return result.stdout


def git_blob_digests(source, commit, names):
    payload = "".join(commit + ":" + name + "\n" for name in names).encode()
    result = subprocess.run(["git", "--no-optional-locks", "-C", str(source),
                             "cat-file", "--batch"], input=payload,
                            check=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    output, offset, digests = result.stdout, 0, {}
    for name in names:
        end = output.find(b"\n", offset)
        need(end >= 0, "truncated Git blob header")
        fields = output[offset:end].decode().split()
        need(len(fields) == 3 and fields[1] == "blob", "manifest path is not a committed blob: " + name)
        size = int(fields[2])
        start = end + 1
        stop = start + size
        need(stop < len(output) and output[stop:stop + 1] == b"\n", "truncated Git blob data")
        digests[name] = hashlib.sha256(output[start:stop]).hexdigest()
        offset = stop + 1
    need(offset == len(output), "unexpected extra Git blob output")
    return digests


def verify_source(args, prefix, report_pins):
    source = getattr(args, prefix + "_source").resolve(strict=True)
    manifest = getattr(args, prefix + "_manifest").resolve(strict=True)
    expected = {
        "commit": getattr(args, prefix + "_commit"),
        "tree": getattr(args, prefix + "_tree"),
        "parent": getattr(args, prefix + "_parent"),
        "source_manifest_sha256": getattr(args, prefix + "_manifest_sha256"),
    }
    for field in ("commit", "tree", "parent"):
        need(re.fullmatch(r"[0-9a-f]{40}", expected[field]) is not None,
             "invalid " + prefix + " " + field)
    need(re.fullmatch(r"[0-9a-f]{64}", expected["source_manifest_sha256"]) is not None,
         "invalid " + prefix + " manifest digest")
    identity = git(source, "rev-parse", expected["commit"],
                   expected["commit"] + "^{tree}", expected["commit"] + "^").splitlines()
    need(identity == [expected["commit"], expected["tree"], expected["parent"]],
         prefix + " exact source commit/tree/parent mismatch")
    need(sha(manifest) == expected["source_manifest_sha256"], prefix + " manifest digest mismatch")
    rows = {}
    for line in manifest.read_text().splitlines():
        need("  " in line, prefix + " malformed manifest line")
        digest, name = line.split("  ", 1)
        rel = Path(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not rel.is_absolute()
             and ".." not in rel.parts and name not in rows, prefix + " unsafe manifest row")
        rows[name] = digest
    tracked = [name for name in git(source, "ls-tree", "-r", "-z", "--name-only",
                                    expected["commit"]).split("\0") if name]
    need(sorted(rows) == sorted(tracked), prefix + " manifest does not cover tracked paths")
    committed = git_blob_digests(source, expected["commit"], list(rows))
    for name, digest in rows.items():
        need(committed[name] == digest, prefix + " committed source bytes differ: " + name)
    for field, value in expected.items():
        need(report_pins.get(field) == value, prefix + " report pin differs: " + field)
    need(report_pins.get("source_files") == len(rows), prefix + " source file count differs")
    return {**expected, "source_files": len(rows)}


def verify_binary(path, want, label):
    path = path.resolve(strict=True)
    need(path.is_file() and not path.is_symlink(), "unsafe " + label + " executable")
    need(re.fullmatch(r"[0-9a-f]{64}", want or "") is not None, "invalid " + label + " digest")
    actual = sha(path)
    need(actual == want, label + " executable digest differs from its report")
    return {"path": str(path), "sha256": actual}


def verify_tree(receipt):
    receipt = receipt.resolve(strict=True)
    need(receipt.is_dir() and not receipt.is_symlink(), "invalid evidence directory")
    sums_path = receipt / "SHA256SUMS"
    read_json(receipt / "report.json")
    need(sums_path.is_file() and not sums_path.is_symlink(), "missing receipt SHA256SUMS")
    expected = {}
    for line in sums_path.read_text().splitlines():
        need("  " in line, "malformed SHA256SUMS row")
        digest, name = line.split("  ", 1)
        rel = Path(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not rel.is_absolute()
             and ".." not in rel.parts and name not in expected, "unsafe SHA256SUMS row")
        expected[name] = digest
    actual = {}
    for path in receipt.rglob("*"):
        need(not path.is_symlink(), "symlink in receipt tree: " + str(path.relative_to(receipt)))
        if path.is_file() and path.name != "SHA256SUMS":
            actual[path.relative_to(receipt).as_posix()] = sha(path)
    need(actual == expected, "receipt file inventory or digest differs from SHA256SUMS")
    return {"path": str(receipt), "files": len(actual), "sha256sums_sha256": sha(sums_path),
            "report_sha256": actual.get("report.json")}


def verify_zero_windows(record, label):
    samples = record.get("window_samples")
    need(record.get("process_exited") is True and record.get("window_errors") == []
         and isinstance(samples, list) and samples
         and all(type(value) in (int, float) and value == 0 for value in samples),
         label + " Native window/process ledger differs")
    return len(samples)


def verify_png(path, dims):
    data = path.read_bytes()
    width, height, rows = read_png(data)
    need([width, height] == dims, "PNG dimensions differ: " + path.name)
    return data, rows


def verify_triplet(receipt, case, capture, expected_size):
    shot = capture.get("screenshot")
    need(isinstance(shot, dict) and shot.get("scale") == 1
         and [shot.get("width"), shot.get("height")] == expected_size,
         "capture screenshot metadata differs")
    transports = shot.get("transport_pngs")
    need(isinstance(transports, dict) and set(transports) == TRIPLE,
         "capture does not name the three screenshot transports")
    original_name = shot.get("name")
    need(isinstance(original_name, str) and original_name, "capture has no original PNG")
    original = child(case, original_name)
    data, rows = verify_png(original, expected_size)
    digests = {"original": sha(original)}
    for transport in sorted(TRIPLE):
        metadata = transports[transport]
        image = child(case, metadata.get("name", ""))
        expected_sha = metadata.get("sha256")
        need(re.fullmatch(r"[0-9a-f]{64}", expected_sha or "") is not None
             and sha(image) == expected_sha and image.read_bytes() == data,
             transport + " screenshot differs from original bytes")
        _, image_rows = verify_png(image, expected_size)
        need(image_rows == rows, transport + " decoded pixels differ")
        digests[transport] = expected_sha
    need(len(set(digests.values())) == 1, "Page/CLI/MCP PNG digests do not match")
    return {"png": original_name, "sha256": digests["original"],
            "transports": digests, "size": expected_size, "rows": rows}


def frame_nodes(path):
    frame = read_json(path)
    dom = frame.get("dom", {})
    layout = frame.get("layout", {})
    nodes = dom.get("nodes")
    measured = layout.get("nodes")
    need(isinstance(nodes, list) and isinstance(measured, list) and len(nodes) == len(measured),
         "frame DOM/layout node arrays differ: " + path.name)
    return frame, {item.get("stable_id"): (i, item) for i, item in enumerate(nodes)
                   if item.get("stable_id")}, measured


def verify_normal_case(receipt, case_record, expected_profile):
    profile = case_record.get("profile")
    dims, dark, rtl, scale = NORMAL_PROFILES[profile]
    need(case_record.get("viewport") == dims and case_record.get("dark") is dark
         and case_record.get("rtl") is rtl and case_record.get("text_scale") == scale,
         "normal profile settings differ: " + profile)
    windows = verify_zero_windows(case_record, "normal " + profile)
    need(case_record.get("disabled_focus_trace") is not None
         and DISABLED_OFF not in case_record["disabled_focus_trace"]
         and DISABLED_ON not in case_record["disabled_focus_trace"],
         "normal Tab trace entered a disabled Switch")
    initial = case_record.get("initial", {}).get("switches", [])
    after = case_record.get("after_keyboard_activation", {}).get("switches", [])
    restored = case_record.get("restored", {}).get("switches", [])
    need(len(initial) == len(after) == len(restored) == 5, "normal Switch groups are incomplete")
    for label in ("initial", "after_keyboard_activation", "restored"):
        group = case_record.get(label, {})
        need(group.get("id") == "switch-demo-scroll" and group.get("role", "").lower() == "group"
             and group.get("name") == "裝置設定", "normal named Switch group differs")
    initial_values, after_values, restored_values = {}, {}, {}
    for collection, out, expected in ((initial, initial_values, (False, True, False, False, True)),
                                      (after, after_values, (True, True, False, False, True)),
                                      (restored, restored_values, (False, True, False, False, True))):
        for i, switch in enumerate(collection):
            stable_id = switch.get("id")
            need(stable_id == IDS[i] and switch.get("role", "").lower() == "switch"
                 and switch.get("name") == NAMES[stable_id]
                 and switch.get("checked") is expected[i]
                 and switch.get("disabled") is (i >= 3), "normal switch semantics differ")
            bounds, label = switch.get("bounds", {}), switch.get("label_bounds", {})
            need(bounds.get("width", 0) >= 48 and bounds.get("height", 0) >= 48
                 and label.get("width", 0) > 0 and label.get("height", 0) > 0,
                 "normal Switch target or label is missing")
            out[stable_id] = switch["checked"]
    need(initial_values[PLAIN] is False and after_values[PLAIN] is True
         and restored_values == initial_values, "normal keyboard transition / restore differs")
    need(case_record.get("captures") and set(case_record["captures"]) == expected_profile,
         "normal capture inventory differs")
    captures = {}
    for capture_key, capture in case_record["captures"].items():
        check = verify_triplet(receipt, receipt / profile, capture, dims)
        frame_path = child(receipt / profile, capture.get("frame", ""))
        frame, nodes, layout = frame_nodes(frame_path)
        need(frame.get("layout", {}).get("viewport", {}).get("width") == dims[0]
             and frame.get("layout", {}).get("viewport", {}).get("height") == dims[1],
             "normal captured frame viewport differs")
        for i, stable_id in enumerate(IDS):
            need(stable_id in nodes and nodes[stable_id][1].get("role", "").lower() == "switch"
                 and nodes[stable_id][1].get("name") == NAMES[stable_id]
                 and nodes[stable_id][1].get("disabled") is (i >= 3),
                 "normal captured Native DOM semantics differ: " + stable_id)
        focus = capture.get("focus")
        need(isinstance(focus, str) and frame.get("interaction", {}).get("focused") == focus,
             "normal captured focus record differs")
        captures[capture_key] = {k: v for k, v in check.items() if k != "rows"}
    if profile == "compact-dark-rtl-200":
        geometry = case_record.get("compact_rtl_geometry")
        need(isinstance(geometry, dict) and geometry.get("handle_center_from_track_left")
             and abs(geometry["handle_center_from_track_left"] - 16.) < 1.,
             "normal compact RTL thumb geometry differs")
        group = case_record.get("compact_group", {}).get("switches", [])
        need(len(group) == 5 and group[2].get("label_bounds", {}).get("height", 0) >= 96,
             "normal compact long-label wrapping differs")
    return {"profile": profile, "viewport": dims, "window_samples": windows,
            "captures": captures, "plain_keyboard_states": [False, True, False],
            "disabled_tab_ids_excluded": True}


def pixel(rows, x, y):
    x, y = int(math.floor(x)), int(math.floor(y))
    need(0 <= y < len(rows) and 0 <= x < len(rows[y]) // 4, "sample outside PNG")
    return list(rows[y][4 * x:4 * x + 4])


def exact_pixels(rows, bounds, rgba):
    x0, y0 = max(0, math.ceil(bounds["x"])), max(0, math.ceil(bounds["y"]))
    x1 = min(len(rows[0]) // 4, math.floor(bounds["x"] + bounds["width"]))
    y1 = min(len(rows), math.floor(bounds["y"] + bounds["height"]))
    return sum(pixel(rows, x, y) == rgba for y in range(y0, y1) for x in range(x0, x1))


def verify_forced_capture(receipt, profile_record, capture_key, expected_states):
    profile = profile_record["profile"]
    dims, palette, compact = FORCED_PROFILES[profile]
    capture = profile_record["captures"][capture_key]
    saved = verify_triplet(receipt, receipt / profile, capture, dims)
    frame_path = child(receipt / profile, capture.get("frame", ""))
    paint_path = child(receipt / profile, capture.get("paint", ""))
    frame, nodes, layout = frame_nodes(frame_path)
    paint = read_json(paint_path)
    need(frame.get("layout", {}).get("viewport", {}).get("width") == dims[0]
         and frame.get("layout", {}).get("viewport", {}).get("height") == dims[1],
         "forced captured frame viewport differs")
    need(set(paint) == set(IDS), "forced paint sample inventory differs")
    results = {}
    rows = saved["rows"]
    for i, stable_id in enumerate(IDS):
        item = nodes.get(stable_id, (None, None))[1]
        sample = paint[stable_id]
        checked = expected_states[i]
        disabled = i >= 3
        need(item is not None and item.get("role", "").lower() == "switch"
             and item.get("name") == NAMES[stable_id]
             and item.get("checked") is checked and item.get("disabled") is disabled,
             "forced Native DOM state differs: " + stable_id)
        need(sample.get("role", "").lower() == "switch" and sample.get("name") == NAMES[stable_id]
             and sample.get("checked") is checked and sample.get("disabled") is disabled,
             "forced paint state differs: " + stable_id)
        chosen = checked and palette == "radio-selected-pair"
        track_color = SELECTED_BG if chosen else CANVAS
        handle_ink = SELECTED_FG if chosen else (GRAY_TEXT if disabled else CANVAS_TEXT)
        label_ink = GRAY_TEXT if disabled else CANVAS_TEXT
        need(sample.get("track_rgba") == track_color and sample.get("handle_expected") == handle_ink,
             "forced expected palette differs: " + stable_id)
        track, handle, label = sample["track"], sample["handle"], sample["label"]
        center = handle["x"] + handle["width"] / 2
        probe_x = track["x"] + (10 if center > track["x"] + track["width"] / 2 else 42)
        probe = pixel(rows, probe_x, track["y"] + track["height"] / 2)
        need(probe == track_color, "forced track PNG sample differs: " + stable_id)
        handle_pixels = exact_pixels(rows, handle, handle_ink)
        label_pixels = exact_pixels(rows, label, label_ink)
        need(handle_pixels >= 80 and label_pixels >= 8,
             "forced handle or label paint is absent: " + stable_id)
        if i == 1 or i >= 2:
            icon_expected = (i >= 2) or (i == 1 and checked)
        else:
            icon_expected = False
        icon = None
        try:
            icon_index = next(j for j, candidate in enumerate(frame["dom"]["nodes"])
                              if candidate.get("stable_id") == stable_id + "-icon")
            icon = layout[icon_index]["bounds"]
        except StopIteration:
            pass
        need((icon is not None) is icon_expected, "forced icon presence differs: " + stable_id)
        icon_pixels = exact_pixels(rows, icon, track_color) if icon is not None else None
        if icon_expected:
            need(icon_pixels >= 8, "forced icon pixels are absent: " + stable_id)
        ring = sample["focus_ring"]
        focus_pixels = sample.get("focus_pixels")
        if capture.get("focus") == stable_id:
            ring_probe = pixel(rows, ring["x"] + ring["width"] / 2, ring["y"] + 1.5)
            need(ring_probe == CANVAS_TEXT and focus_pixels >= 8
                 and sample.get("focus_top_rgba") == CANVAS_TEXT,
                 "forced focus outline pixels differ: " + stable_id)
        results[stable_id] = {"checked": checked, "disabled": disabled,
                              "track_rgba": probe, "handle_expected": handle_ink,
                              "handle_pixels": handle_pixels, "label_pixels": label_pixels,
                              "icon_pixels": icon_pixels,
                              "focus_pixels": focus_pixels if capture.get("focus") == stable_id else None}
    focus = capture.get("focus")
    need(focus == frame.get("interaction", {}).get("focused"), "forced focus metadata differs")
    return {"name": capture["screenshot"]["name"], "sha256": saved["sha256"],
            "transports": {k: v for k, v in saved["transports"].items() if k != "original"},
            "focus": focus, "switches": results, "dark_rtl_200": compact}


def verify_forced_case(receipt, profile):
    dims, palette, compact = FORCED_PROFILES[profile["profile"]]
    need(profile.get("viewport") == dims and profile.get("injected_palette") == palette
         and profile.get("compact_rtl_200") is compact,
         "forced profile settings differ: " + profile["profile"])
    windows = verify_zero_windows(profile, "forced " + profile["profile"])
    need(profile.get("disabled_activation") == "rejected"
         and profile.get("focus_after_back") == SHOW
         and DISABLED_OFF not in profile.get("disabled_tab_trace", [])
         and DISABLED_ON not in profile.get("disabled_tab_trace", []),
         "forced disabled/focus interaction evidence differs")
    expected_capture = {"initial": (False, True, False, False, True),
                        "selected_icon_off": (False, False, False, False, True),
                        "both_icons_on": (False, False, True, False, True)}
    need(set(profile.get("captures", {})) == set(expected_capture),
         "forced screenshot capture inventory differs")
    captures = {key: verify_forced_capture(receipt, profile, key, state)
                for key, state in expected_capture.items()}
    return {"profile": profile["profile"], "viewport": dims, "palette": palette,
            "window_samples": windows, "disabled_activation_rejected": True,
            "captures": captures}


def verify_native_group(args, prefix, expected_profiles):
    receipt = getattr(args, prefix + "_receipt").resolve(strict=True)
    checksum = verify_tree(receipt)
    report = read_json(receipt / "report.json")
    pins = report.get("pins")
    need(isinstance(pins, dict), prefix + " report has no pin group")
    source_pin = verify_source(args, prefix, pins)
    gallery = verify_binary(getattr(args, prefix + "_gallery"), pins.get("gallery_sha256"),
                            prefix + " Gallery")
    cli = verify_binary(getattr(args, prefix + "_cli"), pins.get("cli_sha256"), prefix + " CLI")
    if prefix == "normal":
        cases = report.get("cases")
        need(isinstance(cases, list) and [case.get("profile") for case in cases]
             == list(NORMAL_PROFILES), "normal Native profile order differs")
        details = [verify_normal_case(receipt, case, expected_profiles[name])
                   for name, case in zip(NORMAL_PROFILES, cases)]
        capture_count = sum(len(case["captures"]) for case in cases)
        need(capture_count == 5, "normal Native evidence must have five original PNG sets")
    else:
        need(report.get("status") == "PASS", "forced Native report did not pass")
        cases = report.get("profiles")
        need(isinstance(cases, list) and [case.get("profile") for case in cases]
             == list(FORCED_PROFILES), "forced Native profile order differs")
        details = [verify_forced_case(receipt, case) for case in cases]
        capture_count = sum(len(case["captures"]) for case in cases)
        need(capture_count == 12, "forced Native evidence must have twelve original PNG sets")
    return {"receipt": checksum, "source": source_pin, "gallery": gallery, "cli": cli,
            "profile_count": len(details), "original_png_sets": capture_count,
            "profiles": details}


MOTION_STATES = [
    ("before", 0.0, False, []),
    ("start", 10.0, True, [True]),
    ("middle", 45.0, True, [True]),
    ("reverse", 45.0, False, [True, False]),
    ("reverse-settled", 600.0, False, [True, False]),
    ("settled", 1600.0, True, [True, False, True]),
    ("reduced-immediate", 10.0, True, [True]),
]
MOTION_PROFILES = [("wide-light", [960, 804]), ("compact-dark", [320, 640])]


def verify_motion(args):
    receipt = args.motion_receipt.resolve(strict=True)
    need(receipt.is_dir() and not receipt.is_symlink(), "invalid direct motion evidence directory")
    report = read_json(receipt / "report.json")
    source_pin = verify_source(args, "motion", {"commit": args.motion_commit,
        "tree": args.motion_tree, "parent": args.motion_parent,
        "source_manifest_sha256": args.motion_manifest_sha256,
        "source_files": len([x for x in git(args.motion_source.resolve(strict=True), "ls-files", "-z").split("\0") if x])})
    need(report.get("scope") == "controlled public Switch API app with offscreen Metal; not stock Gallery host"
         and report.get("backend") == "Metal" and "Apple" in report.get("adapter", "")
         and "backend: Metal" in report.get("adapter", ""), "direct motion scope/backend differs")
    need(report.get("source_required") == args.motion_commit,
         "motion report does not name its required exact source commit")
    guard_path = args.motion_guard.resolve(strict=True)
    guard = read_json(guard_path)
    binary = verify_binary(args.motion_binary, args.motion_binary_sha256, "motion")
    need(guard.get("binary_sha256") == guard.get("binary_sha256_after") == args.motion_binary_sha256
         and guard.get("status") == 0 and guard.get("errors") == []
         and type(guard.get("owned_samples")) is int and guard["owned_samples"] > 0
         and isinstance(guard.get("samples"), list) and guard["samples"]
         and all(sample == [] for sample in guard["samples"])
         and guard.get("visible_owned_windows") == []
         and guard.get("remaining_observed_processes") == {},
         "direct motion zero-window/process guard differs")
    expected = [(profile, viewport, *state) for profile, viewport in MOTION_PROFILES
                for state in MOTION_STATES]
    frames = report.get("frames")
    need(isinstance(frames, list) and len(frames) == 14, "direct motion frame count differs")
    png_expected = set()
    measured, regions = {}, {}
    for frame, (profile, dims, label, when, checked, callbacks) in zip(frames, expected):
        name = f"{profile}-{label}.png"
        png_expected.add(name)
        need(frame.get("profile") == profile and frame.get("viewport") == dims
             and frame.get("label") == label and frame.get("time_ms") == when
             and frame.get("png") == name and frame.get("checked") is checked
             and frame.get("callbacks") == callbacks and frame.get("focus") == "motion-switch",
             "direct motion frame state differs: " + name)
        path = child(receipt, name)
        _, rows = verify_png(path, dims)
        track = frame.get("track_bounds")
        handle = frame.get("handle_bounds")
        ring = frame.get("focus_ring_bounds")
        for rect, key in ((track, "track"), (handle, "handle"), (ring, "focus ring")):
            need(isinstance(rect, list) and len(rect) == 4 and all(type(x) in (int, float) and math.isfinite(x) for x in rect)
                 and rect[2] > 0 and rect[3] > 0, "invalid motion " + key + " bounds")
        need(abs(track[2] - 52.) < .1 and abs(track[3] - 32.) < .1
             and 0 <= track[0] <= dims[0] - track[2] and 0 <= track[1] <= dims[1] - track[3],
             "motion track geometry differs")
        center = handle[0] + handle[2] / 2 - track[0]
        handle_pixel = pixel(rows, handle[0] + handle[2] / 2, handle[1] + handle[3] / 2)
        ring_pixel = pixel(rows, ring[0] + ring[2] / 2, ring[1] + 1.5)
        need(handle_pixel == frame.get("handle_center_rgba")
             and ring_pixel == frame.get("focus_ring_top_rgba"), "motion PNG samples differ from report")
        x0, y0 = math.floor(track[0]), math.floor(track[1])
        x1, y1 = math.floor(track[0] + track[2]), math.floor(track[1] + track[3])
        region = b"".join(row[x0 * 4:x1 * 4] for row in rows[y0:y1])
        need(len(region) == (x1 - x0) * (y1 - y0) * 4, "motion track crop is incomplete")
        regions[name] = region
        measured[name] = {"relative_handle_center": center, "handle_center_rgba": handle_pixel,
                          "focus_ring_top_rgba": ring_pixel, "track_crop_sha256": hashlib.sha256(region).hexdigest(),
                          "png_sha256": sha(path)}
    actual_png = {p.name for p in receipt.iterdir() if p.is_file() and p.suffix.lower() == ".png"}
    need(actual_png == png_expected, "direct motion PNG inventory differs")
    actual_files = {p.name for p in receipt.iterdir() if p.is_file()}
    need(actual_files == png_expected | {"report.json"}
         and all(not p.is_symlink() for p in receipt.iterdir()),
         "direct motion receipt has unexpected files or symlinks")
    inventory = {"path": str(receipt), "files": len(actual_files),
                 "report_sha256": sha(receipt / "report.json")}
    for profile, _ in MOTION_PROFILES:
        def center(label):
            return measured[f"{profile}-{label}.png"]["relative_handle_center"]
        need(abs(center("before") - 16) < .1 and abs(center("start") - 16) < .1
             and 16 < center("middle") < 36
             and abs(center("reverse") - center("middle")) < .1
             and abs(center("reverse-settled") - 16) < .1
             and abs(center("settled") - 36) < .1
             and abs(center("reduced-immediate") - 36) < .1,
             "direct motion transition/reversal/endpoints differ: " + profile)
        before = regions[f"{profile}-before.png"]
        middle = regions[f"{profile}-middle.png"]
        settled = regions[f"{profile}-settled.png"]
        reduced = regions[f"{profile}-reduced-immediate.png"]
        need(before != middle and middle != settled and settled == reduced,
             "direct motion track pixels do not show normal/reduced endpoints: " + profile)
    return {"receipt": inventory, "source": source_pin,
            "guard_sha256": sha(guard_path), "binary": binary,
            "backend": "Metal (reported)", "frames": measured,
            "limits": ["Offscreen Metal is separate from the stock Gallery transport run.",
                       "Frame timestamps and callbacks come from the controlled fixture report.",
                       "No physical input or spoken accessibility is measured."]}


def add_source_arguments(parser, prefix, *, optional=False):
    required = not optional
    parser.add_argument("--" + prefix + "-source", type=Path, required=required)
    parser.add_argument("--" + prefix + "-manifest", type=Path, required=required)
    for key in ("commit", "tree", "parent", "manifest-sha256"):
        parser.add_argument("--" + prefix + "-" + key, required=required)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for prefix in ("normal", "forced"):
        parser.add_argument("--" + prefix + "-receipt", type=Path, required=True)
        parser.add_argument("--" + prefix + "-gallery", type=Path, required=True)
        parser.add_argument("--" + prefix + "-cli", type=Path, required=True)
        add_source_arguments(parser, prefix)
    parser.add_argument("--motion-receipt", type=Path)
    parser.add_argument("--motion-guard", type=Path)
    parser.add_argument("--motion-binary", type=Path)
    parser.add_argument("--motion-binary-sha256")
    add_source_arguments(parser, "motion", optional=True)
    parser.add_argument("--require-identical-source", action="store_true",
                         help="require normal, forced, and supplied motion receipts to use the same exact source pin")
    args = parser.parse_args()
    has_motion = args.motion_receipt is not None
    need((args.motion_guard is not None) == has_motion
         and (args.motion_binary is not None) == has_motion
         and (args.motion_binary_sha256 is not None) == has_motion,
         "motion receipt, guard, binary, and binary digest must be supplied together")
    motion_source_args = (args.motion_source, args.motion_manifest, args.motion_commit,
                          args.motion_tree, args.motion_parent, args.motion_manifest_sha256)
    present_motion_sources = sum(value is not None for value in motion_source_args)
    need((present_motion_sources == len(motion_source_args) if has_motion
          else present_motion_sources == 0),
         "motion source, manifest, and all exact pins must be supplied with the motion receipt")
    normal = verify_native_group(args, "normal", {
        "wide-light-ltr": {"initial_focused", "plain_checked"},
        "compact-dark-rtl-200": {"initial_focused", "plain_checked", "compact_long_label_checked"},
    })
    forced = verify_native_group(args, "forced", None)
    motion = verify_motion(args) if has_motion else None
    source_groups = {"normal": normal["source"], "forced": forced["source"]}
    if motion is not None:
        source_groups["motion"] = motion["source"]
    identity_groups = [normal["source"], forced["source"]]
    if motion is not None:
        identity_groups.append(motion["source"])
    identities = {(item["commit"], item["tree"], item["parent"], item["source_manifest_sha256"])
                  for item in identity_groups}
    same_source = len(identities) == 1
    need(not args.require_identical_source or same_source,
         "receipt groups do not share the requested exact source identity")
    print(json.dumps({
        "status": "PASS",
        "native": {"normal": normal, "forced": forced},
        "motion": motion,
        "all_source_groups_identical": same_source,
        "limits": [
        "This verifies saved receipts, immutable Git source objects, binaries, screenshots, and guard records. It does not replay Native or Metal behavior.",
            "A stock build receipt is still needed to prove how the supplied executables were built.",
            "Synthetic field-pair colors do not prove live operating-system palette delivery.",
            "No physical input or spoken screen-reader output is measured.",
        ],
    }, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

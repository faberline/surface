#!/usr/bin/env python3
"""Headless native replay for the q94 four-grapheme Badge label."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import time
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import capture, find, layout, node, settle, visible
from window_check import onscreen_windows

SECTION = "section-3"
SHOW = "badge-show-material-label"
OWNER = "badge-inbox"
FACE_TEXT = "本週新訊"
OWNER_BEFORE = "收件匣，本週新訊與提醒"
OWNER_AFTER = "收件匣"
PROFILES = {
    "wide-light": (960, 900, False, False, False),
    "compact-dark-rtl-200": (320, 900, True, True, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")
CONFIG_FIELDS = {
    "source", "source_commit", "source_tree", "source_files",
    "binary_manifest", "binary_sha256",
}


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS, "unexpected config fields")
    source = Path(config["source"]).resolve(strict=True)
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    rev = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
        text=True, env=env,
    ).splitlines()
    tracked = subprocess.check_output(
        ["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"],
        text=True, env=env,
    ).splitlines()
    status = subprocess.check_output(
        ["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"],
        text=True, env=env,
    )
    require(rev == [config["source_commit"], config["source_tree"]]
            and len(tracked) == config["source_files"] and not status,
            "source commit, tree, inventory, or clean state differs")
    if not need_binaries:
        return config
    manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(SHA.fullmatch(config["binary_sha256"] or "")
            and digest(manifest) == config["binary_sha256"],
            "native binary manifest SHA-256 differs")
    binaries = {}
    for row in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        require(match is not None, "invalid native binary manifest row")
        checksum, name = match.groups()
        path = manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and name not in binaries and path.is_file()
                and not path.is_symlink() and digest(path) == checksum
                and os.access(path, os.X_OK), f"invalid native binary: {name}")
        binaries[name] = checksum
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "manifest must list Gallery and DevTools")
    return config


def wait_for(app, predicate, message, timeout=5.):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)


def focus_enter(app, stable_id):
    trace = focus_by_tab(app, stable_id)
    frame = wait_for(
        app, lambda current: current["interaction"]["focused"] == stable_id,
        f"Tab did not focus {stable_id}",
    )
    visible(frame, stable_id)
    app.key("enter")
    frame = wait_for(
        app, lambda current: current["interaction"]["focused"] == stable_id,
        f"Enter lost focus from {stable_id}",
    )
    return frame, trace


def control_state(frame, stable_id):
    item = node(frame, stable_id)
    if stable_id == "theme":
        return item.get("checked") is True or item.get("selected") is True
    if stable_id == "badge-direction":
        return "由左至右" in item.get("name", "")
    return "一般文字" in item.get("name", "")


def set_control(app, stable_id, target):
    frame = settle(app)
    trace = []
    if control_state(frame, stable_id) != target:
        frame, trace = focus_enter(app, stable_id)
    require(control_state(settle(app), stable_id) == target,
            f"Could not set {stable_id}")
    return trace


def configure(app, profile):
    name, width, height, dark, rtl, large = profile
    frame = settle(app)
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height),
            f"wrong viewport for {name}: {viewport}")
    if not has(frame, SHOW):
        app.activate(SECTION)
    wait_for(app, lambda current: has(current, SHOW),
             "Badge section did not open")
    traces = {}
    for stable_id, target in (
        ("theme", dark), ("badge-direction", rtl), ("badge-scale", large),
    ):
        traces[stable_id] = set_control(app, stable_id, target)
    frame, traces[SHOW] = focus_enter(app, SHOW)
    frame = wait_for(
        app,
        lambda current: node(current, OWNER).get("name") == OWNER_BEFORE
        and any(item.get("text") == FACE_TEXT
                for item in current["dom"]["nodes"]),
        "Material label did not appear",
    )
    require(node(frame, OWNER).get("role") == "Button",
            "Badge owner role changed")
    require(control_state(frame, "theme") == dark
            and control_state(frame, "badge-direction") == rtl
            and control_state(frame, "badge-scale") == large,
            "profile controls differ")
    visible(frame, OWNER)
    visible(frame, SHOW)
    return frame, traces


def bounds(frame, index):
    return frame["layout"]["nodes"][index]["bounds"]


def contains(parent, child, tolerance=.5):
    return (
        child["x"] >= parent["x"] - tolerance
        and child["y"] >= parent["y"] - tolerance
        and child["x"] + child["width"]
        <= parent["x"] + parent["width"] + tolerance
        and child["y"] + child["height"]
        <= parent["y"] + parent["height"] + tolerance
    )


def badge_nodes(frame):
    nodes = frame["dom"]["nodes"]
    matches = [index for index, item in enumerate(nodes)
               if item.get("text") == FACE_TEXT]
    require(len(matches) == 1, f"expected one badge label, got {len(matches)}")
    text_index = matches[0]
    text = nodes[text_index]
    parent = text.get("parent")
    face_index = None
    face = None
    while isinstance(parent, int) and 0 <= parent < len(nodes):
        candidate = nodes[parent]
        background = (candidate.get("style") or {}).get("background")
        if isinstance(background, list) and len(background) == 4 and background[3] > 0:
            face_index, face = parent, candidate
            break
        parent = candidate.get("parent")
    require(face is not None, "badge face was not found in the text ancestry")
    text_bounds = bounds(frame, text_index)
    face_bounds = bounds(frame, face_index)
    face_layout = frame["layout"]["nodes"][face_index]
    require(contains(face_bounds, text_bounds), "badge label falls outside its face")
    require(contains(face_layout["clip"], face_bounds), "badge face is clipped")
    require(face_bounds["height"] >= 15., "badge face is too short")
    return {
        "text_bounds": text_bounds, "face_bounds": face_bounds,
        "face_rgba": (face.get("style") or {}).get("background"),
        "text_rgba": (text.get("style") or {}).get("foreground"),
    }


def pixel_proof(frame, path):
    proof = badge_nodes(frame)
    width, height, rows = read_png(path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "PNG dimensions differ from the viewport")
    face = proof["face_bounds"]
    face_color = bytes(proof["face_rgba"])
    x0, x1 = max(0, int(face["x"])), min(width, int(face["x"] + face["width"]))
    y0, y1 = max(0, int(face["y"])), min(height, int(face["y"] + face["height"]))
    face_pixels = sum(
        rows[y][4*x:4*x+4] == face_color
        for y in range(y0, y1) for x in range(x0, x1)
    )
    require(face_pixels >= 16, f"badge face pixels missing: {face_pixels}")
    text = proof["text_bounds"]
    text_color = bytes(proof["text_rgba"])
    tolerance = 96
    x0, x1 = max(0, int(text["x"])), min(width, int(text["x"] + text["width"]))
    y0, y1 = max(0, int(text["y"])), min(height, int(text["y"] + text["height"]))
    text_pixels = sum(
        rows[y][4*x+3] == text_color[3]
        and max(abs(a-b) for a, b in zip(rows[y][4*x:4*x+3], text_color[:3]))
        <= tolerance
        for y in range(y0, y1) for x in range(x0, x1)
    )
    require(text_pixels >= 4, f"badge label pixels missing: {text_pixels}")
    return {
        "label": FACE_TEXT, "face_bounds": face, "text_bounds": text,
        "face_rgba": list(face_color), "face_pixels": face_pixels,
        "text_rgba": list(text_color), "text_rgb_tolerance": tolerance,
        "text_pixels": text_pixels,
    }


def sample_windows(app, samples, phase):
    require(app.proc.poll() is None, f"Gallery exited during {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"visible Gallery window during {phase}")
    samples[phase] = count


def save(app, plan, title, frame, samples, badge_visible):
    shot = capture(app, plan, title, frame=frame)
    sample_windows(app, samples, title)
    result = {"screenshot": shot}
    if badge_visible:
        result["badge_pixels"] = pixel_proof(frame, plan.out / shot["name"])
    return result


def run_profile(config, profile_name, repeat, out):
    width, height, dark, rtl, large = PROFILES[profile_name]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(
        gallery=str(binary_dir / "surface-material-gallery"),
        cli=str(binary_dir / "surface-devtools"), out=out,
    )
    samples = {}
    with launch(plan, f"badge-label-{repeat}-{profile_name}", width, height) as app:
        sample_windows(app, samples, "ready")
        frame, traces = configure(
            app, (profile_name, width, height, dark, rtl, large))
        owner_trace = focus_by_tab(app, OWNER)
        frame = wait_for(
            app, lambda current: current["interaction"]["focused"] == OWNER,
            "Tab did not focus the inbox owner",
        )
        owner_bounds = visible(frame, OWNER)
        require(node(frame, OWNER).get("name") == OWNER_BEFORE,
                "initial owner name differs")
        initial = save(
            app, plan, f"{profile_name}-visible", frame, samples, True)
        app.key("enter")
        acknowledged = wait_for(
            app,
            lambda current: current["interaction"]["focused"] == OWNER
            and node(current, OWNER).get("name") == OWNER_AFTER
            and not any(item.get("text") == FACE_TEXT
                        for item in current["dom"]["nodes"]),
            "Enter did not clear the badge and retain focus",
        )
        require(visible(acknowledged, OWNER) == owner_bounds,
                "owner geometry changed after acknowledgement")
        after = save(
            app, plan, f"{profile_name}-acknowledged",
            acknowledged, samples, False)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {
        "profile": profile_name, "repeat": repeat, "pid": pid, "reaped": True,
        "viewport": [width, height], "dark": dark, "rtl": rtl,
        "text_scale": 2 if large else 1, "window_samples": samples,
        "profile_focus_traces": traces, "owner_tab_trace": owner_trace,
        "owner_bounds_before": owner_bounds,
        "owner_bounds_after": visible(acknowledged, OWNER),
        "initial_name": OWNER_BEFORE, "acknowledged_name": OWNER_AFTER,
        "acknowledged_focus": acknowledged["interaction"]["focused"],
        "captures": {"visible": initial, "acknowledged": after},
    }


def verify(out, config_path, config_sha, evidence_sha):
    out = out.resolve(strict=True)
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config SHA differs")
    config = json.loads(config_path.read_text())
    require(SHA.fullmatch(evidence_sha or "")
            and digest(out / "SHA256SUMS") == evidence_sha,
            "evidence seal differs")
    rows = {}
    for line in (out / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "bad evidence manifest row")
        checksum, name = match.groups()
        path = out / name
        require(name not in rows and path.is_file() and not path.is_symlink()
                and digest(path) == checksum, f"bad evidence file: {name}")
        rows[name] = checksum
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_files"] == config["source_files"]
            and report["binary_sha256"] == config["binary_sha256"]
            and report["transports"] == list(TRANSPORTS), "report pins differ")
    require(set(report["runs"]) == {"1", "2"}, "two repeats required")
    expected = {"report.json"}
    pids = set()
    images = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile, result in profiles.items():
            require(result["reaped"] and result["pid"] not in pids,
                    "process exit/PID evidence differs")
            pids.add(result["pid"])
            require(result["initial_name"] == OWNER_BEFORE
                    and result["acknowledged_name"] == OWNER_AFTER
                    and result["acknowledged_focus"] == OWNER,
                    "owner name/focus receipt differs")
            width, height, dark, rtl, large = PROFILES[profile]
            require(result["viewport"] == [width, height]
                    and result["dark"] is dark and result["rtl"] is rtl
                    and result["text_scale"] == (2 if large else 1),
                    "profile receipt differs")
            require(result["owner_bounds_before"] == result["owner_bounds_after"],
                    "owner geometry changed")
            require(len(result["window_samples"]) == 3
                    and all(value == 0
                            for value in result["window_samples"].values()),
                    "window samples are not all zero")
            require(result["owner_tab_trace"]
                    and result["owner_tab_trace"][-1] == OWNER,
                    "Tab trace differs")
            require(result["captures"]["visible"]["badge_pixels"]["label"]
                    == FACE_TEXT, "badge label receipt differs")
            for phase in ("visible", "acknowledged"):
                shot = result["captures"][phase]["screenshot"]
                require(Path(shot["name"]).name == shot["name"],
                        "unsafe screenshot name")
                path = out / f"repeat-{repeat}" / shot["name"]
                require(path.is_file() and not path.is_symlink()
                        and digest(path) == shot["sha256"],
                        "screenshot digest differs")
                png_width, png_height, png_rows = read_png(path.read_bytes())
                require((png_width, png_height) == (width, height),
                        "PNG dimensions differ")
                if phase == "visible":
                    proof = result["captures"]["visible"]["badge_pixels"]
                    face = proof["face_bounds"]
                    color = bytes(proof["face_rgba"])
                    x0 = max(0, int(face["x"]))
                    x1 = min(width, int(face["x"] + face["width"]))
                    y0 = max(0, int(face["y"]))
                    y1 = min(height, int(face["y"] + face["height"]))
                    face_pixels = sum(
                        png_rows[y][4*x:4*x+4] == color
                        for y in range(y0, y1) for x in range(x0, x1)
                    )
                    text = proof["text_bounds"]
                    color = bytes(proof["text_rgba"])
                    tolerance = proof["text_rgb_tolerance"]
                    x0 = max(0, int(text["x"]))
                    x1 = min(width, int(text["x"] + text["width"]))
                    y0 = max(0, int(text["y"]))
                    y1 = min(height, int(text["y"] + text["height"]))
                    text_pixels = sum(
                        png_rows[y][4*x+3] == color[3]
                        and max(abs(a-b) for a, b in zip(
                            png_rows[y][4*x:4*x+3], color[:3])) <= tolerance
                        for y in range(y0, y1) for x in range(x0, x1)
                    )
                    require(face_pixels == proof["face_pixels"]
                            and face_pixels >= 16, "face PNG readback differs")
                    require(text_pixels == proof["text_pixels"]
                            and text_pixels >= 4, "label PNG readback differs")
                expected.add(path.relative_to(out).as_posix())
                images += 1
    actual = {
        path.relative_to(out).as_posix() for path in out.rglob("*")
        if path.is_file() and path != out / "SHA256SUMS"
    }
    require(set(rows) == expected == actual, "sealed evidence inventory differs")
    return {
        "runs": len(pids), "profiles": len(PROFILES), "screenshots": images,
        "visible_windows": 0, "transports": list(TRANSPORTS),
        "scope": "headless Tab/Enter, badge text, owner name/focus/geometry, PNG parity",
        "limits": ["No spoken VoiceOver proof", "No physical touch proof"],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--check-source", action="store_true")
    modes.add_argument("--check-inputs", action="store_true")
    modes.add_argument("--run", action="store_true")
    modes.add_argument("--verify", action="store_true")
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    if args.check_source:
        config = inputs(args.config, args.config_sha256, False)
        print(json.dumps({key: config[key] for key in
                          ("source_commit", "source_tree", "source_files")}, indent=2))
        return
    if args.verify:
        require(args.out is not None and args.evidence_sha256 is not None,
                "verify needs output and evidence SHA")
        print(json.dumps(verify(args.out, args.config, args.config_sha256,
                                args.evidence_sha256), indent=2))
        return
    config = inputs(args.config, args.config_sha256)
    if args.check_inputs:
        print(json.dumps({
            "source_commit": config["source_commit"],
            "source_tree": config["source_tree"],
            "binary_sha256": config["binary_sha256"],
        }, indent=2))
        return
    require(args.out is not None, "run needs an output path")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "choose a new output path under /tmp")
    out.mkdir(mode=0o700)
    runs = {}
    for repeat in (1, 2):
        folder = out / f"repeat-{repeat}"
        folder.mkdir()
        runs[str(repeat)] = {
            profile: run_profile(config, profile, repeat, folder)
            for profile in PROFILES
        }
    require(config == inputs(args.config, args.config_sha256),
            "source or binary inputs changed during replay")
    report = {
        "config_sha256": args.config_sha256,
        "source_commit": config["source_commit"],
        "source_tree": config["source_tree"],
        "source_files": config["source_files"],
        "binary_sha256": config["binary_sha256"],
        "transports": list(TRANSPORTS), "runs": runs,
    }
    (out / "report.json").write_text(
        json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    print(json.dumps(verify(out, args.config, args.config_sha256,
                            digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

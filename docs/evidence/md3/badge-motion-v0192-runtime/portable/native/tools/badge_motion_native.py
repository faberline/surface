#!/usr/bin/env python3
"""Headless native replay for the Surface Gallery Badge motion route."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import capture, find, layout, node, settle, visible
from window_check import onscreen_windows

SECTION = "section-3"
SHOW = "badge-motion-demo-show"
OWNER = "badge-motion-owner"
FACE = "badge-motion-face"
PROFILES = {
    "wide-light": (640, 620, False),
    "compact-dark-rtl-200": (320, 580, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")


def inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    fields = {"source", "source_commit", "source_tree", "source_files",
              "binary_manifest", "binary_sha256"}
    require(set(config) == fields, "wrong config fields")
    source = Path(config["source"]).resolve(strict=True)
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    rev = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
        text=True, env=env,
    ).splitlines()
    status = subprocess.check_output(
        ["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"],
        text=True, env=env,
    )
    tracked = subprocess.check_output(
        ["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"],
        text=True, env=env,
    ).splitlines()
    require(rev == [config["source_commit"], config["source_tree"]]
            and len(tracked) == config["source_files"] and not status,
            "source commit, tree, inventory, or clean status differs")
    if not need_binaries:
        return config, None
    manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(SHA.fullmatch(config["binary_sha256"] or "")
            and digest(manifest) == config["binary_sha256"],
            "binary manifest SHA-256 differs")
    binaries = {}
    for row in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        require(match is not None, "invalid binary manifest row")
        checksum, name = match.groups()
        path = manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and name not in binaries and path.is_file() and not path.is_symlink()
                and digest(path) == checksum and os.access(path, os.X_OK),
                f"invalid native binary: {name}")
        binaries[name] = checksum
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "binary manifest must contain Gallery and DevTools")
    return config, binaries


def wait_for(app, predicate, message):
    for _ in range(80):
        frame = app.dom()
        if predicate(frame):
            return frame
        import time
        time.sleep(0.04)
    raise RuntimeError(message)


def control_value(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("checked") is True or item.get("selected") is True


def configure(app, profile, width, height, dark):
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"],
             frame["layout"]["viewport"]["height"]) == (width, height),
            f"wrong viewport for {profile}")
    if not any(item.get("stable_id") == SHOW for item in frame["dom"]["nodes"]):
        app.activate(SECTION)
    wait_for(app, lambda current: any(
        item.get("stable_id") == SHOW for item in current["dom"]["nodes"]),
        "Badge section did not open")
    app.activate(SHOW)
    frame = settle(app)
    if dark:
        app.activate("theme")
        app.activate("badge-motion-direction")
        app.activate("badge-motion-scale")
        frame = settle(app)
        require(control_value(frame, "theme")
                and node(frame, "badge-motion-scale").get("name") == "一般文字",
                "dark theme or 200% text did not apply")
        direction = node(frame, "badge-motion-direction").get("name", "")
        require("由左至右" in direction, "RTL direction did not apply")
    require(node(frame, OWNER).get("name") == "收件匣，7 則未讀",
            "initial localized owner name differs")
    require(any(item.get("stable_id") == FACE for item in frame["dom"]["nodes"]),
            "initial Badge face is missing")
    require(node(frame, OWNER).get("role") == "Button", "Badge owner role changed")
    return frame


def face_pixels(frame, image_path):
    index, face = find(frame, FACE)
    require(face is not None, "Badge face is missing")
    owner = visible(frame, OWNER)
    rect = layout(frame, FACE)["bounds"]
    require(rect["width"] > 5 and rect["height"] >= 15,
            f"Badge face geometry is too small: {rect}")
    color = bytes(face["style"]["background"])
    width, height, rows = read_png(image_path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "PNG dimensions differ from the native viewport")
    x0 = max(0, int(rect["x"]))
    x1 = min(width, int(rect["x"] + rect["width"]))
    y0 = max(0, int(rect["y"]))
    y1 = min(height, int(rect["y"] + rect["height"]))
    matches = sum(rows[y][x * 4:x * 4 + 4] == color
                  for y in range(y0, y1) for x in range(x0, x1))
    require(matches >= 16, f"Badge color pixels are missing: {matches}")
    return {"bounds": rect, "owner": owner, "rgba": list(color),
            "matching_pixels": matches, "text": face.get("text"), "index": index}


def visible_windows(app, samples, label):
    require(app.proc.poll() is None, f"Gallery exited before {label}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"headless Gallery has a visible window during {label}")
    samples[label] = count


def capture_state(app, plan, label, frame, windows):
    shot = capture(app, plan, label, frame=frame)
    visible_windows(app, windows, label)
    return {"screenshot": shot}


def run_profile(config, profile, repeat, out):
    width, height, dark = PROFILES[profile]
    binaries = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(gallery=str(binaries / "surface-material-gallery"),
                           cli=str(binaries / "surface-devtools"), out=out)
    windows = {}
    with launch(plan, f"badge-motion-{repeat}-{profile}", width, height) as app:
        visible_windows(app, windows, "ready")
        configure(app, profile, width, height, dark)
        focus_trace = focus_by_tab(app, OWNER)
        focused = wait_for(app, lambda current:
                           current["interaction"]["focused"] == OWNER,
                           "Tab did not focus the Badge owner")
        require(node(focused, OWNER).get("name") == "收件匣，7 則未讀",
                "focused owner name differs")
        initial_capture = capture_state(app, plan, f"{profile}-visible", focused, windows)
        image_path = out / initial_capture["screenshot"]["name"]
        initial_capture["badge_pixels"] = face_pixels(focused, image_path)
        owner_bounds = visible(focused, OWNER)
        app.key("enter")
        acknowledged = wait_for(app, lambda current:
            current["interaction"]["focused"] == OWNER
            and node(current, OWNER).get("name") == "收件匣"
            and not any(item.get("stable_id") == FACE for item in current["dom"]["nodes"]),
            "Enter did not acknowledge the Badge and keep owner focus")
        require(visible(acknowledged, OWNER) == owner_bounds,
                "acknowledgement changed owner geometry")
        acknowledged_capture = capture_state(
            app, plan, f"{profile}-acknowledged", acknowledged, windows)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {"profile": profile, "repeat": repeat, "pid": pid, "reaped": True,
            "viewport": [width, height], "dark": dark,
            "rtl": dark, "text_scale": 2 if dark else 1,
            "window_samples": windows, "tab_focus_trace": focus_trace,
            "owner_bounds_before": owner_bounds,
            "owner_bounds_after": visible(acknowledged, OWNER),
            "initial_name": "收件匣，7 則未讀", "acknowledged_name": "收件匣",
            "acknowledged_focus": acknowledged["interaction"]["focused"],
            "captures": {"visible": initial_capture, "acknowledged": acknowledged_capture}}


def verify(out, config_path, config_sha, evidence_sha):
    out = out.resolve(strict=True)
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(SHA.fullmatch(evidence_sha or "")
            and digest(out / "SHA256SUMS") == evidence_sha,
            "evidence manifest SHA-256 differs")
    rows = {}
    for line in (out / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "invalid evidence manifest row")
        checksum, name = match.groups()
        path = out / name
        require(name not in rows and path.is_file() and not path.is_symlink()
                and digest(path) == checksum, f"evidence file seal differs: {name}")
        rows[name] = checksum
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_files"] == config["source_files"]
            and report["binary_sha256"] == config["binary_sha256"]
            and report["transports"] == list(TRANSPORTS),
            "report pins or transport list differ")
    require(set(report["runs"]) == {"1", "2"}, "two independent repeats are required")
    expected_files = {"report.json"}
    pids = set()
    images = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile list differs")
        for profile, result in profiles.items():
            require(result["reaped"] and result["pid"] not in pids,
                    "Gallery process was not reaped or PID was reused")
            pids.add(result["pid"])
            require(result["initial_name"] == "收件匣，7 則未讀"
                    and result["acknowledged_name"] == "收件匣"
                    and result["acknowledged_focus"] == OWNER,
                    "owner name or focus receipt differs")
            width, height, dark = PROFILES[profile]
            require(result["viewport"] == [width, height]
                    and result["dark"] is dark and result["rtl"] is dark
                    and result["text_scale"] == (2 if dark else 1),
                    "profile configuration differs")
            require(result["owner_bounds_before"] == result["owner_bounds_after"],
                    "owner geometry changed after acknowledgement")
            require(all(value == 0 for value in result["window_samples"].values())
                    and len(result["window_samples"]) == 3,
                    "visible-window receipt differs")
            require(set(result["captures"]) == {"visible", "acknowledged"},
                    "capture phase inventory differs")
            require(result["tab_focus_trace"] and result["tab_focus_trace"][-1] == OWNER,
                    "Tab did not reach the Badge owner")
            require(result["captures"]["visible"]["badge_pixels"]["matching_pixels"] >= 16,
                    "visible Badge pixel receipt differs")
            for phase in ("visible", "acknowledged"):
                shot = result["captures"][phase]["screenshot"]
                require(Path(shot["name"]).name == shot["name"],
                        "screenshot name must be a single path segment")
                path = out / f"repeat-{repeat}" / shot["name"]
                require(path.is_file() and not path.is_symlink()
                        and digest(path) == shot["sha256"],
                        f"screenshot digest differs: {path.name}")
                width, height, _ = PROFILES[profile]
                png_width, png_height, png_rows = read_png(path.read_bytes())
                require((png_width, png_height) == (width, height),
                        f"PNG dimensions differ: {path.name}")
                if phase == "visible":
                    proof = result["captures"]["visible"]["badge_pixels"]
                    rect = proof["bounds"]
                    color = bytes(proof["rgba"])
                    x0 = max(0, int(rect["x"]))
                    x1 = min(width, int(rect["x"] + rect["width"]))
                    y0 = max(0, int(rect["y"]))
                    y1 = min(height, int(rect["y"] + rect["height"]))
                    actual = sum(png_rows[y][x * 4:x * 4 + 4] == color
                                 for y in range(y0, y1) for x in range(x0, x1))
                    require(actual == proof["matching_pixels"] and actual >= 16,
                            f"independent Badge PNG readback differs: {path.name}")
                expected_files.add(path.relative_to(out).as_posix())
                images += 1
    actual_files = {path.relative_to(out).as_posix() for path in out.rglob("*")
                    if path.is_file() and path != out / "SHA256SUMS"}
    require(set(rows) == expected_files == actual_files, "sealed evidence inventory differs")
    return {"runs": len(pids), "profiles": len(PROFILES), "screenshots": images,
            "visible_windows": 0, "transports": list(TRANSPORTS),
            "scope": "headless focus, acknowledgement, owner name, geometry, and screenshot parity"}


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
        inputs(args.config, args.config_sha256, need_binaries=False)
        print("Pinned source commit, tree, tracked file count, and clean status verified")
        return
    if args.verify:
        require(args.out is not None, "--out is required")
        print(json.dumps(verify(args.out, args.config, args.config_sha256,
                                args.evidence_sha256), indent=2))
        return
    config, _ = inputs(args.config, args.config_sha256)
    if args.check_inputs:
        print(json.dumps({"source_commit": config["source_commit"],
                          "source_tree": config["source_tree"],
                          "binary_sha256": config["binary_sha256"]}, indent=2))
        return
    require(args.out is not None, "--out is required")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "use a new output path under /tmp")
    out.mkdir(mode=0o700)
    runs = {}
    for repeat in (1, 2):
        folder = out / f"repeat-{repeat}"
        folder.mkdir()
        runs[str(repeat)] = {
            profile: run_profile(config, profile, repeat, folder)
            for profile in PROFILES
        }
    after, _ = inputs(args.config, args.config_sha256)
    require(config == after, "source or binary inputs changed during replay")
    report = {"config_sha256": args.config_sha256,
              "source_commit": config["source_commit"],
              "source_tree": config["source_tree"],
              "source_files": config["source_files"],
              "binary_sha256": config["binary_sha256"],
              "transports": list(TRANSPORTS), "runs": runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    print(json.dumps(verify(out, args.config, args.config_sha256,
                            digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

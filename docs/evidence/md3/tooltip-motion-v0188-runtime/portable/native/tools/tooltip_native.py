#!/usr/bin/env python3
"""Headless native Tooltip Gallery replay for Surface q90."""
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
from render_helpers import capture, node, settle
from window_check import onscreen_windows

SECTION = "section-2"
SHOW = "tooltip-demo-show"
THEME = "theme"
RTL = "tooltip-demo-rtl"
LARGE = "tooltip-demo-scale"
TOP = "tooltip-demo-top"
PLAIN = "tooltip-demo-plain"
RICH = "tooltip-demo-rich"
PLAIN_POPUP = "tooltip-demo-plain-popup"
RICH_POPUP = "tooltip-demo-rich-popup"
ACTION = "tooltip-demo-action"
PLAIN_NAME = "複製目前所選的文字。"
RICH_NAME = "分享設定"
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "wide-dark": (960, 800, True, False, False),
    "compact-dark-rtl-200": (320, 580, True, True, True),
}
SHA = re.compile(r"[0-9a-f]{64}\Z")


def pinned(root, manifest, expected):
    root = root.resolve(strict=True)
    require(SHA.fullmatch(expected or "") and digest(manifest) == expected,
            "native manifest SHA-256 differs")
    entries = {}
    for line in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "invalid manifest row")
        checksum, name = match.groups()
        rel = Path(name)
        path = root / rel
        require(not rel.is_absolute() and ".." not in rel.parts and name not in entries
                and path.is_file() and not path.is_symlink()
                and path.resolve().is_relative_to(root) and digest(path) == checksum,
                f"invalid or changed manifest entry: {name}")
        entries[name] = checksum
    return entries


def inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    required = {"source", "source_commit", "source_tree", "source_files",
                "binary_manifest", "binary_sha256"}
    require(set(config) == required, "wrong config fields")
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
    binary_files = None
    if need_binaries:
        manifest = Path(config["binary_manifest"]).resolve(strict=True)
        binary_files = pinned(manifest.parent, manifest, config["binary_sha256"])
        require(set(binary_files) == {"surface-material-gallery", "surface-devtools"},
                "binary manifest must contain Gallery and DevTools")
        for name in binary_files:
            path = manifest.parent / name
            require(os.access(path, os.X_OK), f"native binary is not executable: {name}")
    return config, binary_files


def find(frame, stable_id):
    return next((item for item in frame["dom"]["nodes"]
                 if item.get("stable_id") == stable_id), None)


def has(frame, stable_id):
    return find(frame, stable_id) is not None


def wait_for(app, predicate, message, timeout=3.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(0.04)
    raise RuntimeError(message)


def selected(frame, stable_id):
    item = find(frame, stable_id)
    require(item is not None, f"missing settings control: {stable_id}")
    field = "checked" if stable_id == THEME else "selected"
    return item.get(field) is True


def set_profile(app, profile):
    name, width, height, dark, rtl, large = profile
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"], frame["layout"]["viewport"]["height"])
            == (width, height), f"wrong viewport for {name}")
    targets = ((THEME, dark), (RTL, rtl), (LARGE, large), (TOP, name == "compact-dark-rtl-200"))
    app.activate(SECTION)
    wait_for(app, lambda frame: has(frame, SHOW), "the Float Gallery section did not open")
    app.activate(SHOW)
    frame = settle(app)
    for stable_id, target in targets:
        if selected(frame, stable_id) is not target:
            app.activate(stable_id)
            frame = settle(app)
        require(selected(frame, stable_id) is target, f"failed to set {stable_id} for {name}")
    return frame


def bounds(frame, stable_id):
    item = node(frame, stable_id)
    index = next(i for i, entry in enumerate(frame["dom"]["nodes"])
                 if entry.get("stable_id") == stable_id)
    box = frame["layout"]["nodes"][index]
    rect = box["bounds"]
    viewport = frame["layout"]["viewport"]
    require(rect["width"] > 0 and rect["height"] > 0, f"empty bounds for {stable_id}")
    require(rect["x"] >= -0.5 and rect["y"] >= -0.5
            and rect["x"] + rect["width"] <= viewport["width"] + 0.5
            and rect["y"] + rect["height"] <= viewport["height"] + 0.5,
            f"{stable_id} is outside viewport: {rect}")
    require(item.get("stable_id") == stable_id, f"stable ID differs for {stable_id}")
    return rect


def visible_popup(frame, stable_id):
    if not has(frame, stable_id) or frame.get("layout") is None:
        return False
    index = next((i for i, item in enumerate(frame["dom"]["nodes"])
                  if item.get("stable_id") == stable_id), None)
    if index is None:
        return False
    rect = frame["layout"]["nodes"][index]["bounds"]
    viewport = frame["layout"]["viewport"]
    return (rect["width"] > 0 and rect["height"] > 0 and rect["x"] >= -0.5
            and rect["y"] >= -0.5
            and rect["x"] + rect["width"] <= viewport["width"] + 0.5
            and rect["y"] + rect["height"] <= viewport["height"] + 0.5)


def popup_state(frame, stable_id, role, name):
    item = node(frame, stable_id)
    require(item.get("role") == role and item.get("name") == name,
            f"unexpected tooltip role or name: {item}")
    return bounds(frame, stable_id)


def check_background(frame, png_path, stable_id):
    width, height, rows = read_png(png_path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "PNG dimensions differ from the native viewport")
    box = bounds(frame, stable_id)
    color = bytes(node(frame, stable_id)["style"]["background"])
    matches = surface_pixels(width, height, rows, box, color)
    require(matches >= 24, f"tooltip surface color is not visible in {stable_id}")
    return {"bounds": box, "surface_rgba": list(color), "matching_pixels": matches}


def surface_pixels(width, height, rows, box, color):
    x0, x1 = max(0, int(box["x"] + 3)), min(width, int(box["x"] + box["width"] - 3))
    y0, y1 = max(0, int(box["y"] + 3)), min(height, int(box["y"] + box["height"] - 3))
    return sum(rows[y][4 * x:4 * x + 4] == color
               for y in range(y0, y1) for x in range(x0, x1))


def visible_windows(app, receipt, phase):
    require(app.proc.poll() is None, f"Gallery exited before {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"headless Gallery has a visible window in {phase}")
    receipt[phase] = count


def capture_stage(app, plan, name, frame, windows):
    image = capture(app, plan, name, frame=frame)
    visible_windows(app, windows, name)
    return {"screenshot": image}


def run_profile(config, profile_name, repeat, out):
    dark, rtl, large = PROFILES[profile_name][2:]
    width, height = PROFILES[profile_name][:2]
    windows = {}
    plan = SimpleNamespace(
        gallery=str(Path(config["binary_manifest"]).resolve().parent / "surface-material-gallery"),
        cli=str(Path(config["binary_manifest"]).resolve().parent / "surface-devtools"),
        out=out,
    )
    with launch(plan, f"tooltip-{repeat}-{profile_name}", width, height) as app:
        visible_windows(app, windows, "ready")
        baseline = set_profile(app, (profile_name, width, height, dark, rtl, large))
        require(not has(baseline, PLAIN_POPUP) and not has(baseline, RICH_POPUP),
                "tooltip appears before a trigger is focused")
        baseline_capture = capture_stage(app, plan, f"{profile_name}-baseline", baseline, windows)

        trace = focus_by_tab(app, PLAIN)
        plain = wait_for(app, lambda frame: frame["interaction"]["focused"] == PLAIN
                         and visible_popup(frame, PLAIN_POPUP),
                         "plain tooltip did not open and measure on focus")
        require(node(plain, PLAIN_POPUP).get("role") == "Tooltip"
                and node(plain, PLAIN_POPUP).get("name") == PLAIN_NAME,
                "plain tooltip semantics differ")
        plain_capture = capture_stage(app, plan, f"{profile_name}-plain-focused", plain, windows)
        plain_capture["paint"] = check_background(
            plain, out / plain_capture["screenshot"]["name"], PLAIN_POPUP)

        app.key("tab")
        rich = wait_for(app, lambda frame: frame["interaction"]["focused"] == RICH
                        and visible_popup(frame, RICH_POPUP),
                        "rich tooltip did not replace plain on focus")
        require(not has(rich, PLAIN_POPUP), "plain tooltip remained beside rich tooltip")
        require(node(rich, RICH_POPUP).get("role") == "Dialog"
                and node(rich, RICH_POPUP).get("name") == RICH_NAME,
                "rich tooltip dialog semantics differ")
        app.key("tab")
        action = wait_for(app, lambda frame: frame["interaction"]["focused"] == ACTION,
                          "Tab did not focus the rich tooltip action")
        require(has(action, RICH_POPUP) and has(action, ACTION),
                "rich action or tooltip disappeared while focused")
        rich_capture = capture_stage(app, plan, f"{profile_name}-rich-action", action, windows)
        rich_capture["paint"] = check_background(
            action, out / rich_capture["screenshot"]["name"], RICH_POPUP)

        app.key("escape")
        closed = wait_for(app, lambda frame: frame["interaction"]["focused"] == RICH
                          and not has(frame, RICH_POPUP) and not has(frame, ACTION),
                          "Escape did not retire the rich tooltip and restore its anchor")
        closed_capture = capture_stage(app, plan, f"{profile_name}-rich-closed", closed, windows)
        missing = app.wire("Action.activate", {"id": ACTION}, expected_error="missing_node")
        require(missing == "missing_node", "retired rich action still accepts native activation")

        app.key("enter")
        reopened = wait_for(app, lambda frame: frame["interaction"]["focused"] == RICH
                            and visible_popup(frame, RICH_POPUP) and has(frame, ACTION),
                            "Enter did not reopen the rich tooltip")
        require(sum(item.get("role") == "Dialog" for item in reopened["dom"]["nodes"]) == 1,
                "more than one dialog is present after reopening")
        reopen_capture = capture_stage(
            app, plan, f"{profile_name}-rich-reopened", reopened, windows)
        reopen_capture["paint"] = check_background(
            reopened, out / reopen_capture["screenshot"]["name"], RICH_POPUP)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {
        "profile": profile_name,
        "repeat": repeat,
        "pid": pid,
        "reaped": True,
        "visible_window_samples": windows,
        "tab_trace": trace,
        "focus": {
            "plain": PLAIN,
            "rich_action": ACTION,
            "escape_restored": RICH,
            "reopened": RICH,
        },
        "retired_action_error": missing,
        "captures": {
            "baseline": baseline_capture,
            "plain": plain_capture,
            "rich_action": rich_capture,
            "rich_closed": closed_capture,
            "rich_reopened": reopen_capture,
        },
    }


def verify(out, config_sha, evidence_sha):
    out = out.resolve(strict=True)
    entries = pinned(out, out / "SHA256SUMS", evidence_sha)
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha and report["transports"] == list(TRANSPORTS),
            "report config or transport list differs")
    require(set(report["runs"]) == {"1", "2"}, "two independent runs are required")
    files = {"report.json"}
    pids = set()
    captures_by_profile = {name: [] for name in PROFILES}
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for name, result in profiles.items():
            require(result["reaped"] and result["pid"] not in pids,
                    "a Gallery process was not reaped or a PID was reused")
            pids.add(result["pid"])
            require(result["retired_action_error"] == "missing_node",
                    "the action remains available after Escape")
            samples = result["visible_window_samples"]
            require(len(samples) == 6 and all(count == 0 for count in samples.values()),
                    "a Gallery window was visible")
            require(set(result["captures"]) == {
                "baseline", "plain", "rich_action", "rich_closed", "rich_reopened"},
                "capture phases differ")
            require(result["focus"]["escape_restored"] == RICH
                    and result["focus"]["rich_action"] == ACTION,
                    "focus receipt differs")
            for phase, receipt in result["captures"].items():
                shot = receipt["screenshot"]
                path = out / f"repeat-{repeat}" / shot["name"]
                files.add(path.relative_to(out).as_posix())
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"screenshot seal differs: {path.name}")
                width, height, rows = read_png(path.read_bytes())
                require((width, height) == (shot["width"], shot["height"]) == PROFILES[name][:2],
                        f"wrong screenshot dimensions: {path.name}")
                if phase in {"plain", "rich_action", "rich_reopened"}:
                    ink = receipt["paint"]
                    matches = surface_pixels(width, height, rows, ink["bounds"], bytes(ink["surface_rgba"]))
                    require(matches == ink["matching_pixels"] and matches >= 24,
                            f"readable tooltip pixels differ: {path.name}")
                captures_by_profile[name].append((phase, shot["sha256"]))
    require(set(entries) == files and files == {
        path.relative_to(out).as_posix() for path in out.rglob("*")
        if path.is_file() and path != out / "SHA256SUMS"
    }, "sealed artifact inventory differs")
    for name in PROFILES:
        first = {phase: checksum for phase, checksum in captures_by_profile[name][:5]}
        second = {phase: checksum for phase, checksum in captures_by_profile[name][5:]}
        require(first == second, f"repeated headless images differ for {name}")
    return {
        "runs": len(pids),
        "profiles": len(PROFILES),
        "screenshots": sum(
            len(profile_result["captures"])
            for repeat_result in report["runs"].values()
            for profile_result in repeat_result.values()
        ),
        "visible_windows": 0,
        "window_samples": len(pids) * 6,
        "transports": list(TRANSPORTS),
        "scope": "headless reduced-motion, focused tooltip semantics and native transport parity",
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
        inputs(args.config, args.config_sha256, need_binaries=False)
        print("Pinned source commit, tree, tracked file count, and clean status verified")
        return
    if args.verify:
        require(args.out is not None, "--out is required")
        print(json.dumps(verify(args.out, args.config_sha256, args.evidence_sha256), indent=2))
        return
    config, binaries = inputs(args.config, args.config_sha256)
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
        profiles = {}
        for name in PROFILES:
            profiles[name] = run_profile(config, name, repeat, folder)
        runs[str(repeat)] = profiles
    after, _ = inputs(args.config, args.config_sha256)
    require(config == after, "source or binary inputs changed during replay")
    report = {
        "config_sha256": args.config_sha256,
        "source_commit": config["source_commit"],
        "source_tree": config["source_tree"],
        "binary_sha256": config["binary_sha256"],
        "transports": list(TRANSPORTS),
        "runs": runs,
    }
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    print(json.dumps(verify(out, args.config_sha256, digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

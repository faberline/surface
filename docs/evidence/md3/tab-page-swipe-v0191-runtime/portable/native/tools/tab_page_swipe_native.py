#!/usr/bin/env python3
"""Headless native keyboard and frame proof for the q91 fixed Tabs Gallery."""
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
from render_helpers import capture, find, layout, node, settle
from window_check import onscreen_windows

SECTION = "section-0"
SHOW = "tabs-demo-swipe-show"
THEME, RTL, LARGE = "tabs-demo-theme", "tabs-demo-rtl", "tabs-demo-large"
PRIMARY, LOCK, ACTIVITY = "tabs-demo-overview", "tabs-demo-lock", "tabs-demo-activity"
ALL, PRIVATE, UNREAD = "tabs-demo-all", "tabs-demo-private", "tabs-demo-unread"
PRIMARY_PANEL, ACTIVITY_PANEL = "tabs-demo-overview-panel", "tabs-demo-activity-panel"
UNREAD_PANEL, ALL_PANEL = "tabs-demo-unread-panel", "tabs-demo-all-panel"
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "compact-dark-rtl-200": (320, 960, True, True, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")
def sealed_config(path, expected):
    require(SHA.fullmatch(expected or "") and digest(path) == expected,
            "config SHA-256 differs")
    config = json.loads(Path(path).read_text())
    required = {"source", "source_commit", "source_tree", "source_files",
                "binary_manifest", "binary_sha256"}
    require(set(config) == required, "unexpected config fields")
    require(re.fullmatch(r"[0-9a-f]{40}", config["source_commit"] or "")
            and re.fullmatch(r"[0-9a-f]{40}", config["source_tree"] or "")
            and type(config["source_files"]) is int and config["source_files"] > 0,
            "invalid source pin fields")
    return config


def inputs(path, expected, need_binaries=True):
    config = sealed_config(path, expected)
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
            "source commit, tree, file count, or clean status differs")
    binaries = None
    if need_binaries:
        manifest = Path(config["binary_manifest"]).resolve(strict=True)
        require(SHA.fullmatch(config["binary_sha256"] or "")
                and digest(manifest) == config["binary_sha256"],
                "binary manifest SHA-256 differs")
        binaries = {}
        for row in manifest.read_text().splitlines():
            match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
            require(match is not None, "invalid native binary manifest row")
            checksum, name = match.groups()
            binary = manifest.parent / name
            require(name in {"surface-material-gallery", "surface-devtools"}
                    and name not in binaries and binary.is_file() and not binary.is_symlink()
                    and digest(binary) == checksum and os.access(binary, os.X_OK),
                    f"invalid native binary: {name}")
            binaries[name] = checksum
        require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
                "manifest must contain Gallery and DevTools")
    return config, binaries


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def selected(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("selected") is True


def disabled(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("disabled") is True


def control(app, frame, stable_id, target):
    item = node(frame, stable_id)
    current = item.get("checked") is True or item.get("selected") is True
    if current != target:
        app.activate(stable_id)
        frame = settle(app)
        item = node(frame, stable_id)
        current = item.get("checked") is True or item.get("selected") is True
    require(current == target, f"could not set Gallery control {stable_id}")
    return frame


def wait_for(app, predicate, message, timeout=3.):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)


def configure(app, profile):
    name, width, height, dark, rtl, large = profile
    frame = settle(app)
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height),
            f"wrong viewport for {name}: {viewport}")
    if not has(frame, SHOW):
        app.activate(SECTION)
    wait_for(app, lambda current: has(current, SHOW), "Section 0 did not open")
    app.activate(SHOW)
    frame = settle(app)
    for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        frame = control(app, frame, stable_id, target)
    require(has(frame, PRIMARY) and has(frame, LOCK) and has(frame, ACTIVITY)
            and has(frame, ALL) and has(frame, PRIVATE) and has(frame, UNREAD),
            "fixed Primary or Secondary tabs are missing")
    require(node(frame, PRIMARY).get("role") == "Tab"
            and node(frame, ALL).get("role") == "Tab"
            and disabled(frame, LOCK) and disabled(frame, PRIVATE),
            "tab roles or disabled siblings differ")
    require(selected(frame, PRIMARY) and selected(frame, UNREAD)
            and not selected(frame, ACTIVITY) and not selected(frame, ALL),
            "initial controlled selection differs")
    require(has(frame, PRIMARY_PANEL) and has(frame, UNREAD_PANEL)
            and not has(frame, ACTIVITY_PANEL) and not has(frame, ALL_PANEL),
            "initial named panels differ")
    return frame


def visible_windows(app, samples, phase):
    require(app.proc.poll() is None, f"Gallery exited before {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"headless Gallery has a visible window during {phase}")
    samples[phase] = count


def panel_sample(frame, image_path, target):
    index, item = find(frame, target)
    require(item is not None, f"selected panel missing: {target}")
    rect = layout(frame, target)["bounds"]
    width, height, rows = read_png(Path(image_path).read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "decoded screenshot size differs from viewport")
    x = min(width - 1, max(0, int(rect["x"] + rect["width"] * .8)))
    y = min(height - 1, max(0, int(rect["y"] + rect["height"] * .75)))
    actual = list(rows[y][4*x:4*x+4])
    # The panel body is the first opaque-background ancestor of its text.
    text_id = target + "-text"
    text_index, _ = find(frame, text_id)
    require(text_index is not None, f"selected panel text missing: {text_id}")
    parent = frame["dom"]["nodes"][text_index].get("parent")
    background = None
    for _ in range(len(frame["dom"]["nodes"])):
        if not isinstance(parent, int) or not (0 <= parent < len(frame["dom"]["nodes"])):
            break
        ancestor = frame["dom"]["nodes"][parent]
        style = ancestor.get("style") or {}
        color = style.get("background")
        if color and len(color) == 4 and color[3] > 0:
            background = list(color)
            break
        parent = ancestor.get("parent")
    require(background is not None, f"no painted panel ancestor for {target}")
    require(actual == background, f"panel background pixel differs for {target}: {actual} != {background}")
    return {"panel": target, "sample": [x, y], "rgba": actual, "bounds": rect,
            "decoded_png": [width, height]}


def state(frame):
    return {
        "focused": frame["interaction"]["focused"],
        "tabs": {
            key: {"id": key, "selected": selected(frame, key), "disabled": disabled(frame, key),
                  "role": node(frame, key).get("role"), "name": node(frame, key).get("name")}
            for key in (PRIMARY, LOCK, ACTIVITY, ALL, PRIVATE, UNREAD)
        },
        "panels": [key for key in (PRIMARY_PANEL, ACTIVITY_PANEL, UNREAD_PANEL, ALL_PANEL)
                   if has(frame, key)],
    }


def focus_target(app, stable_id):
    trace = focus_by_tab(app, stable_id)
    frame = wait_for(app, lambda current:
                     current["interaction"]["focused"] == stable_id,
                     f"Tab did not focus {stable_id}")
    return frame, trace


def choose_by_keyboard(app, current_tab, target_tab, direction, target_panel, unchanged_panel):
    frame, trace = focus_target(app, current_tab)
    require(selected(frame, current_tab), "keyboard focus changed controlled selection")
    app.key(direction)
    frame = wait_for(app, lambda current:
                     current["interaction"]["focused"] == target_tab,
                     f"{direction} did not move focus to {target_tab}")
    require(not selected(frame, target_tab) and selected(frame, current_tab),
            "arrow navigation changed controlled selection")
    require(disabled(frame, LOCK) and disabled(frame, PRIVATE),
            "disabled sibling state changed during arrow navigation")
    app.key("enter")
    frame = wait_for(app, lambda current:
                     selected(current, target_tab) and has(current, target_panel)
                     and current["interaction"]["focused"] == target_tab,
                     f"Enter did not select {target_tab} and mount its panel")
    require(not has(frame, current_tab + "-panel")
            and has(frame, unchanged_panel),
            "the selected panel or sibling list panel differs")
    return frame, trace


def run_profile(config, profile_name, repeat, out):
    width, height, dark, rtl, large = PROFILES[profile_name]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=out)
    samples = {}
    with launch(plan, f"tab-page-swipe-{repeat}-{profile_name}", width, height) as app:
        visible_windows(app, samples, "ready")
        initial = configure(app, (profile_name, width, height, dark, rtl, large))
        captures = {}

        def save(label, frame, panel_ids):
            image = capture(app, plan, label, frame=frame)
            visible_windows(app, samples, label)
            path = out / image["name"]
            probes = [panel_sample(frame, path, panel_id) for panel_id in panel_ids]
            captures[label] = {"screenshot": image, "state": state(frame), "panel_pixels": probes}

        save(f"{profile_name}-initial", initial, (PRIMARY_PANEL, UNREAD_PANEL))
        primary_direction = "left" if rtl else "right"
        after_primary, primary_trace = choose_by_keyboard(
            app, PRIMARY, ACTIVITY, primary_direction, ACTIVITY_PANEL, UNREAD_PANEL)
        save(f"{profile_name}-primary-selected", after_primary, (ACTIVITY_PANEL, UNREAD_PANEL))
        secondary_direction = "right" if rtl else "left"
        after_secondary, secondary_trace = choose_by_keyboard(
            app, UNREAD, ALL, secondary_direction, ALL_PANEL, ACTIVITY_PANEL)
        save(f"{profile_name}-secondary-selected", after_secondary, (ACTIVITY_PANEL, ALL_PANEL))
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {"profile": profile_name, "repeat": repeat, "pid": pid, "reaped": True,
            "window_samples": samples, "keyboard": {
                "primary_direction": primary_direction, "primary_tab_trace": primary_trace,
                "secondary_direction": secondary_direction, "secondary_tab_trace": secondary_trace,
            }, "captures": captures}


def verify(out, config_path, config_sha, evidence_sha):
    out = Path(out).resolve(strict=True)
    require(SHA.fullmatch(evidence_sha or "") and digest(out / "SHA256SUMS") == evidence_sha,
            "native evidence manifest SHA-256 differs")
    config = sealed_config(config_path, config_sha)
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_files"] == config["source_files"]
            and report["binary_sha256"] == config["binary_sha256"]
            and report["transports"] == list(TRANSPORTS),
            "native report source or transport pins differ")
    require(set(report["runs"]) == {"1", "2"}, "two independent repeats are required")
    files = {"report.json"}
    pids = set()
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile list differs")
        for profile, result in profiles.items():
            require(result["reaped"] and result["pid"] not in pids, "process exit or PID receipt differs")
            pids.add(result["pid"])
            require(all(value == 0 for value in result["window_samples"].values()),
                    "visible window detected")
            require(len(result["window_samples"]) == 4, "wrong window sampling count")
            require(set(result["captures"]) == {
                f"{profile}-initial", f"{profile}-primary-selected", f"{profile}-secondary-selected"},
                "capture phases differ")
            for label, capture_receipt in result["captures"].items():
                shot = capture_receipt["screenshot"]
                path = out / f"repeat-{repeat}" / shot["name"]
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"original screenshot digest differs: {shot['name']}")
                width, height, rows = read_png(path.read_bytes())
                require((width, height) == PROFILES[profile][:2] == (shot["width"], shot["height"]),
                        "PNG dimensions differ from native viewport")
                for probe in capture_receipt["panel_pixels"]:
                    x, y = probe["sample"]
                    require(list(rows[y][4*x:4*x+4]) == probe["rgba"],
                            f"independent panel pixel readback differs: {probe['panel']}")
                files.add(path.relative_to(out).as_posix())
                state = capture_receipt["state"]
                expected = {
                    f"{profile}-initial": ([PRIMARY_PANEL, UNREAD_PANEL], True, False),
                    f"{profile}-primary-selected": ([ACTIVITY_PANEL, UNREAD_PANEL], False, False),
                    f"{profile}-secondary-selected": ([ACTIVITY_PANEL, ALL_PANEL], False, True),
                }[label]
                panels, overview_enabled, all_enabled = expected
                require(state["panels"] == panels and state["tabs"][PRIMARY]["selected"] is overview_enabled
                        and state["tabs"][ACTIVITY]["selected"] is not overview_enabled
                        and state["tabs"][ALL]["selected"] is all_enabled
                        and state["tabs"][LOCK]["disabled"] and state["tabs"][PRIVATE]["disabled"],
                        f"controlled selection or disabled siblings differ at {label}")
                require(len(capture_receipt["panel_pixels"]) == 2,
                        "independent panel pixel samples are missing")
    actual = {path.relative_to(out).as_posix() for path in out.rglob("*")
              if path.is_file() and path != out / "SHA256SUMS"}
    require(files == actual, "sealed native evidence inventory differs")
    return {"runs": len(pids), "profiles": len(PROFILES), "screenshots": len(files) - 1,
            "visible_windows": 0, "transports": list(TRANSPORTS),
            "scope": "keyboard tab selection and panel rendering; native pointer or touch swipe is not available"}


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
        config, _ = inputs(args.config, args.config_sha256, need_binaries=False)
        print(json.dumps({key: config[key] for key in
                          ("source_commit", "source_tree", "source_files")}, indent=2))
        return
    if args.verify:
        print(json.dumps(verify(args.out, args.config, args.config_sha256,
                                args.evidence_sha256), indent=2))
        return
    config, _ = inputs(args.config, args.config_sha256)
    if args.check_inputs:
        print(json.dumps({key: config[key] for key in
                          ("source_commit", "source_tree", "source_files", "binary_sha256")}, indent=2))
        return
    require(args.out is not None, "--out is required")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "choose a new output under /tmp")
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
              "source_commit": config["source_commit"], "source_tree": config["source_tree"],
              "source_files": config["source_files"], "binary_sha256": config["binary_sha256"],
              "transports": list(TRANSPORTS), "runs": runs,
              "native_gesture_support": False}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    seal = digest(out / "SHA256SUMS")
    print(json.dumps(verify(out, args.config, args.config_sha256, seal), indent=2))


if __name__ == "__main__":
    main()

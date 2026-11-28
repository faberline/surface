#!/usr/bin/env python3
"""Headless native q91 tab-badge replay for the Surface Gallery."""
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

SECTION = "section-0"
SHOW_BADGES = "tabs-demo-badges-show"
THEME = "tabs-demo-theme"
RTL = "tabs-demo-rtl"
LARGE = "tabs-demo-large"
PRIMARY_TAB = "tabs-demo-activity"
PRIMARY_BADGE = "tabs-demo-activity-badge"
PRIMARY_PANEL = "tabs-demo-activity-panel"
PRIMARY_INITIAL = "tabs-demo-overview"
SECONDARY_TAB = "tabs-demo-all"
SECONDARY_BADGE = "tabs-demo-all-badge"
SECONDARY_PANEL = "tabs-demo-all-panel"
SECONDARY_INITIAL = "tabs-demo-unread"
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "compact-dark-rtl-200": (320, 800, True, True, True),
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
    binaries = None
    if need_binaries:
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


def find(frame, stable_id):
    return next(((index, item) for index, item in enumerate(frame["dom"]["nodes"])
                 if item.get("stable_id") == stable_id), (None, None))


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def wait_for(app, predicate, message, timeout=3.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(0.04)
    raise RuntimeError(message)


def bounds(frame, stable_id):
    index, item = find(frame, stable_id)
    require(item is not None and frame.get("layout") is not None,
            f"missing node or layout for {stable_id}")
    rect = frame["layout"]["nodes"][index]["bounds"]
    viewport = frame["layout"]["viewport"]
    require(rect["width"] > 0 and rect["height"] > 0,
            f"empty bounds for {stable_id}: {rect}")
    require(rect["x"] >= -0.5 and rect["y"] >= -0.5
            and rect["x"] + rect["width"] <= viewport["width"] + 0.5
            and rect["y"] + rect["height"] <= viewport["height"] + 0.5,
            f"{stable_id} is outside viewport: {rect}")
    return rect


def selected(frame, stable_id):
    item = find(frame, stable_id)[1]
    require(item is not None, f"missing tab {stable_id}")
    return item.get("selected") is True


def control_value(frame, stable_id):
    item = find(frame, stable_id)[1]
    require(item is not None, f"missing Gallery setting {stable_id}")
    return item.get("checked") is True or item.get("selected") is True


def configure(app, profile):
    name, width, height, dark, rtl, large = profile
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"],
             frame["layout"]["viewport"]["height"]) == (width, height),
            f"wrong viewport for {name}")
    if not has(frame, SHOW_BADGES):
        app.activate(SECTION)
    wait_for(app, lambda current: has(current, SHOW_BADGES),
             "the Tabs Gallery section did not open")
    app.activate(SHOW_BADGES)
    frame = settle(app)
    for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        if control_value(frame, stable_id) != target:
            app.activate(stable_id)
            frame = settle(app)
        require(control_value(frame, stable_id) == target,
                f"failed to set {stable_id} for {name}")
    require(has(frame, PRIMARY_BADGE) and has(frame, SECONDARY_BADGE),
            "both initial tab badges must be present")
    require(node(frame, PRIMARY_TAB)["name"] == "最新活動，有更新"
            and node(frame, SECONDARY_TAB)["name"] == "全部，7 則新訊息",
            "localized tab status names differ")
    require(node(frame, PRIMARY_TAB).get("role") == "Tab"
            and node(frame, SECONDARY_TAB).get("role") == "Tab",
            "badge owners must remain tabs")
    require(node(frame, PRIMARY_TAB).get("disabled") is False
            and node(frame, SECONDARY_TAB).get("disabled") is False,
            "enabled destinations became disabled")
    return frame


def badge_pixels(frame, image_path, badge_id, owner_id, expected_text=None):
    badge_index, badge = find(frame, badge_id)
    require(badge is not None, f"badge is missing: {badge_id}")
    owner = bounds(frame, owner_id)
    rect = bounds(frame, badge_id)
    require(rect["x"] >= owner["x"] - .5
            and rect["y"] >= owner["y"] - .5
            and rect["x"] + rect["width"] <= owner["x"] + owner["width"] + .5
            and rect["y"] + rect["height"] <= owner["y"] + owner["height"] + .5,
            f"badge escapes tab owner bounds: {badge_id}")
    color = bytes(badge["style"]["background"])
    width, height, rows = read_png(image_path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "PNG dimensions differ from the native viewport")
    x0 = max(0, int(rect["x"] + 1))
    x1 = min(width, int(rect["x"] + rect["width"] - 1))
    y0 = max(0, int(rect["y"] + 1))
    y1 = min(height, int(rect["y"] + rect["height"] - 1))
    matches = sum(rows[y][x * 4:x * 4 + 4] == color
                  for y in range(y0, y1) for x in range(x0, x1))
    minimum = 6 if rect["width"] <= 7. else 16
    require(matches >= minimum, f"badge error-color pixels are missing: {badge_id}")
    label = next((entry["text"] for entry in frame["dom"]["nodes"]
                  if entry.get("parent") == badge_index and entry.get("text")), None)
    if expected_text is not None:
        require(label == expected_text, f"visible count differs for {badge_id}: {label}")
    return {"bounds": rect, "owner_bounds": owner, "background_rgba": list(color),
            "matching_pixels": matches, "text": label,
            "role": badge.get("role")}


def assert_acknowledged(frame, tab_id, badge_id, panel_id, label):
    tab = node(frame, tab_id)
    require(tab.get("selected") is True and tab.get("name") == label,
            f"selection or acknowledged tab name differs for {tab_id}")
    require(not has(frame, badge_id), f"badge remains after selection: {badge_id}")
    require(has(frame, panel_id), f"selected panel is missing: {panel_id}")


def state_receipt(frame):
    tabs = {}
    for key, stable_id, badge_id in (
        ("activity", PRIMARY_TAB, PRIMARY_BADGE),
        ("all", SECONDARY_TAB, SECONDARY_BADGE),
    ):
        item = node(frame, stable_id)
        tabs[key] = {
            "id": stable_id,
            "role": item.get("role"),
            "name": item.get("name"),
            "selected": item.get("selected") is True,
            "disabled": item.get("disabled") is True,
            "badge_present": has(frame, badge_id),
        }
    panels = [
        stable_id for stable_id in (
            "tabs-demo-overview-panel", PRIMARY_PANEL,
            "tabs-demo-unread-panel", SECONDARY_PANEL,
        ) if has(frame, stable_id)
    ]
    return {"focused": frame["interaction"]["focused"], "tabs": tabs,
            "active_panels": panels}


def visible_windows(app, receipt, phase):
    require(app.proc.poll() is None, f"Gallery exited before {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"headless Gallery has a visible window in {phase}")
    receipt[phase] = count


def capture_state(app, plan, name, frame, windows):
    image = capture(app, plan, name, frame=frame)
    visible_windows(app, windows, name)
    return {"screenshot": image}


def press(app, key, expected_focus):
    app.key(key)
    frame = wait_for(app, lambda current: current["interaction"]["focused"] == expected_focus,
                     f"{key} did not focus {expected_focus}")
    return frame


def acknowledge(app, starting_tab, direction_key, target_tab, badge_id, panel_id, label):
    trace = focus_by_tab(app, starting_tab)
    frame = wait_for(app, lambda current: current["interaction"]["focused"] == starting_tab,
                     f"Tab did not focus {starting_tab}")
    frame = press(app, direction_key, target_tab)
    require(not selected(frame, target_tab), "arrow key changed controlled selection")
    app.key("enter")
    frame = wait_for(app, lambda current: selected(current, target_tab)
                     and current["interaction"]["focused"] == target_tab
                     and not has(current, badge_id),
                     f"Enter did not select and acknowledge {target_tab}")
    assert_acknowledged(frame, target_tab, badge_id, panel_id, label)
    return frame, trace


def run_profile(config, profile_name, repeat, out):
    width, height, dark, rtl, large = PROFILES[profile_name]
    binaries = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(
        gallery=str(binaries / "surface-material-gallery"),
        cli=str(binaries / "surface-devtools"),
        out=out,
    )
    windows = {}
    with launch(plan, f"tabs-{repeat}-{profile_name}", width, height) as app:
        visible_windows(app, windows, "ready")
        initial = configure(app, (profile_name, width, height, dark, rtl, large))
        initial_capture = capture_state(
            app, plan, f"{profile_name}-badges-visible", initial, windows)
        initial_capture["state"] = state_receipt(initial)
        initial_capture["badges"] = {
            "activity": badge_pixels(
                initial, out / initial_capture["screenshot"]["name"],
                PRIMARY_BADGE, PRIMARY_TAB),
            "all": badge_pixels(
                initial, out / initial_capture["screenshot"]["name"],
                SECONDARY_BADGE, SECONDARY_TAB, "7"),
        }

        primary_key = "left" if rtl else "right"
        after_primary, primary_trace = acknowledge(
            app, PRIMARY_INITIAL, primary_key, PRIMARY_TAB,
            PRIMARY_BADGE, PRIMARY_PANEL, "最新活動")
        primary_capture = capture_state(
            app, plan, f"{profile_name}-activity-acknowledged", after_primary, windows)
        primary_capture["state"] = state_receipt(after_primary)

        secondary_trace = focus_by_tab(app, SECONDARY_INITIAL)
        focused_secondary = wait_for(
            app, lambda current: current["interaction"]["focused"] == SECONDARY_INITIAL,
            "Tab did not focus the selected secondary tab")
        require(selected(focused_secondary, SECONDARY_INITIAL),
                "secondary focus moved the controlled selection")
        secondary_key = "right" if rtl else "left"
        after_target = press(app, secondary_key, SECONDARY_TAB)
        require(not selected(after_target, SECONDARY_TAB),
                "secondary arrow key changed controlled selection")
        app.key("enter")
        after_secondary = wait_for(
            app, lambda current: selected(current, SECONDARY_TAB)
            and current["interaction"]["focused"] == SECONDARY_TAB
            and not has(current, SECONDARY_BADGE),
            "Enter did not select and acknowledge the secondary tab")
        assert_acknowledged(after_secondary, SECONDARY_TAB, SECONDARY_BADGE,
                            SECONDARY_PANEL, "全部")
        secondary_capture = capture_state(
            app, plan, f"{profile_name}-all-acknowledged", after_secondary, windows)
        secondary_capture["state"] = state_receipt(after_secondary)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {
        "profile": profile_name,
        "repeat": repeat,
        "pid": pid,
        "reaped": True,
        "visible_window_samples": windows,
        "keyboard": {
            "primary_tab_trace": primary_trace,
            "primary_arrow": primary_key,
            "primary_acknowledged_focus": PRIMARY_TAB,
            "secondary_tab_trace": secondary_trace,
            "secondary_arrow": secondary_key,
            "secondary_acknowledged_focus": SECONDARY_TAB,
        },
        "captures": {
            "badges_visible": initial_capture,
            "activity_acknowledged": primary_capture,
            "all_acknowledged": secondary_capture,
        },
    }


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
                and digest(path) == checksum,
                f"evidence file seal differs: {name}")
        rows[name] = checksum
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_files"] == config["source_files"]
            and report["binary_sha256"] == config["binary_sha256"]
            and report["transports"] == list(TRANSPORTS),
            "report config or transport list differs")
    require(set(report["runs"]) == {"1", "2"}, "two independent runs are required")
    expected_files = {"report.json"}
    pids = set()
    images_by_profile = {name: [] for name in PROFILES}
    image_count = 0
    window_samples = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile, result in profiles.items():
            require(result["reaped"] and result["pid"] not in pids,
                    "Gallery process was not reaped or PID was reused")
            pids.add(result["pid"])
            windows = result["visible_window_samples"]
            capture_names = {
                Path(entry["screenshot"]["name"]).stem
                for entry in result["captures"].values()
            }
            require(set(windows) == {"ready", *capture_names}
                    and all(count == 0 for count in windows.values()),
                    "visible-window samples differ")
            window_samples += len(windows)
            require(set(result["captures"]) == {
                "badges_visible", "activity_acknowledged", "all_acknowledged"},
                "capture phases differ")
            initial_state = result["captures"]["badges_visible"]["state"]
            primary_state = result["captures"]["activity_acknowledged"]["state"]
            secondary_state = result["captures"]["all_acknowledged"]["state"]
            require(initial_state["tabs"]["activity"] == {
                "id": PRIMARY_TAB, "role": "Tab", "name": "最新活動，有更新",
                "selected": False, "disabled": False, "badge_present": True,
            } and initial_state["tabs"]["all"] == {
                "id": SECONDARY_TAB, "role": "Tab", "name": "全部，7 則新訊息",
                "selected": False, "disabled": False, "badge_present": True,
            } and initial_state["active_panels"] == [
                "tabs-demo-overview-panel", "tabs-demo-unread-panel",
            ], "initial badge owner semantics differ")
            require(primary_state["focused"] == PRIMARY_TAB
                    and primary_state["tabs"]["activity"]["selected"]
                    and primary_state["tabs"]["activity"]["name"] == "最新活動"
                    and not primary_state["tabs"]["activity"]["badge_present"]
                    and primary_state["tabs"]["all"]["badge_present"]
                    and primary_state["active_panels"] == [
                        PRIMARY_PANEL, "tabs-demo-unread-panel",
                    ],
                    "Primary acknowledgement receipt differs")
            require(secondary_state["focused"] == SECONDARY_TAB
                    and secondary_state["tabs"]["activity"]["selected"]
                    and secondary_state["tabs"]["all"]["selected"]
                    and secondary_state["tabs"]["all"]["name"] == "全部"
                    and not secondary_state["tabs"]["all"]["badge_present"]
                    and not secondary_state["tabs"]["activity"]["badge_present"]
                    and secondary_state["active_panels"] == [PRIMARY_PANEL, SECONDARY_PANEL],
                    "Secondary acknowledgement receipt differs")
            keyboard = result["keyboard"]
            expected_primary_arrow = "left" if profile == "compact-dark-rtl-200" else "right"
            expected_secondary_arrow = "right" if profile == "compact-dark-rtl-200" else "left"
            require(keyboard["primary_arrow"] == expected_primary_arrow
                    and keyboard["secondary_arrow"] == expected_secondary_arrow
                    and keyboard["primary_acknowledged_focus"] == PRIMARY_TAB
                    and keyboard["secondary_acknowledged_focus"] == SECONDARY_TAB,
                    "keyboard sequence receipt differs")
            require(keyboard["primary_tab_trace"]
                    and keyboard["primary_tab_trace"][-1] == PRIMARY_INITIAL
                    and keyboard["secondary_tab_trace"]
                    and keyboard["secondary_tab_trace"][-1] == SECONDARY_INITIAL,
                    "Tab focus trace differs")
            for phase, receipt in result["captures"].items():
                shot = receipt["screenshot"]
                rel = f"repeat-{repeat}/{shot['name']}"
                path = out / rel
                expected_files.add(rel)
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"screenshot seal differs: {shot['name']}")
                width, height, rows_png = read_png(path.read_bytes())
                require((width, height) == (shot["width"], shot["height"])
                        == PROFILES[profile][:2],
                        f"screenshot dimensions differ: {shot['name']}")
                if phase == "badges_visible":
                    for key, role, text in (
                        ("activity", "Group", None),
                        ("all", "Text", "7"),
                    ):
                        proof = receipt["badges"][key]
                        box = proof["bounds"]
                        owner = proof["owner_bounds"]
                        require(proof["role"] == role and proof["text"] == text,
                                f"badge DOM receipt differs: {key}")
                        require(box["x"] >= owner["x"] - .5
                                and box["y"] >= owner["y"] - .5
                                and box["x"] + box["width"]
                                    <= owner["x"] + owner["width"] + .5
                                and box["y"] + box["height"]
                                    <= owner["y"] + owner["height"] + .5,
                                f"badge is outside its owner bounds: {key}")
                        count_height = 32. if PROFILES[profile][-1] else 16.
                        expected_height = 6. if key == "activity" else count_height
                        require(box["height"] == expected_height, f"badge size differs: {key}")
                        color = bytes(proof["background_rgba"])
                        x0 = max(0, int(box["x"] + 1))
                        x1 = min(width, int(box["x"] + box["width"] - 1))
                        y0 = max(0, int(box["y"] + 1))
                        y1 = min(height, int(box["y"] + box["height"] - 1))
                        actual = sum(rows_png[y][4*x:4*x+4] == color
                                     for y in range(y0, y1) for x in range(x0, x1))
                        require(actual == proof["matching_pixels"] and actual >= 6,
                                f"independent badge pixel readback differs: {key}")
                images_by_profile[profile].append((phase, shot["sha256"]))
                image_count += 1
    require(set(rows) == expected_files
            and expected_files == {
                path.relative_to(out).as_posix() for path in out.rglob("*")
                if path.is_file() and path != out / "SHA256SUMS"
            }, "sealed evidence inventory differs")
    for profile, images in images_by_profile.items():
        require(images[:3] == images[3:], f"repeat screenshots differ: {profile}")
    return {
        "runs": len(pids),
        "profiles": len(PROFILES),
        "screenshots": image_count,
        "visible_windows": 0,
        "window_samples": window_samples,
        "transports": list(TRANSPORTS),
        "scope": "headless native Tab, arrow, Enter, controlled selection, badge clearing, and screenshot parity",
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
            name: run_profile(config, name, repeat, folder)
            for name in PROFILES
        }
    after, _ = inputs(args.config, args.config_sha256)
    require(config == after, "source or binary inputs changed during replay")
    report = {
        "config_sha256": args.config_sha256,
        "source_commit": config["source_commit"],
        "source_tree": config["source_tree"],
        "source_files": config["source_files"],
        "binary_sha256": config["binary_sha256"],
        "transports": list(TRANSPORTS),
        "runs": runs,
    }
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    print(json.dumps(verify(out, args.config, args.config_sha256,
                            digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

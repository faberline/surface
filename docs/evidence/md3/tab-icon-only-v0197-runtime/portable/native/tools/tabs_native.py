#!/usr/bin/env python3
"""Headless native replay for q97 icon-only Material Tabs."""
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

SECTION = "section-0"
SHOW = "tabs-demo-icons-show"
BACK = "tabs-demo-back"
THEME = "tabs-demo-theme"
RTL = "tabs-demo-rtl"
LARGE = "tabs-demo-large"
SCROLLABLE = "tabs-demo-scrollable"
PRIMARY = "tabs-demo-primary"
SECONDARY = "tabs-demo-secondary"
OVERVIEW = "tabs-demo-overview"
LOCK = "tabs-demo-lock"
ACTIVITY = "tabs-demo-activity"
PEOPLE = "tabs-demo-people"
HISTORY = "tabs-demo-history"
PRIMARY_ITEMS = ((OVERVIEW, "總覽"), (LOCK, "鎖定"), (ACTIVITY, "最新活動"),
                 (PEOPLE, "成員管理"), (HISTORY, "搜尋歷史記錄"))
SECONDARY_ITEMS = (("tabs-demo-all", "全部"), ("tabs-demo-private", "私密"),
                   ("tabs-demo-unread", "尚未閱讀"),
                   ("tabs-demo-mentions", "提及我的訊息"),
                   ("tabs-demo-archived", "已封存的項目"))
PROFILES = {
    "wide-light": (960, 800, False, False, False, False),
    "compact-dark-rtl-200": (320, 960, True, True, True, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")
CONFIG_FIELDS = {"source", "source_commit", "source_tree", "source_files",
                 "binary_manifest", "binary_sha256"}


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def selected(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("checked") is True or item.get("selected") is True


def config_inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS, "unexpected config fields")
    require(re.fullmatch(r"[0-9a-f]{40}", config.get("source_commit", ""))
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_tree", ""))
            and type(config.get("source_files")) is int and config["source_files"] > 0,
            "source pins must be filled from the committed candidate")
    source = Path(config["source"]).resolve(strict=True)
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    revision = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
        text=True, env=env).splitlines()
    tracked = subprocess.check_output(
        ["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"],
        text=True, env=env).splitlines()
    status = subprocess.check_output(
        ["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"],
        text=True, env=env)
    require(revision == [config["source_commit"], config["source_tree"]]
            and len(tracked) == config["source_files"] and not status,
            "source commit, tree, tracked file count, or clean status differs")
    required = {
        "crates/surface-material/src/tab_bar.rs": ("pub fn icon_only", "is_icon_only"),
        "examples/material-gallery/src/tabs_demo.rs": (
            "tabs-demo-icons-show", "tabs-demo-overview", "tabs-demo-history",
            "tabs-demo-overview-panel", "TabItem::icon_only"),
    }
    for relative, needles in required.items():
        text = (source / relative).read_text()
        require(all(needle in text for needle in needles),
                f"source lacks required icon-only Tabs entry point: {relative}")
    if not need_binaries:
        return config, None
    manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(SHA.fullmatch(config["binary_sha256"] or "")
            and digest(manifest) == config["binary_sha256"],
            "native binary manifest SHA-256 differs")
    binaries = {}
    for row in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        require(match is not None, "invalid native binary manifest row")
        checksum, name = match.groups()
        binary = manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and name not in binaries and binary.is_file()
                and not binary.is_symlink() and digest(binary) == checksum
                and os.access(binary, os.X_OK), f"invalid native binary: {name}")
        binaries[name] = checksum
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "manifest must contain Gallery and DevTools only")
    return config, binaries


def wait_for(app, predicate, message, timeout=6.):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)


def press_enter(app, target, events):
    trace = focus_by_tab(app, target)
    frame = wait_for(app, lambda current: current["interaction"]["focused"] == target,
                     f"Tab did not focus {target}")
    visible(frame, target)
    events.append({"event": "tab-focus", "target": target, "focus_trace": trace})
    app.key("enter")
    events.append({"event": "enter", "target": target})
    return settle(app)


def set_toggle(app, stable_id, target, events):
    frame = settle(app)
    if selected(frame, stable_id) != target:
        frame = press_enter(app, stable_id, events)
    frame = wait_for(app, lambda current: selected(current, stable_id) == target,
                     f"Could not set {stable_id} to {target}")
    return frame


def open_route(app, profile, width, height, dark, rtl, large, scrollable, events):
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"],
             frame["layout"]["viewport"]["height"]) == (width, height),
            f"wrong viewport for {profile}")
    if not has(frame, SHOW):
        press_enter(app, SECTION, events)
        frame = wait_for(app, lambda current: has(current, SHOW),
                         "Tabs action section did not open")
    press_enter(app, SHOW, events)
    frame = wait_for(app, lambda current: has(current, PRIMARY)
                     and has(current, OVERVIEW) and has(current, BACK),
                     "Icon-only Tabs route did not open")
    for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large),
                              (SCROLLABLE, scrollable)):
        frame = set_toggle(app, stable_id, target, events)
    require(selected(frame, THEME) is dark and selected(frame, RTL) is rtl
            and selected(frame, LARGE) is large
            and selected(frame, SCROLLABLE) is scrollable,
            f"Gallery controls differ from profile {profile}")
    return settle(app)


def assert_tabs(frame, rtl, scrollable):
    primary_list, secondary_list = node(frame, PRIMARY), node(frame, SECONDARY)
    require(primary_list.get("role", "").lower() == "tablist"
            and primary_list.get("name") == "工作區頁籤",
            "primary tablist name differs")
    require(secondary_list.get("role", "").lower() == "tablist"
            and secondary_list.get("name") == "訊息頁籤",
            "secondary tablist name differs")
    primary_count = 5 if scrollable else 3
    for index, (stable_id, name) in enumerate(PRIMARY_ITEMS[:primary_count]):
        tab = node(frame, stable_id)
        require(tab.get("role", "").lower() == "tab" and tab.get("name") == name,
                f"primary icon-only tab name or role differs: {stable_id}")
        require(not has(frame, f"{stable_id}-label"),
                f"icon-only tab unexpectedly has a visible label node: {stable_id}")
        require(tab.get("disabled") is (stable_id == LOCK),
                f"disabled state differs for {stable_id}")
        target = layout(frame, stable_id)["bounds"]
        require(abs(target["height"] - 48.) <= .5,
                f"tab target is not 48 dp: {stable_id}: {target}")
        icon_id = f"{stable_id}-icon"
        icon = layout(frame, icon_id)["bounds"]
        require(abs(icon["width"] - 24.) <= .5 and abs(icon["height"] - 24.) <= .5,
                f"icon artwork is not 24 dp: {stable_id}: {icon}")
    for stable_id, name in SECONDARY_ITEMS[:primary_count]:
        tab = node(frame, stable_id)
        require(tab.get("role", "").lower() == "tab" and tab.get("name") == name,
                f"secondary icon-only tab name or role differs: {stable_id}")
        require(not has(frame, f"{stable_id}-label"),
                f"secondary icon-only tab unexpectedly has a label node: {stable_id}")
    require(node(frame, OVERVIEW).get("selected") is True
            and node(frame, "tabs-demo-unread").get("selected") is True,
            "initial selected tabs differ")
    require(node(frame, OVERVIEW).get("tab_controls")
            == "tabs-demo-overview-panel"
            and has(frame, "tabs-demo-overview-panel")
            and node(frame, "tabs-demo-unread").get("tab_controls")
            == "tabs-demo-unread-panel"
            and has(frame, "tabs-demo-unread-panel")
            and node(frame, "tabs-demo-overview-panel").get("tab_panel_label")
            == [PRIMARY, OVERVIEW]
            and node(frame, "tabs-demo-unread-panel").get("tab_panel_label")
            == [SECONDARY, "tabs-demo-unread"],
            "selected workspace or message tab lacks its linked panel")
    if rtl:
        overview = layout(frame, OVERVIEW)["bounds"]
        activity = layout(frame, ACTIVITY)["bounds"]
        require(overview["x"] > activity["x"],
                "RTL physical order did not mirror logical tab order")
    return {"primary": primary_list["name"], "secondary": secondary_list["name"],
            "primary_names": [name for _, name in PRIMARY_ITEMS[:primary_count]],
            "secondary_names": [name for _, name in SECONDARY_ITEMS[:primary_count]],
            "visible_primary_tabs": primary_count, "label_nodes_absent": True,
            "icon_dp": 24, "target_height_dp": 48, "disabled_lock": True,
            "panel_links": ["tabs-demo-overview-panel", "tabs-demo-unread-panel"],
            "rtl_mirror": rtl}


def sample_windows(app, samples, phase):
    require(app.proc.poll() is None, f"Gallery exited during {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"visible Gallery window during {phase}")
    samples[phase] = count


def save(app, plan, title, frame, samples):
    shot = capture(app, plan, title, frame=frame)
    sample_windows(app, samples, title)
    width, height, _ = read_png((plan.out / shot["name"]).read_bytes())
    require((width, height) == (shot["width"], shot["height"]),
            "decoded screenshot dimensions differ from transport metadata")
    return shot


def run_profile(config, profile_name, repeat, root):
    width, height, dark, rtl, large, scrollable = PROFILES[profile_name]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    folder = root / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    log_root = root / "logs"
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder,
                           logs=log_root)
    events, samples = [], {}
    name = f"{profile_name}-repeat-{repeat}"
    with launch(plan, name, width, height) as app:
        sample_windows(app, samples, "ready")
        frame = open_route(app, profile_name, width, height, dark, rtl, large,
                           scrollable, events)
        semantics = assert_tabs(frame, rtl, scrollable)
        initial = save(app, plan, f"{profile_name}-initial", frame, samples)

        focus_trace = focus_by_tab(app, OVERVIEW)
        frame = wait_for(app, lambda current: current["interaction"]["focused"] == OVERVIEW,
                         "Tab did not focus the named selected tab")
        events.append({"event": "tab-focus", "target": OVERVIEW,
                       "focus_trace": focus_trace})
        direction = "left" if rtl else "right"
        app.key(direction)
        events.append({"event": "arrow", "key": direction, "from": OVERVIEW,
                       "expected": ACTIVITY})
        frame = wait_for(app, lambda current:
                         current["interaction"]["focused"] == ACTIVITY,
                         "Arrow navigation did not skip disabled Lock to Activity")
        require(node(frame, LOCK).get("disabled") is True
                and frame["interaction"]["focused"] != LOCK
                and node(frame, OVERVIEW).get("selected") is True,
                "disabled skip or manual activation state differs")
        require(node(frame, ACTIVITY).get("name") == "最新活動",
                "focused tab does not expose its localized name")
        app.key("enter")
        events.append({"event": "enter", "target": ACTIVITY})
        frame = wait_for(app, lambda current: node(current, ACTIVITY).get("selected") is True
                         and node(current, OVERVIEW).get("selected") is False,
                         "Enter did not select the focused tab")
        require(has(frame, "tabs-demo-activity-panel")
                and not has(frame, "tabs-demo-overview-panel")
                and node(frame, ACTIVITY).get("tab_controls")
                == "tabs-demo-activity-panel"
                and node(frame, "tabs-demo-unread").get("tab_controls")
                == "tabs-demo-unread-panel"
                and has(frame, "tabs-demo-unread-panel")
                and node(frame, "tabs-demo-activity-panel").get("tab_panel_label")
                == [PRIMARY, ACTIVITY]
                and node(frame, "tabs-demo-unread-panel").get("tab_panel_label")
                == [SECONDARY, "tabs-demo-unread"],
                "the active panel did not follow the selected tab")
        require(frame["interaction"]["focused"] == ACTIVITY,
                "Enter did not preserve focus on the selected tab")
        final = save(app, plan, f"{profile_name}-activity-panel", frame, samples)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    event_path = log_root / f"{name}.events.jsonl"
    event_path.write_text("".join(json.dumps(event, sort_keys=True) + "\n"
                                  for event in events))
    return {"profile": profile_name, "repeat": repeat, "pid": pid,
            "reaped": True, "viewport": [width, height], "dark": dark,
            "rtl": rtl, "text_scale": 2 if large else 1,
            "scrollable": scrollable, "window_samples": samples,
            "semantics": semantics,
            "focus_trace": [{"target": OVERVIEW}, {"target": ACTIVITY}],
            "disabled_skip_checked": True, "enter_selected": ACTIVITY,
            "active_panel": "tabs-demo-activity-panel",
            "event_log": event_path.relative_to(root).as_posix(),
            "gallery_log": (log_root / f"{name}.gallery.log").relative_to(root).as_posix(),
            "captures": {"initial": initial, "activity": final}}


def verify(out, config_path, config_sha, evidence_sha, offline_archive=False):
    out = out.resolve(strict=True)
    if not offline_archive:
        require(out.is_relative_to(Path("/tmp").resolve()),
                "live evidence output must stay under /tmp")
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config SHA differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_commit", ""))
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_tree", ""))
            and type(config.get("source_files")) is int and config["source_files"] > 0
            and SHA.fullmatch(config.get("binary_sha256", "")),
            "archive config pins are incomplete")
    if not offline_archive:
        live_config, _ = config_inputs(config_path, config_sha, need_binaries=True)
        require(live_config == config, "live source or binary pins differ from config")
    require(SHA.fullmatch(evidence_sha or "")
            and digest(out / "SHA256SUMS") == evidence_sha,
            "evidence SHA differs")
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
    require(set(report["runs"]) == {"1", "2"}, "two exact repeats are required")
    expected = {"report.json"}
    pids, parity = set(), {}
    images = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile, result in profiles.items():
            width, height, dark, rtl, large, scrollable = PROFILES[profile]
            require(result["reaped"] and result["pid"] not in pids,
                    "Gallery process was not uniquely reaped")
            pids.add(result["pid"])
            require(result["viewport"] == [width, height]
                    and result["dark"] is dark and result["rtl"] is rtl
                    and result["text_scale"] == (2 if large else 1)
                    and result["scrollable"] is scrollable
                    and result["enter_selected"] == ACTIVITY
                    and result["active_panel"] == "tabs-demo-activity-panel"
                    and result["disabled_skip_checked"] is True
                    and result["semantics"] == {
                        "primary": "工作區頁籤", "secondary": "訊息頁籤",
                        "primary_names": [name for _, name in PRIMARY_ITEMS[:5 if scrollable else 3]],
                        "secondary_names": [name for _, name in SECONDARY_ITEMS[:5 if scrollable else 3]],
                        "visible_primary_tabs": 5 if scrollable else 3,
                        "label_nodes_absent": True, "icon_dp": 24,
                        "target_height_dp": 48, "disabled_lock": True,
                        "panel_links": ["tabs-demo-overview-panel", "tabs-demo-unread-panel"],
                        "rtl_mirror": rtl},
                    f"profile or native semantics receipt differs: {profile}")
            require(result["window_samples"] and all(
                count == 0 for count in result["window_samples"].values()),
                "visible-window evidence is not all zero")
            for key in ("event_log", "gallery_log"):
                expected.add(result[key])
                require((out / result[key]).is_file(), f"missing log: {result[key]}")
            events = [json.loads(line) for line in
                      (out / result["event_log"]).read_text().splitlines()]
            require(any(e.get("event") == "enter" and e.get("target") == SHOW
                        for e in events)
                    and any(e.get("event") == "tab-focus" and e.get("target") == OVERVIEW
                            for e in events)
                    and any(e.get("event") == "arrow" and e.get("expected") == ACTIVITY
                            for e in events)
                    and any(e.get("event") == "enter" and e.get("target") == ACTIVITY
                            for e in events), "replay transcript lacks real keyboard actions")
            require(set(result["captures"]) == {"initial", "activity"},
                    "capture inventory differs")
            for capture_name, shot in result["captures"].items():
                relative = f"repeat-{repeat}/{profile}/{shot['name']}"
                path = out / relative
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"capture differs: {relative}")
                png_width, png_height, _ = read_png(path.read_bytes())
                require((png_width, png_height) == (width, height)
                        and shot["scale"] == 1, "PNG dimensions or scale differ")
                parity.setdefault((profile, capture_name), []).append(shot["sha256"])
                expected.add(relative)
                images += 1
    require(all(len(values) == 2 and values[0] == values[1]
                for values in parity.values()), "repeat PNG hashes differ")
    actual = {p.relative_to(out).as_posix() for p in out.rglob("*")
              if p.is_file() and p != out / "SHA256SUMS"}
    require(set(rows) == expected == actual, "sealed evidence inventory differs")
    return {"runs": len(pids), "profiles": len(PROFILES), "screenshots": images,
            "visible_windows": 0, "transports": list(TRANSPORTS),
            "repeat_png_parity": "byte-identical", "offline_archive": offline_archive,
            "limits": ["No browser WebGPU proof", "No spoken VoiceOver proof"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--check-source", action="store_true")
    modes.add_argument("--check-inputs", action="store_true")
    modes.add_argument("--run", action="store_true")
    modes.add_argument("--verify", action="store_true")
    modes.add_argument("--verify-archive", action="store_true")
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    if args.check_source:
        config, _ = config_inputs(args.config, args.config_sha256, need_binaries=False)
        print(json.dumps({key: config[key] for key in
                          ("source_commit", "source_tree", "source_files")}, indent=2))
        return
    if args.verify or args.verify_archive:
        require(args.out is not None and args.evidence_sha256 is not None,
                "verify needs output and evidence SHA")
        print(json.dumps(verify(args.out, args.config, args.config_sha256,
                                args.evidence_sha256,
                                offline_archive=args.verify_archive), indent=2))
        return
    config, _ = config_inputs(args.config, args.config_sha256, need_binaries=True)
    if args.check_inputs:
        print(json.dumps({key: config[key] for key in
                          ("source_commit", "source_tree", "source_files", "binary_sha256")},
                         indent=2))
        return
    require(args.out is not None, "run needs a new output path")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "choose a new output path under /tmp")
    out.mkdir(mode=0o700)
    (out / "logs").mkdir()
    runs = {str(repeat): {profile: run_profile(config, profile, repeat, out)
                          for profile in PROFILES} for repeat in (1, 2)}
    require(config == config_inputs(args.config, args.config_sha256, True)[0],
            "source or native binary inputs changed during replay")
    report = {"config_sha256": args.config_sha256,
              "source_commit": config["source_commit"],
              "source_tree": config["source_tree"],
              "source_files": config["source_files"],
              "binary_sha256": config["binary_sha256"],
              "transports": list(TRANSPORTS), "runs": runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()))
    print(json.dumps(verify(out, args.config, args.config_sha256,
                            digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

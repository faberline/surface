#!/usr/bin/env python3
"""Headless native replay for App bar Badge composition in Material Gallery."""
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

SECTION = "section-1"
SHOW = "app-bar-badge-demo-show"
BACK = "app-bar-badge-demo-back"
THEME = "app-bar-badge-demo-theme"
RTL = "app-bar-badge-demo-rtl"
LARGE = "app-bar-badge-demo-large"
INBOX = "app-bar-badge-demo-inbox"
ACTIVITY = "app-bar-badge-demo-activity"
RESET = "app-bar-badge-demo-reset"
BAR = "app-bar-badge-demo-bar"
COUNT_TEXT = "999+"
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "compact-dark-rtl-200": (320, 960, True, True, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}")
CONFIG_FIELDS = {"source", "source_commit", "source_tree", "source_files",
                 "binary_manifest", "binary_sha256"}


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def selected(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("checked") is True or item.get("selected") is True


def wait_for(app, predicate, message, timeout=5.):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)


def config_inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS, "unexpected config fields")
    require(re.fullmatch(r"[0-9a-f]{40}", config["source_commit"] or "")
            and re.fullmatch(r"[0-9a-f]{40}", config["source_tree"] or "")
            and type(config["source_files"]) is int and config["source_files"] > 0,
            "source pins must name the committed candidate")
    source = Path(config["source"]).resolve(strict=True)
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    revision = subprocess.check_output(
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
    require(revision == [config["source_commit"], config["source_tree"]]
            and len(tracked) == config["source_files"] and not status,
            "source commit, tree, file count, or clean status differs")
    required = {
        "examples/material-gallery/src/app_bar_badge_demo.rs": (
            SHOW, INBOX, ACTIVITY, "999+", "app-bar-badge-demo-count-clearance",
        ),
        "examples/material-gallery/src/lib.rs": ("app_bar_badges", "app_bar_badge_demo"),
        "crates/surface-material/src/badge.rs": ("DOT_SIZE: f32 = 6.", "LABEL_SIZE: f32 = 16."),
        "crates/surface-material/src/icon_button.rs": ("const MIN_TARGET: f32 = 48.",),
    }
    for relative, needles in required.items():
        text = (source / relative).read_text()
        require(all(needle in text for needle in needles),
                f"source pin lacks required App bar Badge entry points: {relative}")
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
                and name not in binaries and binary.is_file() and not binary.is_symlink()
                and digest(binary) == checksum and os.access(binary, os.X_OK),
                f"invalid native binary: {name}")
        binaries[name] = checksum
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "manifest must contain Gallery and DevTools only")
    return config, binaries


def enter_by_tab(app, stable_id, events, focus_after=None):
    trace = focus_by_tab(app, stable_id)
    frame = wait_for(app, lambda snap: snap["interaction"]["focused"] == stable_id,
                     f"Tab did not focus {stable_id}")
    visible(frame, stable_id)
    events.append({"event": "tab-focus", "target": stable_id, "focus_trace": trace})
    app.key("enter")
    expected_focus = focus_after or stable_id
    events.append({"event": "enter", "target": stable_id,
                   "focus_after": expected_focus})
    return wait_for(app, lambda snap: snap["interaction"]["focused"] == expected_focus,
                    f"Enter did not retain or move focus as expected for {stable_id}")


def set_control(app, stable_id, target, events):
    frame = settle(app)
    if selected(frame, stable_id) != target:
        frame = enter_by_tab(app, stable_id, events)
    frame = settle(app)
    require(selected(frame, stable_id) is target,
            f"could not set control {stable_id} to {target}")
    return frame


def configure(app, profile_name, width, height, dark, rtl, large, events):
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"],
             frame["layout"]["viewport"]["height"]) == (width, height),
            f"wrong viewport for {profile_name}")
    # The section tabs use roving focus. Select the Actions section through
    # semantic activation, then use real Tab and Enter for the Gallery route.
    if not has(frame, SHOW):
        app.activate(SECTION)
        events.append({"event": "semantic-activate", "target": SECTION})
        wait_for(app, lambda current: has(current, SHOW),
                 "Actions section did not show the App bar Badge route")
    frame = enter_by_tab(app, SHOW, events, focus_after=BACK)
    frame = wait_for(app, lambda current: has(current, INBOX) and has(current, ACTIVITY),
                     "App bar Badge route did not open")
    require(has(frame, BAR), "App bar root is missing")
    for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        frame = set_control(app, stable_id, target, events)
    require(selected(frame, THEME) is dark and selected(frame, RTL) is rtl
            and selected(frame, LARGE) is large,
            "theme, direction, or text scale differs from the requested profile")
    return settle(app)


def semantic_badges(frame, count_height):
    nodes = frame["dom"]["nodes"]
    count_index, count_text = next(
        ((i, item) for i, item in enumerate(nodes)
         if COUNT_TEXT in (item.get("text") or "")), (None, None)
    )
    require(count_text is not None, "capped count label 999+ is missing")
    count_badge = None
    parent = count_text.get("parent")
    while isinstance(parent, int) and 0 <= parent < len(nodes):
        item = nodes[parent]
        background = (item.get("style") or {}).get("background")
        bounds = frame["layout"]["nodes"][parent]["bounds"]
        if background and background[3] > 0 and abs(bounds["height"] - count_height) < .5:
            count_badge = (parent, item, bounds, background)
            break
        parent = item.get("parent")
    require(count_badge is not None, "count badge face geometry is missing")
    _, _, count_bounds, error = count_badge
    dots = []
    for i, item in enumerate(nodes):
        style = item.get("style") or {}
        bounds = frame["layout"]["nodes"][i]["bounds"]
        if style.get("background") == error and abs(bounds["width"] - 6.) < .5 \
                and abs(bounds["height"] - 6.) < .5:
            dots.append((i, item, bounds))
    require(len(dots) == 1, f"expected one distinct 6 dp dot, found {len(dots)}")
    return count_bounds, error, dots[0][2]


def geometry(frame, rtl, width, large):
    inbox, activity = node(frame, INBOX), node(frame, ACTIVITY)
    require(inbox.get("role", "").lower() == "button"
            and activity.get("role", "").lower() == "button",
            "badge owners are not named buttons")
    require(inbox.get("name") == "收件匣，1,234 封未讀訊息"
            and activity.get("name") == "最新活動，有新的通知",
            "full localized owner names differ")
    inbox_box, activity_box = layout(frame, INBOX)["bounds"], layout(frame, ACTIVITY)["bounds"]
    inbox_icon = layout(frame, f"{INBOX}-icon")["bounds"]
    activity_icon = layout(frame, f"{ACTIVITY}-icon")["bounds"]
    for owner, art, owner_id in ((inbox_box, inbox_icon, INBOX),
                                 (activity_box, activity_icon, ACTIVITY)):
        require((owner["width"], owner["height"]) == (48., 48.),
                f"{owner_id} target is not 48 dp: {owner}")
        require((art["width"], art["height"]) == (24., 24.)
                and owner["x"] <= art["x"] <= owner["x"] + owner["width"] - 24.
                and owner["y"] <= art["y"] <= owner["y"] + owner["height"] - 24.,
                f"{owner_id} artwork is not centered 24 dp: {art}")
    require((activity_box["x"] < inbox_box["x"]) is (not rtl),
            "app bar actions did not mirror in RTL")
    count_height = 32. if large else 16.
    count_box, error, dot_box = semantic_badges(frame, count_height)
    require(count_box["width"] > count_height,
            f"capped badge is not a wide {count_height:g} dp pill: {count_box}")
    require((dot_box["width"], dot_box["height"]) == (6., 6.),
            f"dot is not 6 dp: {dot_box}")
    trailing_inside = ((dot_box["x"] + dot_box["width"] / 2.
                        > activity_icon["x"] + activity_icon["width"] / 2.) is (not rtl))
    require(trailing_inside, "dot is not on the logical upper-trailing icon edge")
    count_trailing = ((count_box["x"] + count_box["width"] / 2.
                       > inbox_icon["x"] + inbox_icon["width"] / 2.) is (not rtl))
    require(count_trailing, "count is not on the logical upper-trailing icon edge")
    require(abs(dot_box["y"] - activity_icon["y"]) <= 2.
            and abs(count_box["y"] + count_box["height"] - inbox_icon["y"] - 14.) < .5,
            "badge artwork is not at the upper edge of its icon")
    require(min(count_box["x"], count_box["y"], dot_box["x"], dot_box["y"]) >= 0.
            and max(count_box["x"] + count_box["width"],
                    dot_box["x"] + dot_box["width"]) <= width,
            "badge artwork escapes the viewport")
    visible(frame, INBOX, 48.)
    visible(frame, ACTIVITY, 48.)
    return {"inbox_target": inbox_box, "activity_target": activity_box,
            "inbox_icon": inbox_icon, "activity_icon": activity_icon,
            "count_badge": count_box, "dot_badge": dot_box, "error_rgba": error}


def assert_remaining_badges(frame, *, dot, count):
    nodes = frame["dom"]["nodes"]
    has_count = any(COUNT_TEXT in (item.get("text") or "") for item in nodes)
    require(has_count is count, "visible capped count state differs")
    dots = []
    for index, item in enumerate(nodes):
        background = (item.get("style") or {}).get("background")
        bounds = frame["layout"]["nodes"][index]["bounds"]
        if background and background[3] > 0 \
                and abs(bounds["width"] - 6.) < .5 and abs(bounds["height"] - 6.) < .5:
            dots.append(bounds)
    require(len(dots) == int(dot), "visible 6 dp dot state differs")


def badge_pixel_proof(path, measured):
    width, height, rows = read_png(Path(path).read_bytes())
    samples = {}
    for name in ("count_badge", "dot_badge"):
        bounds = measured[name]
        x = int(bounds["x"] + bounds["width"] / 2.)
        y = int(bounds["y"] + (2. if name == "count_badge" else bounds["height"] / 2.))
        require(0 <= x < width and 0 <= y < height, f"{name} sample leaves the PNG")
        rgba = list(rows[y][4 * x:4 * x + 4])
        require(rgba == measured["error_rgba"], f"{name} Error-color pixel differs: {rgba}")
        samples[name] = {"point": [x, y], "rgba": rgba}
    return samples


def sample_windows(app, samples, phase):
    require(app.proc.poll() is None, f"Gallery exited during {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"visible Gallery window during {phase}")
    samples[phase] = count


def save(app, plan, title, frame, samples, badge_geometry=None):
    shot = capture(app, plan, title, frame=frame)
    sample_windows(app, samples, title)
    width, height, _ = read_png((plan.out / shot["name"]).read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "PNG dimensions differ from the logical viewport")
    if badge_geometry is not None:
        shot["badge_pixels"] = badge_pixel_proof(plan.out / shot["name"], badge_geometry)
    return shot


def run_profile(config, profile_name, repeat, root):
    width, height, dark, rtl, large = PROFILES[profile_name]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    folder = root / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    logs = root / "logs"
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder, logs=logs)
    events, windows = [], {}
    name = f"repeat-{repeat}-{profile_name}"
    with launch(plan, name, width, height) as app:
        sample_windows(app, windows, "ready")
        frame = configure(app, profile_name, width, height, dark, rtl, large, events)
        measured = geometry(frame, rtl, width, large)
        assert_remaining_badges(frame, dot=True, count=True)
        initial = save(app, plan, f"{profile_name}-initial", frame, windows, measured)

        inbox_trace = focus_by_tab(app, INBOX)
        frame = wait_for(app, lambda snap: snap["interaction"]["focused"] == INBOX,
                         "Tab did not focus the named Inbox action")
        events.append({"event": "tab-focus", "target": INBOX, "focus_trace": inbox_trace})
        app.key("enter")
        events.append({"event": "enter", "target": INBOX})
        frame = wait_for(app, lambda snap:
                         snap["interaction"]["focused"] == INBOX
                         and node(snap, INBOX).get("name") == "收件匣"
                         and COUNT_TEXT not in [item.get("text") for item in snap["dom"]["nodes"]],
                         "Inbox acknowledgement did not clear its count and retain focus")
        require(node(frame, ACTIVITY).get("name") == "最新活動，有新的通知",
                "Inbox acknowledgement changed the independent Activity state")
        assert_remaining_badges(frame, dot=True, count=False)
        after_inbox = save(app, plan, f"{profile_name}-inbox-acknowledged", frame, windows)

        activity_trace = focus_by_tab(app, ACTIVITY)
        frame = wait_for(app, lambda snap: snap["interaction"]["focused"] == ACTIVITY,
                         "Tab did not focus the named Activity action")
        events.append({"event": "tab-focus", "target": ACTIVITY,
                       "focus_trace": activity_trace})
        app.key("enter")
        events.append({"event": "enter", "target": ACTIVITY})
        frame = wait_for(app, lambda snap:
                         snap["interaction"]["focused"] == ACTIVITY
                         and node(snap, ACTIVITY).get("name") == "最新活動"
                         and node(snap, INBOX).get("name") == "收件匣",
                         "Activity acknowledgement did not retain focus or preserve Inbox")
        assert_remaining_badges(frame, dot=False, count=False)
        final = save(app, plan, f"{profile_name}-both-acknowledged", frame, windows)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    event_path = logs / f"{name}.events.jsonl"
    event_path.write_text("".join(json.dumps(event, ensure_ascii=False, sort_keys=True) + "\n"
                                  for event in events))
    return {
        "profile": profile_name, "repeat": repeat, "pid": pid, "reaped": True,
        "viewport": [width, height], "dark": dark, "rtl": rtl,
        "text_scale": 2 if large else 1, "window_samples": windows,
        "geometry": measured,
        "owners": {"initial": {"inbox": "收件匣，1,234 封未讀訊息",
                                "activity": "最新活動，有新的通知"},
                   "after_inbox_ack": {"inbox": "收件匣",
                                       "activity": "最新活動，有新的通知"},
                   "after_activity_ack": {"inbox": "收件匣", "activity": "最新活動"}},
        "focus_retained": [INBOX, ACTIVITY],
        "event_log": event_path.relative_to(root).as_posix(),
        "gallery_log": (logs / f"{name}.gallery.log").relative_to(root).as_posix(),
        "captures": {"initial": initial, "inbox_acknowledged": after_inbox,
                     "both_acknowledged": final},
    }


def verify(out, config_path, config_sha, evidence_sha, offline_archive=False):
    out = out.resolve(strict=True)
    if not offline_archive:
        require(out.is_relative_to(Path("/tmp").resolve()),
                "live evidence output must stay under /tmp")
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_commit", ""))
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_tree", ""))
            and type(config.get("source_files")) is int and config["source_files"] > 0
            and SHA.fullmatch(config.get("binary_sha256", "")),
            "archive config pins are incomplete")
    if not offline_archive:
        live, _ = config_inputs(config_path, config_sha, need_binaries=True)
        require(live == config, "live inputs changed during replay")
    require(SHA.fullmatch(evidence_sha or "") and digest(out / "SHA256SUMS") == evidence_sha,
            "evidence SHA-256 differs")
    rows = {}
    for line in (out / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "invalid evidence manifest row")
        checksum, name = match.groups()
        rel = Path(name)
        path = out / rel
        require(not rel.is_absolute() and ".." not in rel.parts and name not in rows
                and path.is_file() and not path.is_symlink() and digest(path) == checksum,
                f"invalid evidence file: {name}")
        rows[name] = checksum
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_files"] == config["source_files"]
            and report["binary_sha256"] == config["binary_sha256"]
            and report["transports"] == list(TRANSPORTS), "report pins differ")
    require(set(report["runs"]) == {"1", "2"}, "two repeats are required")
    expected = {"report.json"}
    parity = {}
    pids = set()
    image_count = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile_name, result in profiles.items():
            width, height, dark, rtl, large = PROFILES[profile_name]
            require(result["reaped"] and result["pid"] not in pids,
                    "Gallery process was not uniquely reaped")
            pids.add(result["pid"])
            require(result["viewport"] == [width, height] and result["dark"] is dark
                    and result["rtl"] is rtl and result["text_scale"] == (2 if large else 1),
                    "profile receipt differs")
            require(result["window_samples"] and all(value == 0
                    for value in result["window_samples"].values()),
                    "visible-window evidence is not all zero")
            require(result["focus_retained"] == [INBOX, ACTIVITY],
                    "focus-retention receipt differs")
            owners = result["owners"]
            require(owners["initial"] == {"inbox": "收件匣，1,234 封未讀訊息",
                                           "activity": "最新活動，有新的通知"}
                    and owners["after_inbox_ack"] == {"inbox": "收件匣",
                                                       "activity": "最新活動，有新的通知"}
                    and owners["after_activity_ack"] == {"inbox": "收件匣",
                                                          "activity": "最新活動"},
                    "independent badge owner state differs")
            geometry_data = result["geometry"]
            require(geometry_data["inbox_target"]["width"] == 48.
                    and geometry_data["activity_target"]["width"] == 48.
                    and geometry_data["inbox_icon"]["width"] == 24.
                    and geometry_data["activity_icon"]["width"] == 24.
                    and geometry_data["count_badge"]["height"] == (32. if large else 16.)
                    and geometry_data["dot_badge"]["width"] == 6.,
                    "badge geometry receipt differs")
            for key in ("event_log", "gallery_log"):
                rel = result[key]
                require((out / rel).is_file(), f"missing replay log {rel}")
                expected.add(rel)
            process_log = (out / result["gallery_log"]).read_text()
            require(not re.search(r"/(?:Users|private/tmp|tmp)/[^ ]+", process_log)
                    and not any(marker in process_log.lower() for marker in
                                ("authorization:", "password:", "api_key:")),
                    "Gallery process log is not sanitized")
            events = [json.loads(line) for line in
                      (out / result["event_log"]).read_text().splitlines()]
            require(any(event.get("target") == SECTION and event.get("event") == "semantic-activate"
                        for event in events)
                    and any(event.get("target") == SHOW and event.get("event") == "enter"
                            and event.get("focus_after") == BACK for event in events)
                    and all(any(event.get("target") == target and event.get("event") == "enter"
                                for event in events) for target in (INBOX, ACTIVITY)),
                    "event transcript omits semantic setup or real keyboard actions")
            require(set(result["captures"]) == {"initial", "inbox_acknowledged",
                                                  "both_acknowledged"},
                    "capture state inventory differs")
            for capture_name, shot in result["captures"].items():
                relative = f"repeat-{repeat}/{profile_name}/{shot['name']}"
                path = out / relative
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"capture differs: {relative}")
                png_width, png_height, _ = read_png(path.read_bytes())
                require((png_width, png_height) == (width, height) and shot["scale"] == 1,
                        "capture dimensions or scale differ")
                if capture_name == "initial":
                    require(set(shot["badge_pixels"]) == {"count_badge", "dot_badge"},
                            "initial badge pixel proof is missing")
                    measured = result["geometry"]
                    for badge_name, sample in shot["badge_pixels"].items():
                        x, y = sample["point"]
                        _, _, pixel_rows = read_png(path.read_bytes())
                        require(sample["rgba"] == measured["error_rgba"]
                                and list(pixel_rows[y][4*x:4*x+4]) == sample["rgba"],
                                f"badge pixel proof differs for {badge_name}")
                transport_pngs = shot["transport_pngs"]
                require(set(transport_pngs) == set(TRANSPORTS),
                        "transport screenshot inventory differs")
                transported = []
                for transport, receipt in transport_pngs.items():
                    transport_relative = f"repeat-{repeat}/{profile_name}/{receipt['name']}"
                    transport_path = out / transport_relative
                    require(transport_path.is_file()
                            and digest(transport_path) == receipt["sha256"],
                            f"transport PNG receipt differs: {transport_relative}")
                    data = transport_path.read_bytes()
                    transported.append(data)
                    expected.add(transport_relative)
                    image_count += 1
                require(transported[0] == transported[1] == transported[2],
                        f"Page.screenshot, CLI, and MCP PNG bytes differ for {capture_name}")
                parity.setdefault((profile_name, capture_name), []).append(shot["sha256"])
    require(all(len(hashes) == 2 and hashes[0] == hashes[1]
                for hashes in parity.values()), "repeat PNG hashes differ")
    require(image_count == len(PROFILES) * 2 * 3 * len(TRANSPORTS),
            "expected every state and screenshot transport in both repeats")
    actual = {p.relative_to(out).as_posix() for p in out.rglob("*")
              if p.is_file() and p != out / "SHA256SUMS"}
    require(set(rows) == expected == actual, "sealed file inventory differs")
    return {"runs": len(pids), "profiles": len(PROFILES), "screenshots": image_count,
            "visible_windows": 0, "transports": list(TRANSPORTS),
            "repeat_png_parity": "byte-identical", "offline_archive": offline_archive,
            "limits": ["No Browser or WebGPU proof", "No spoken VoiceOver proof"]}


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
                "verify needs output and evidence SHA-256")
        print(json.dumps(verify(args.out, args.config, args.config_sha256,
                                args.evidence_sha256, offline_archive=args.verify_archive),
                         indent=2))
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
    require(config == config_inputs(args.config, args.config_sha256,
                                    need_binaries=True)[0],
            "source or native binaries changed during replay")
    report = {"config_sha256": args.config_sha256,
              "source_commit": config["source_commit"],
              "source_tree": config["source_tree"],
              "source_files": config["source_files"],
              "binary_sha256": config["binary_sha256"],
              "transports": list(TRANSPORTS), "runs": runs}
    (out / "report.json").write_text(json.dumps(report, ensure_ascii=False,
                                                 indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    ))
    print(json.dumps(verify(out, args.config, args.config_sha256,
                            digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

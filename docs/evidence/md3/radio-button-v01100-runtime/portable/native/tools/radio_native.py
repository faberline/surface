#!/usr/bin/env python3
"""Headless native Radio replay. This tool does not change OS settings."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import capture, layout, node, settle, visible
from window_check import onscreen_windows

SHOW = "radio-demo-show"
BACK = "radio-demo-back"
THEME = "radio-demo-theme"
RTL = "radio-demo-rtl"
LARGE = "radio-demo-large-text"
LAYOUT = "radio-demo-layout"
CLEAR = "radio-demo-clear"
GROUP = "radio-demo-frequency"
IDS = ("radio-demo-daily", "radio-demo-locked", "radio-demo-weekly", "radio-demo-monthly")
NAMES = ("每天", "即時通知", "每週一通知", "每月")
LOCKED, WEEKLY, MONTHLY = IDS[1], IDS[2], IDS[3]
PROFILES = (("wide-light", 960, 800, False),
            ("wide-dark", 960, 800, True),
            ("compact-dark-rtl-200", 320, 640, True),
            ("wide-forced-colors-preview", 960, 800, False))
COMPACT = "compact-dark-rtl-200"
FORCED = "wide-forced-colors-preview"
SHA = re.compile(r"[0-9a-f]{64}\Z")


def pinned(root, manifest, expected):
    root = root.resolve(strict=True)
    require(SHA.fullmatch(expected or "") and digest(manifest) == expected,
            "manifest SHA-256 differs")
    entries = {}
    for line in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "invalid manifest line")
        checksum, name = match.groups()
        part = Path(name)
        path = root / part
        require(not part.is_absolute() and ".." not in part.parts and name not in entries
                and path.is_file() and not path.is_symlink()
                and path.resolve().is_relative_to(root) and digest(path) == checksum,
                f"invalid manifest entry: {name}")
        entries[name] = checksum
    return entries


def inputs(config_path, expected, source_only=False):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    required = {"source", "source_manifest", "source_sha256", "source_commit",
                "source_tree", "source_files", "binary_manifest", "binary_sha256"}
    require(set(config) == required, "wrong config fields")
    source = Path(config["source"]).resolve(strict=True)
    files = pinned(source, Path(config["source_manifest"]), config["source_sha256"])
    actual = {p.relative_to(source).as_posix() for p in source.rglob("*")
              if (p.is_file() or p.is_symlink())
              and p.relative_to(source).parts[0] != ".git"}
    require(len(files) == config["source_files"] and set(files) == actual,
            "source inventory differs")
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    rev = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
                                  text=True, env=env).splitlines()
    status = subprocess.check_output(["git", "-C", str(source), "status", "--porcelain"],
                                     text=True, env=env)
    require(rev == [config["source_commit"], config["source_tree"]] and not status,
            "source commit, tree, or clean status differs")
    if source_only:
        return config, None
    manifest = Path(config["binary_manifest"]).resolve(strict=True)
    binaries = pinned(manifest.parent, manifest, config["binary_sha256"])
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "native binary inventory differs")
    return config, manifest.parent


def frame_node(frame, stable_id):
    return node(frame, stable_id)


def check_radio(frame, stable_id, name, checked):
    item = frame_node(frame, stable_id)
    require(item.get("name") == name, f"native name differs for {stable_id}: {item}")
    require(item.get("checked") is checked, f"native checked differs for {stable_id}: {item}")
    require(item.get("disabled", False) is (stable_id == LOCKED),
            f"native disabled differs for {stable_id}: {item}")
    return item


def visible_windows(app, samples, phase):
    require(app.proc.poll() is None, "Gallery exited before sample")
    samples[phase] = onscreen_windows(app.proc.pid)
    require(samples[phase] == 0, f"visible Gallery window in {phase}")


def verify_frame(frame, profile, selected=WEEKLY):
    name, width, height, dark = profile
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height),
            f"{name}: viewport differs: {viewport}")
    group = frame_node(frame, GROUP)
    group_index = next(i for i, item in enumerate(frame["dom"]["nodes"])
                       if item.get("stable_id") == GROUP)
    require(group.get("role") == "RadioGroup" and group.get("name") == "通知頻率",
            f"{name}: native radio group semantics differ: {group}")
    for stable_id, accessible_name in zip(IDS, NAMES):
        item = check_radio(frame, stable_id, accessible_name, stable_id == selected)
        require(item.get("role") == "Radio" and item.get("parent") == group_index,
                f"{name}: {stable_id} is not a direct native radio group member")
        bounds = layout(frame, stable_id)["bounds"]
        require(bounds["width"] >= 48 and bounds["height"] >= 48,
                f"{name}: {stable_id} misses 48 dp target: {bounds}")
        if stable_id == selected:
            visible(frame, stable_id, 48.)
        # The stable ID is optional on unrelated/native helper nodes. Resolve
        # each control by its authored ID and check it only when present.
        require(item.get("stable_id") in (None, stable_id),
                f"{name}: unexpected stable ID for {stable_id}")
    for control, selected in ((THEME, dark), (RTL, name == COMPACT),
                              (LARGE, name == COMPACT), (LAYOUT, False)):
        require(frame_node(frame, control).get("selected", False) is selected,
                f"{name}: display control differs: {control}")
    return {"viewport": viewport, "group": {"name": group["name"],
            "stable_id": group.get("stable_id")},
            "radios": {key: {"name": frame_node(frame, key)["name"],
                             "checked": frame_node(frame, key)["checked"],
                             "disabled": frame_node(frame, key).get("disabled", False),
                             "stable_id": frame_node(frame, key).get("stable_id"),
                             "bounds": layout(frame, key)["bounds"]} for key in IDS}}


def configure(app, profile):
    name, _, _, dark = profile
    app.activate(SHOW)
    frame = settle(app)
    if dark:
        app.activate(THEME)
        frame = settle(app)
    if name == COMPACT:
        app.activate(RTL)
        frame = settle(app)
        app.activate(LARGE)
        frame = settle(app)
    require(frame_node(frame, BACK).get("role") == "Button", f"{name}: route did not open")
    tab_trace = focus_by_tab(app, WEEKLY)
    frame = settle(app)
    require(frame["interaction"]["focused"] == WEEKLY,
            f"{name}: selected radio was not the group's Tab entry")
    return frame, tab_trace


def keyboard_and_disabled(app, trace):
    sequence = (("ArrowRight", MONTHLY), ("ArrowDown", IDS[0]),
                ("ArrowRight", WEEKLY), ("ArrowUp", IDS[0]), ("ArrowLeft", MONTHLY))
    moves = []
    for key, target in sequence:
        app.key(key.removeprefix("Arrow").lower())
        frame = settle(app)
        require(frame["interaction"]["focused"] == target,
                f"{key} did not move focus to {target}")
        checked = [stable_id for stable_id in IDS
                   if frame_node(frame, stable_id).get("checked") is True]
        require(checked == [target], f"{key} did not select {target}: {checked}")
        moves.append({"key": key, "target": target, "checked": checked})
    before = settle(app)
    error = app.wire("Action.activate", {"id": LOCKED}, expected_error="disabled")
    after = settle(app)
    require(after["interaction"]["focused"] == before["interaction"]["focused"]
            and [frame_node(after, stable_id).get("checked") for stable_id in IDS]
            == [frame_node(before, stable_id).get("checked") for stable_id in IDS],
            "disabled radio activation changed focus or selection")
    return {"tab_trace": trace, "moves": moves,
            "disabled": {"id": LOCKED, "error": error,
                         "focus_unchanged": True, "selection_unchanged": True}}


def choose_from_empty(app):
    app.activate(CLEAR)
    trace = focus_by_tab(app, IDS[0])
    before = settle(app)
    require(before["interaction"]["focused"] == IDS[0]
            and all(frame_node(before, key).get("checked") is not True for key in IDS),
            "Tab entry changed an empty Radio group")
    app.key("space")
    after = settle(app)
    chosen = [key for key in IDS if frame_node(after, key).get("checked") is True]
    require(after["interaction"]["focused"] == IDS[0] and chosen == [IDS[0]],
            "Space did not select only the first Radio")
    return after, {"tab_trace": trace, "before": [], "focus": IDS[0],
                   "key": "Space", "after": chosen}


def selected_dot_sample(frame, png_path, selected):
    width, height, rows = read_png(png_path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "screenshot dimensions differ from the logical viewport")
    dot = frame_node(frame, selected + "-dot")
    bounds = layout(frame, selected + "-dot")["bounds"]
    expected = dot.get("style", {}).get("background")
    require(type(expected) is list and len(expected) == 4,
            "selected dot has no RGBA background token")
    x = int(bounds["x"] + bounds["width"] / 2)
    y = int(bounds["y"] + bounds["height"] / 2)
    actual = list(rows[y][4 * x:4 * x + 4])
    require(actual == expected, f"selected Radio dot pixel differs: {actual} != {expected}")
    return {"id": selected + "-dot", "point": [x, y],
            "rgba": actual, "bounds": bounds}


def pose(plan, profile, repeat):
    name, width, height, _ = profile
    plan.native_args = ["--forced-colors", "light"] if name == FORCED else []
    phases = {}
    captures = []
    with launch(plan, f"repeat-{repeat}-{name}", width, height) as app:
        visible_windows(app, phases, "ready")
        frame, tab_trace = configure(app, profile)
        before = verify_frame(frame, profile)
        visible_windows(app, phases, "configured")
        shot = capture(app, plan, name, frame=frame)
        captures.append({"shot": shot, "frame": frame, "state": before,
                         "paint": selected_dot_sample(frame, plan.out / shot["name"], WEEKLY)})
        visible_windows(app, phases, "captured")
        keyboard = None
        if name == "wide-light":
            keyboard = keyboard_and_disabled(app, tab_trace)
            frame = settle(app)
            shot = capture(app, plan, "wide-light-keyboard", frame=frame)
            captures.append({"shot": shot, "frame": frame,
                             "state": verify_frame(frame, profile, MONTHLY),
                             "paint": selected_dot_sample(frame, plan.out / shot["name"], MONTHLY)})
            visible_windows(app, phases, "keyboard")
            frame, keyboard["empty_entry"] = choose_from_empty(app)
            shot = capture(app, plan, "wide-light-choose-from-empty", frame=frame)
            captures.append({"shot": shot, "frame": frame,
                             "state": verify_frame(frame, profile, IDS[0]),
                             "paint": selected_dot_sample(frame, plan.out / shot["name"], IDS[0])})
            visible_windows(app, phases, "empty_entry")
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery child was not reaped")
    return {"profile": name, "pid": pid, "reaped": True,
            "window_samples": phases, "captures": captures, "keyboard": keyboard}


def verify(out, config_sha, evidence_sha):
    out = out.resolve(strict=True)
    files = pinned(out, out / "SHA256SUMS", evidence_sha)
    payload = {p.relative_to(out).as_posix() for p in out.rglob("*")
               if p.is_file() and p != out / "SHA256SUMS"}
    require(payload == set(files), "evidence payload inventory differs")
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["transports"] == ["Page.screenshot", "CLI", "MCP"]
            and report["inputs_before"] == report["inputs_after"]
            and report["source_sha256"] == report["inputs_before"]["source_sha256"]
            and report["binary_sha256"] == report["inputs_before"]["binary_sha256"],
            "config receipt or screenshot transport list differs")
    require(set(report["runs"]) == {"1", "2"}, "expected two independent replay runs")
    expected_payload = {"report.json"}
    for repeat in (1, 2):
        for name, _, _, _ in PROFILES:
            titles = [name]
            if name == "wide-light":
                titles.extend(("wide-light-keyboard", "wide-light-choose-from-empty"))
            for title in titles:
                expected_payload.update(f"repeat-{repeat}/{title}{suffix}.png"
                                        for suffix in ("", "-page", "-mcp"))
    require(payload == expected_payload, "missing or extra screenshot/report file")
    pids = set()
    for repeat in ("1", "2"):
        runs = report["runs"][repeat]
        require(set(runs) == {p[0] for p in PROFILES}, "profile inventory differs")
        for profile in PROFILES:
            row = runs[profile[0]]
            expected_phases = {"ready", "configured", "captured"}
            if profile[0] == "wide-light":
                expected_phases.update(("keyboard", "empty_entry"))
            require(row["reaped"] is True and row["pid"] not in pids
                    and set(row["window_samples"]) == expected_phases
                    and all(value == 0 for value in row["window_samples"].values()),
                    "native process/window cleanup differs")
            pids.add(row["pid"])
            require(len(row["captures"]) == (3 if profile[0] == "wide-light" else 1),
                    "capture inventory differs")
            for capture_record in row["captures"]:
                shot = capture_record["shot"]
                path = out / f"repeat-{repeat}" / shot["name"]
                require(digest(path) == shot["sha256"], "PNG checksum differs")
                for suffix in ("-page", "-mcp"):
                    require(digest(path.with_name(f"{path.stem}{suffix}.png")) == shot["sha256"],
                            "saved Web API, CLI, or MCP PNG differs")
                require(read_png(path.read_bytes())[:2] == (shot["width"], shot["height"]),
                        "PNG metadata differs from decoded dimensions")
                selected = {
                    "wide-light-keyboard.png": MONTHLY,
                    "wide-light-choose-from-empty.png": IDS[0],
                }.get(shot["name"], WEEKLY)
                require(capture_record["state"] == verify_frame(capture_record["frame"], profile,
                                                                  selected),
                        "native semantic or geometry readback differs")
                require(capture_record["paint"] == selected_dot_sample(
                    capture_record["frame"], path, selected),
                    "selected dot PNG pixel readback differs")
            if profile[0] == "wide-light":
                require(row["keyboard"] is not None, "keyboard proof is missing")
                require([ (move["key"], move["target"]) for move in row["keyboard"]["moves"] ]
                        == [("ArrowRight", MONTHLY), ("ArrowDown", IDS[0]),
                            ("ArrowRight", WEEKLY), ("ArrowUp", IDS[0]),
                            ("ArrowLeft", MONTHLY)], "keyboard trace differs")
                require(row["keyboard"]["disabled"] == {
                    "id": LOCKED, "error": "disabled",
                    "focus_unchanged": True, "selection_unchanged": True},
                    "disabled activation receipt differs")
                empty_entry = row["keyboard"]["empty_entry"]
                require(empty_entry["tab_trace"] and empty_entry["before"] == []
                        and empty_entry["focus"] == IDS[0] and empty_entry["key"] == "Space"
                        and empty_entry["after"] == [IDS[0]], "empty entry and Space receipt differs")
            else:
                require(row["keyboard"] is None, "unexpected keyboard proof")
    for profile in (p[0] for p in PROFILES):
        first = report["runs"]["1"][profile]["captures"]
        second = report["runs"]["2"][profile]["captures"]
        require([x["shot"]["sha256"] for x in first]
                == [x["shot"]["sha256"] for x in second],
                f"repeat PNG bytes differ for {profile}")
    return {"captures": 12, "independent_gallery_processes": 8,
            "window_samples": 28, "transports": "Page.screenshot, CLI, MCP byte parity",
            "forced_colors": "generic light palette only; native preview does not supply selected_item"}


def main():
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check-source", action="store_true")
    mode.add_argument("--check-inputs", action="store_true")
    mode.add_argument("--run", action="store_true")
    mode.add_argument("--verify", type=Path)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    if args.verify:
        require(SHA.fullmatch(args.config_sha256) and digest(args.config) == args.config_sha256,
                "archived config SHA-256 differs")
        print(json.dumps(verify(args.verify, args.config_sha256, args.evidence_sha256), indent=2))
        return
    config, binary = inputs(args.config, args.config_sha256, args.check_source)
    if args.check_source or args.check_inputs:
        print("source and build inputs verified" if binary else "source verified")
        return
    require(args.out is not None, "--out is required")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "run output must be a new directory under /tmp")
    out.mkdir(mode=0o700)
    runs = {}
    for repeat in (1, 2):
        folder = out / f"repeat-{repeat}"
        folder.mkdir()
        plan = SimpleNamespace(gallery=str(binary / "surface-material-gallery"),
                               cli=str(binary / "surface-devtools"), out=folder)
        runs[str(repeat)] = {profile[0]: pose(plan, profile, repeat) for profile in PROFILES}
    final_config, _ = inputs(args.config, args.config_sha256)
    inputs_before = {"source_sha256": config["source_sha256"],
                     "binary_sha256": config["binary_sha256"]}
    inputs_after = {"source_sha256": final_config["source_sha256"],
                    "binary_sha256": final_config["binary_sha256"]}
    require(inputs_before == inputs_after, "source/build inputs changed during replay")
    report = {"config_sha256": args.config_sha256,
              "source_commit": config["source_commit"], "source_tree": config["source_tree"],
              "source_sha256": config["source_sha256"],
              "binary_sha256": config["binary_sha256"],
              "inputs_before": inputs_before, "inputs_after": inputs_after,
              "transports": ["Page.screenshot", "CLI", "MCP"], "runs": runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*"), key=lambda item: item.relative_to(out).as_posix())
        if path.is_file()))
    print(json.dumps(verify(out, args.config_sha256, digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

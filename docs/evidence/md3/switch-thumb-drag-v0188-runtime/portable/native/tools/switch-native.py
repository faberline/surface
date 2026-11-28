#!/usr/bin/env python3
"""Capture Surface Switch Gallery paints through all three headless transports."""

import argparse
import json
from pathlib import Path
import re
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from radio_native import inputs, pinned, visible_windows
from render_helpers import capture, layout, node, settle, visible

PREFIX = "switch-demo-"
IDS = tuple(PREFIX + name for name in ("plain", "selected-icon", "both-icons", "disabled-off", "disabled-on"))
PLAIN, SELECTED, BOTH, DISABLED_OFF, DISABLED_ON = IDS
NAMES = ("通知", "相機", "行動網路同步", "位置存取", "自動備份")
INITIAL = (False, True, False, False, True)
AFTER_SPACE = (True, True, False, False, True)
AFTER_ENTER = (True, False, False, False, True)
FORCED = "wide-forced-preview"
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "wide-dark": (960, 800, True, False, False),
    "compact-dark-rtl-200": (320, 640, True, True, True),
    FORCED: (960, 800, False, False, False),
}
TRANSPORTS = ["Page.screenshot", "CLI", "MCP"]


def checked_states(frame):
    result = []
    for index, (stable_id, name) in enumerate(zip(IDS, NAMES)):
        item = node(frame, stable_id)
        require(item["role"] == "Switch" and item["name"] == name,
                f"unexpected accessible role or name for {stable_id}")
        require(item.get("disabled", False) is (index >= 3),
                f"unexpected disabled state for {stable_id}")
        require(type(item.get("checked")) is bool, f"missing checked value for {stable_id}")
        result.append(item["checked"])
    return tuple(result)


def position(frame, checked, rtl):
    actual = checked_states(frame)
    require(actual == checked, f"unexpected switch states: {actual}")
    rows = {}
    for stable_id, selected in zip(IDS, checked):
        row = layout(frame, stable_id)["bounds"]
        track = layout(frame, stable_id + "-track")["bounds"]
        handle = layout(frame, stable_id + "-handle")["bounds"]
        label = layout(frame, stable_id + "-label")["bounds"]
        require(row["width"] >= 48 and row["height"] >= 48, f"short target: {stable_id}")
        require(track["width"] == 52 and track["height"] == 32, f"wrong track size: {stable_id}")
        require((label["x"] > track["x"]) is rtl, f"unmirrored switch label: {stable_id}")
        offset = 36 if selected != rtl else 16
        require(abs(handle["x"] + handle["width"] / 2 - track["x"] - offset) < 0.2,
                f"wrong settled handle position: {stable_id}")
        rows[stable_id] = {"row":row,"track":track,"handle":handle,"label":label}
    return rows


def paint(frame, path, checked, rtl):
    width, height, rows = read_png(path.read_bytes())
    size = frame["layout"]["viewport"]
    require((width, height) == (size["width"], size["height"]), "wrong PNG size")
    results = {}
    for stable_id, selected in zip(IDS[:3], checked[:3]):
        track_id, handle_id = stable_id + "-track", stable_id + "-handle"
        track = layout(frame, track_id)["bounds"]
        handle = layout(frame, handle_id)["bounds"]
        offset = 10 if selected != rtl else 42
        x, y = int(track["x"] + offset), int(track["y"] + track["height"] / 2)
        require(0 <= x < width and 0 <= y < height, f"track outside PNG: {stable_id}")
        track_paint = list(rows[y][4*x:4*x+4])
        track_style = node(frame, track_id)["style"]["background"]
        handle_style = bytes(node(frame, handle_id)["style"]["background"])
        require(track_paint == track_style and track_style[3] == 255,
                f"{stable_id} track paint {track_paint} differs from {track_style}")
        x0, y0 = int(handle["x"] + 3), int(handle["y"] + 3)
        x1 = int(handle["x"] + handle["width"] - 3)
        y1 = int(handle["y"] + handle["height"] - 3)
        handle_pixels = sum(
            rows[yy][4*xx:4*xx+4] == handle_style
            for yy in range(y0, y1)
            for xx in range(x0, x1)
        )
        require(handle_pixels > 40, f"{stable_id} does not paint its handle")
        results[stable_id] = {"track_rgba":track_paint,"handle_rgba":list(handle_style),
                              "handle_pixels":handle_pixels}
    return results


def profile_state(frame, profile, checked):
    width, height, dark, rtl, large = PROFILES[profile]
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height), "wrong viewport")
    for name, setting in (("theme", dark), ("rtl", rtl), ("large-text", large)):
        require(node(frame, PREFIX + name).get("selected", False) is setting,
                f"wrong setting {name} for {profile}")
    rows = position(frame, checked, rtl)
    if profile == FORCED:
        canvas = [255, 255, 255, 255]
        canvas_text = [0, 0, 0, 255]
        gray_text = [96, 0, 0, 255]
        for index, stable_id in enumerate(IDS):
            ink = canvas_text if index < 3 else gray_text
            require(node(frame, stable_id + "-track")["style"]["background"] == canvas,
                    f"{stable_id} does not use Canvas in the generic preview")
            require(node(frame, stable_id + "-handle")["style"]["background"] == ink
                    and node(frame, stable_id + "-label")["style"]["foreground"] == ink,
                    f"{stable_id} does not use the CanvasText or GrayText fallback")
    if large:
        require(rows[BOTH]["label"]["height"] >= 96., "compact 200% label does not wrap")
    for stable_id in (PLAIN, SELECTED, BOTH):
        visible(frame, stable_id, 48.)
    return {"viewport":viewport,"rows":rows,"checked":list(checked),"rtl":rtl,"large":large}


def input_check(app, frame, trace):
    require(frame["interaction"]["focused"] == PLAIN, "the keyboard did not reach the first switch")
    app.key("space")
    space = settle(app)
    require(checked_states(space) == AFTER_SPACE and space["interaction"]["focused"] == PLAIN,
            "Space did not toggle the first switch and keep focus")
    app.key("tab")
    require(settle(app)["interaction"]["focused"] == SELECTED, "Tab did not reach the selected icon switch")
    app.key("enter")
    enter = settle(app)
    require(checked_states(enter) == AFTER_ENTER and enter["interaction"]["focused"] == SELECTED,
            "Enter did not toggle the icon switch and keep focus")
    disabled = {}
    for stable_id in (DISABLED_OFF, DISABLED_ON):
        disabled[stable_id] = app.wire("Action.activate", {"id":stable_id}, expected_error="disabled")
    after = settle(app)
    require(after == enter, "disabled activation changed visible state or focus")
    return {"tab_trace":trace,"space":list(AFTER_SPACE),"enter":list(AFTER_ENTER),"disabled":disabled}


def run_profile(plan, profile, repeat):
    width, height, dark, rtl, large = PROFILES[profile]
    plan.native_args = ["--forced-colors", "light"] if profile == FORCED else []
    windows, captures = {}, []
    with launch(plan, f"switch-{repeat}-{profile}", width, height) as app:
        visible_windows(app, windows, "ready")
        app.activate(PREFIX + "show")
        settle(app)
        for name, enabled in (("theme", dark), ("rtl", rtl), ("large-text", large)):
            if enabled:
                app.activate(PREFIX + name)
                settle(app)
        trace = focus_by_tab(app, PLAIN)
        frame = settle(app)
        visible_windows(app, windows, "configured")
        keyboard = None
        for suffix, checked in (("", INITIAL), ("-keyboard", AFTER_ENTER)):
            if suffix and profile != "wide-light":
                break
            if suffix:
                keyboard = input_check(app, frame, trace)
                frame = settle(app)
            state = profile_state(frame, profile, checked)
            shot = capture(app, plan, profile + suffix, frame=frame)
            colors = paint(frame, plan.out / shot["name"], checked, rtl)
            captures.append({"shot":shot,"state":state,"frame":frame,"paint":colors})
            visible_windows(app, windows, "keyboard" if suffix else "captured")
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process did not exit")
    return {"captures":captures,"keyboard":keyboard,"pid":pid,"reaped":True,"windows":windows}


def verify(root, config_sha, seal):
    root = root.resolve(strict=True)
    files = pinned(root, root / "SHA256SUMS", seal)
    report = json.loads((root / "report.json").read_text())
    require(report["config_sha256"] == config_sha and report["transports"] == TRANSPORTS
            and report["inputs_before"] == report["inputs_after"], "inputs or transports differ")
    require(set(report["runs"]) == {"1","2"}, "expected two independent replays")
    expected_files = {"report.json"}
    pids = set()
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "missing profile")
        for profile, entry in profiles.items():
            wide_light = profile == "wide-light"
            phases = {"ready","configured","captured"}
            if wide_light:
                phases.add("keyboard")
                require(entry["keyboard"]["space"] == list(AFTER_SPACE)
                        and entry["keyboard"]["enter"] == list(AFTER_ENTER)
                        and entry["keyboard"]["disabled"] == {DISABLED_OFF:"disabled",DISABLED_ON:"disabled"},
                        "keyboard receipt differs")
            require(entry["reaped"] and entry["pid"] not in pids and set(entry["windows"]) == phases
                    and all(count == 0 for count in entry["windows"].values()), "window guard differs")
            pids.add(entry["pid"])
            require(len(entry["captures"]) == (2 if wide_light else 1), "wrong number of screenshots")
            for index, record in enumerate(entry["captures"]):
                shot = record["shot"]
                name = f"repeat-{repeat}/{shot['name']}"
                expected_files.add(name)
                path = root / name
                require(digest(path) == shot["sha256"], "PNG hash differs")
                checked = AFTER_ENTER if index else INITIAL
                require(record["state"] == profile_state(record["frame"], profile, checked),
                        "switch geometry or semantics differ")
                require(record["paint"] == paint(record["frame"], path, checked, PROFILES[profile][3]),
                        "independent PNG paint probe differs")
    require(expected_files == set(files) == {p.relative_to(root).as_posix() for p in root.rglob("*")
            if p.is_file() and p != root / "SHA256SUMS"}, "evidence inventory differs")
    for profile in PROFILES:
        a, b = [report["runs"][repeat][profile]["captures"] for repeat in ("1","2")]
        require([record["shot"]["sha256"] for record in a] == [record["shot"]["sha256"] for record in b],
                f"image repeats differ for {profile}")
    return {"captures":10,"reaped":len(pids),"window_samples":26,"visible_windows":0,
            "transports":TRANSPORTS,"scope":"generic forced-color preview and native headless semantics"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check-inputs", action="store_true")
    mode.add_argument("--run", action="store_true")
    mode.add_argument("--verify", type=Path)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    require(re.fullmatch(r"[0-9a-f]{64}", args.config_sha256) and digest(args.config) == args.config_sha256,
            "config hash differs")
    if args.verify:
        print(json.dumps(verify(args.verify, args.config_sha256, args.evidence_sha256), indent=2))
        return
    config, binary = inputs(args.config, args.config_sha256)
    if args.check_inputs:
        print("Source and native executables verified")
        return
    require(args.out is not None, "--out is required")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(), "use a new path under /tmp")
    out.mkdir(mode=0o700)
    runs = {}
    for repeat in (1, 2):
        folder = out / f"repeat-{repeat}"
        folder.mkdir()
        plan = SimpleNamespace(gallery=str(binary / "surface-material-gallery"),
                               cli=str(binary / "surface-devtools"), out=folder)
        runs[str(repeat)] = {profile:run_profile(plan, profile, repeat) for profile in PROFILES}
    after, _ = inputs(args.config, args.config_sha256)
    require(config == after, "source or native build differed after replay")
    hashes = {key:config[key] for key in ("source_sha256","binary_sha256")}
    report = {"config_sha256":args.config_sha256,"source_commit":config["source_commit"],
              "source_tree":config["source_tree"],**hashes,"inputs_before":hashes,"inputs_after":hashes,
              "transports":TRANSPORTS,"runs":runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    seal = out / "SHA256SUMS"
    seal.write_text("".join(f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
                            for path in sorted(out.rglob("*")) if path.is_file()))
    print(json.dumps(verify(out, args.config_sha256, digest(seal)), indent=2))


if __name__ == "__main__":
    main()

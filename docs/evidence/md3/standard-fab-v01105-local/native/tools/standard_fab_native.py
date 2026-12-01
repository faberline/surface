#!/usr/bin/env python3
"""Replay stock Standard and Expressive FABs through native Gallery transports."""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, focused, launch
from prepare_runtime import collect
from render_helpers import capture, find, layout, node, settle, visible
from window_check import onscreen_windows

ROOT = Path(__file__).resolve().parent
PROFILES = {
    "wide-light": {"viewport": (1100, 924), "dark": False, "rtl": False, "large": False,
                   "forced_palette": "light"},
    "compact-dark-rtl-200": {"viewport": (320, 924), "dark": True, "rtl": True, "large": True,
                             "forced_palette": "dark"},
}
CONTRAST_MODES = ("normal", "synthetic-forced")
SHOW = "fab-demo-show"
THEME = "fab-demo-theme"
RTL = "fab-demo-rtl"
LARGE = "fab-demo-large-text"
BASELINE_TOGGLE = "fab-demo-baseline"
EXPRESSIVE = "fab-demo-action"
EXPRESSIVE_FACE = "fab-demo-action-face"
EXPRESSIVE_RING = "fab-demo-action-focus-ring"
STANDARD = "baseline-fab-enabled"
STANDARD_DISABLED = "baseline-fab-disabled"
TRANSPORTS = {"Page.screenshot", "CLI", "MCP"}
EXPECTED_GUI_PINS = {
    "source_commit": "fe6792084e71984a4921e5a02e69ad92a65680c0",
    "source_tree": "e2fbbd5911e664597b92c4751762a33c0597facf",
    "source_manifest_sha256": "610435500478fb13a0973ad5c8bfed6ec9db61b311dd51c9cc1d0b2876d97f21",
}


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n")


def wait_for(app, predicate, message, timeout=8.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(0.04)
    raise RuntimeError(message)


def selected(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("selected", item.get("checked"))


def verify_source(config):
    source = Path(config["source"]).resolve(strict=True)
    require(config["source_commit"] == EXPECTED_GUI_PINS["source_commit"], "source commit pin differs")
    require(config["source_tree"] == EXPECTED_GUI_PINS["source_tree"], "source tree pin differs")
    require(config["source_manifest_sha256"] == EXPECTED_GUI_PINS["source_manifest_sha256"],
            "source object seal differs")
    demo = (source / "examples/material-gallery/src/fab_demo.rs").read_text()
    main = (source / "examples/material-gallery/src/main.rs").read_text()
    browser = (source / "e2e/src/material_baseline_fab.rs").read_text()
    contrast = (source / "e2e/src/material_fab_contrast.rs").read_text()
    docs = (source / "docs/material.md").read_text()
    expected = (
        "fab-demo-show", "fab-demo-theme", "fab-demo-rtl", "fab-demo-large-text",
        "fab-demo-baseline", "fab-demo-action", "baseline-fab-enabled", "baseline-fab-disabled",
        "Add baseline", "Add disabled baseline", "新增專案筆記",
    )
    require(all(marker in demo for marker in expected), "stock FAB Gallery entry points differ")
    require('Some("light")' in main and 'Some("dark")' in main
            and "preview_contrast(false)" in main and "preview_contrast(true)" in main,
            "headless synthetic forced-color arguments differ")
    require('STEPS: [&str; 2] = ["M433", "M434"]' in browser
            and 'STEPS: [&str; 2] = ["M454", "M455"]' in contrast,
            "Standard FAB source steps differ")
    require("--forced-colors light" in docs and "fixed testing palettes" in docs,
            "native forced-color preview documentation differs")
    return source


def check_runtime_pins(config, expected_config_sha):
    require(re.fullmatch(r"[0-9a-f]{64}", expected_config_sha or "") is not None,
            "config SHA-256 pin is malformed")
    source = verify_source(config)
    require(digest(ROOT / "config.json") == expected_config_sha, "config SHA-256 differs")
    current, waiting = collect()
    require(waiting is None and current == config, "source or stock build pin differs")
    return source


def window_count(app, state_name, windows):
    count = onscreen_windows(app.proc.pid)
    windows[state_name] = count
    require(count == 0, f"visible Gallery window during {state_name}")


def set_profile(app, profile, frame, events):
    spec = PROFILES[profile]
    require(tuple(frame["layout"]["viewport"][key] for key in ("width", "height")) == spec["viewport"],
            "initial headless viewport differs")
    for stable_id, wanted in ((THEME, spec["dark"]), (RTL, spec["rtl"]), (LARGE, spec["large"])):
        if selected(frame, stable_id) is not wanted:
            app.activate(stable_id)
            events.append({"action": "activate", "id": stable_id})
            frame = settle(app)
    require(selected(frame, THEME) is spec["dark"], "theme toggle did not reach requested state")
    require(selected(frame, RTL) is spec["rtl"], "RTL toggle did not reach requested state")
    require(selected(frame, LARGE) is spec["large"], "large-text toggle did not reach requested state")
    return frame


def read_capture_pixel(path, x, y):
    width, height, rows = read_png(path.read_bytes())
    ix, iy = round(x), round(y)
    require(0 <= ix < width and 0 <= iy < height, f"pixel probe is outside the PNG: {(ix, iy)}")
    return list(rows[iy][ix * 4:ix * 4 + 4])


def contrast_readback(folder, tag, frame, button_id, forced_palette, ring_probe=True):
    button = node(frame, button_id)
    bounds = layout(frame, button_id)["bounds"]
    path = folder / f"{tag}.png"
    palette = {"light": {"button_face": [255, 255, 255, 255], "button_text": [0, 0, 0, 255],
                          "canvas_text": [0, 0, 0, 255], "gray_text": [96, 0, 0, 255]},
               "dark": {"button_face": [0, 0, 0, 255], "button_text": [255, 255, 255, 255],
                        "canvas_text": [255, 255, 255, 255], "gray_text": [63, 242, 63, 255]}}
    point = [bounds["x"] + bounds["width"] / 2., bounds["y"] + 10.]
    result = {"button": button_id, "bounds": bounds, "face_probe": point,
              "face_rgba": read_capture_pixel(path, *point), "node_style": button.get("style", {})}
    if ring_probe:
        ring_point = [bounds["x"] + bounds["width"] / 2., bounds["y"] - 4.]
        result["focus_ring_probe"] = ring_point
        result["focus_ring_rgba"] = read_capture_pixel(path, *ring_point)
    if forced_palette:
        expected = palette[forced_palette]
        # The Expressive face paints its 10% focus layer over ButtonFace.
        # The legacy FAB's ordinary focus state uses only its outside ring.
        focus_alpha = 26 if button_id == EXPRESSIVE and ring_probe else 0
        if focus_alpha:
            layer = node(frame, f"{EXPRESSIVE}-state-layer").get("style", {}).get("background")
            require(layer == expected["button_text"][:3] + [focus_alpha],
                    f"synthetic forced FAB focus layer differs: {layer}")
        expected_face = [
            (face * (255 - focus_alpha) + ink * focus_alpha + 127) // 255
            for face, ink in zip(expected["button_face"][:3], expected["button_text"][:3])
        ] + [255]
        require(result["face_rgba"] == expected_face,
                f"synthetic forced FAB face differs for {button_id}: {result['face_rgba']}, expected {expected_face}")
        result["focus_layer_alpha"] = focus_alpha
        result["expected_face_rgba"] = expected_face
        if ring_probe:
            require(result["focus_ring_rgba"] == expected["canvas_text"],
                    f"synthetic forced CanvasText focus differs for {button_id}: {result['focus_ring_rgba']}")
        result["synthetic_palette"] = expected
    return result


def screenshot(app, plan, folder, windows, tag, frame, target, forced_palette):
    write_json(folder / f"{tag}.frame.json", frame)
    window_count(app, f"before-{tag}", windows)
    record = capture(app, plan, tag, frame=frame)
    window_count(app, f"after-{tag}", windows)
    if forced_palette:
        record["contrast_readback"] = contrast_readback(folder, tag, frame, target, forced_palette)
    return record


def run_scene(config, output, repeat, profile, contrast_mode):
    spec = PROFILES[profile]
    folder = output / f"repeat-{repeat}" / profile / contrast_mode
    folder.mkdir(parents=True)
    binaries = Path(config["native_manifest"]).parent
    args = () if contrast_mode == "normal" else ("--forced-colors", spec["forced_palette"])
    plan = SimpleNamespace(gallery=str(binaries / config["gallery_binary"]),
                           cli=str(binaries / config["devtools_binary"]), out=folder,
                           logs=output / "logs", native_args=args)
    events, windows, captures = [], {}, {}
    with launch(plan, f"{repeat}-{profile}-{contrast_mode}", *spec["viewport"]) as app:
        frame = settle(app)
        window_count(app, "ready", windows)
        app.activate("section-1")
        events.append({"action": "activate", "id": "section-1"})
        frame = wait_for(app, lambda current: find(current, SHOW)[1] is not None,
                         "FAB Gallery route did not appear")
        app.activate(SHOW)
        events.append({"action": "activate", "id": SHOW})
        frame = wait_for(app, lambda current: find(current, EXPRESSIVE)[1] is not None,
                         "Expressive FAB did not appear")
        frame = set_profile(app, profile, frame, events)
        page = node(frame, "fab-demo-page")
        page_background = page.get("style", {}).get("background")
        require(page_background is not None and page_background[3] == 255,
                "Gallery page background is not opaque")
        if spec["dark"]:
            require(max(page_background[:3]) < 100, "compact profile did not use dark surface")
        else:
            require(min(page_background[:3]) > 150, "wide profile did not use light surface")

        expressive = node(frame, EXPRESSIVE)
        require(expressive.get("name") == "新增專案筆記"
                and expressive.get("role", "").lower() == "button"
                and not expressive.get("disabled", False), "Expressive FAB semantics differ")
        require(selected(frame, "fab-demo-size-regular") is True
                and selected(frame, "fab-demo-color-tonal-primary") is True,
                "stock Expressive FAB is not Regular Tonal Primary")
        visible(frame, EXPRESSIVE)
        visible(frame, EXPRESSIVE_FACE)
        trace = focus_by_tab(app, EXPRESSIVE, limit=96)
        frame = wait_for(app, lambda current: focused(current) == EXPRESSIVE,
                         "Tab did not focus the Expressive FAB")
        captures["expressive-focused"] = screenshot(
            app, plan, folder, windows, "expressive-focused", frame, EXPRESSIVE,
            spec["forced_palette"] if contrast_mode == "synthetic-forced" else None)
        app.key("enter")
        events.append({"action": "key", "key": "enter", "target": EXPRESSIVE})
        frame = wait_for(app, lambda current: focused(current) == EXPRESSIVE,
                         "Expressive FAB activation lost keyboard focus")

        app.activate(BASELINE_TOGGLE)
        events.append({"action": "activate", "id": BASELINE_TOGGLE})
        frame = wait_for(app, lambda current: find(current, STANDARD)[1] is not None
                         and find(current, STANDARD_DISABLED)[1] is not None,
                         "legacy Standard FAB pair did not appear")
        enabled = node(frame, STANDARD)
        disabled = node(frame, STANDARD_DISABLED)
        require(enabled.get("name") == "Add baseline"
                and enabled.get("role", "").lower() == "button"
                and not enabled.get("disabled", False), "enabled Standard FAB semantics differ")
        require(disabled.get("name") == "Add disabled baseline"
                and disabled.get("role", "").lower() == "button"
                and disabled.get("disabled") is True, "disabled Standard FAB semantics differ")
        standard_bounds = visible(frame, STANDARD, minimum=48.)
        visible(frame, STANDARD_DISABLED, minimum=48.)
        require(abs(standard_bounds["width"] - 56.) <= 0.75
                and abs(standard_bounds["height"] - 56.) <= 0.75,
                f"Standard FAB target is not 56 dp: {standard_bounds}")
        trace_standard = focus_by_tab(app, STANDARD, limit=96)
        require(STANDARD_DISABLED not in trace_standard, "Tab focused the disabled Standard FAB")
        frame = wait_for(app, lambda current: focused(current) == STANDARD,
                         "Tab did not focus the enabled Standard FAB")
        captures["standard-focused"] = screenshot(
            app, plan, folder, windows, "standard-focused", frame, STANDARD,
            spec["forced_palette"] if contrast_mode == "synthetic-forced" else None)
        app.key("enter")
        events.append({"action": "key", "key": "enter", "target": STANDARD})
        frame = wait_for(app, lambda current: focused(current) == STANDARD,
                         "Standard FAB activation lost keyboard focus")
        app.wire("Action.activate", {"id": STANDARD_DISABLED}, expected_error="disabled")
        events.append({"action": "activate-disabled", "id": STANDARD_DISABLED,
                       "protocol_error": "disabled"})
        app.key("tab")
        after_disabled = app.dom()
        require(focused(after_disabled) != STANDARD_DISABLED,
                "Tab entered the disabled Standard FAB")
        events.append({"action": "tab-after-enabled-standard", "focus": focused(after_disabled)})
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    return {"profile": profile, "contrast_mode": contrast_mode,
            "forced_color_argument": list(args), "actual_os_forced_mode": False,
            "viewport": list(spec["viewport"]), "theme": "dark" if spec["dark"] else "light",
            "rtl": spec["rtl"], "text_scale": 2 if spec["large"] else 1,
            "page_background": page_background, "expressive_tab_trace": trace,
            "standard_tab_trace": trace_standard, "captures": captures,
            "window_samples": windows, "events": events}


def inventory(output):
    return [f"{digest(path)}  {path.relative_to(output).as_posix()}"
            for path in sorted(output.rglob("*"))
            if path.is_file() and path.name != "SHA256SUMS"]


def verify_run(config, config_sha, output, expected_run_sha=None):
    sums = output / "SHA256SUMS"
    require(sums.is_file(), "run SHA256SUMS is missing")
    if expected_run_sha:
        require(digest(sums) == expected_run_sha, "run SHA256SUMS pin differs")
    rows = {}
    for line in sums.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "run manifest row is malformed")
        checksum, name = match.groups()
        relative = Path(name)
        path = output / relative
        require(not relative.is_absolute() and ".." not in relative.parts
                and name not in rows and path.is_file() and not path.is_symlink()
                and digest(path) == checksum, f"run file digest differs: {name}")
        rows[name] = checksum
    actual = {path.relative_to(output).as_posix() for path in output.rglob("*")
              if path.is_file() and path.name != "SHA256SUMS"}
    require(set(rows) == actual, "run manifest inventory differs")
    report = json.loads((output / "report.json").read_text())
    require(report.get("source_commit") == config["source_commit"]
            and report.get("config_sha256") == config_sha
            and report.get("actual_os_forced_mode") is False
            and set(report.get("runs", {})) == {"1", "2"}, "run source or scope differs")
    repeat_hashes = {}
    screenshots = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), f"profile set differs in repeat {repeat}")
        for profile, modes in profiles.items():
            require(set(modes) == set(CONTRAST_MODES), f"contrast modes differ in {repeat}/{profile}")
            for mode, result in modes.items():
                require(result["actual_os_forced_mode"] is False
                        and result["window_samples"]
                        and set(result["window_samples"].values()) == {0},
                        f"headless/window scope differs in {repeat}/{profile}/{mode}")
                require(set(result["captures"]) == {"expressive-focused", "standard-focused"},
                        f"capture set differs in {repeat}/{profile}/{mode}")
                slot = f"{profile}/{mode}"
                repeat_hashes.setdefault(slot, {})
                for state, shot in result["captures"].items():
                    transport = shot["transport_pngs"]
                    require(set(transport) == TRANSPORTS, "Page.screenshot/CLI/MCP transport missing")
                    hashes = {value["sha256"] for value in transport.values()}
                    require(hashes == {shot["sha256"]}, "capture transport bytes differ")
                    require(all(rows.get(f"repeat-{repeat}/{profile}/{mode}/{value['name']}") == shot["sha256"]
                                for value in transport.values()), "capture manifest hash differs")
                    repeat_hashes[slot][state] = shot["sha256"]
                    screenshots += 1
                    if mode == "synthetic-forced":
                        readback = shot.get("contrast_readback", {})
                        require(readback.get("synthetic_palette", {}).get("button_face")
                                in ([255, 255, 255, 255], [0, 0, 0, 255]),
                                "synthetic forced palette pixel proof is missing")
                        folder = output / f"repeat-{repeat}" / profile / mode
                        frame = json.loads((folder / f"{state}.frame.json").read_text())
                        button = EXPRESSIVE if state == "expressive-focused" else STANDARD
                        checked = contrast_readback(folder, state, frame, button,
                                                    PROFILES[profile]["forced_palette"])
                        require(checked == readback, "recorded pixels differ from the sealed capture")
    for profile in PROFILES:
        for mode in CONTRAST_MODES:
            first = report["runs"]["1"][profile][mode]["captures"]
            second = report["runs"]["2"][profile][mode]["captures"]
            require({key: value["sha256"] for key, value in first.items()}
                    == {key: value["sha256"] for key, value in second.items()},
                    f"repeat PNGs differ for {profile}/{mode}")
    return {"status": "PASS", "source_commit": report["source_commit"],
            "profiles": list(PROFILES), "contrast_modes": list(CONTRAST_MODES),
            "repeats_per_profile_and_mode": 2, "component_captures": screenshots,
            "transport_pngs_per_capture": 3, "actual_os_forced_mode": "not tested",
            "synthetic_forced_colors": "Gallery --forced-colors light/dark preview only",
            "run_sha256": digest(sums)}


def run(config, config_sha, output):
    check_runtime_pins(config, config_sha)
    output.mkdir(mode=0o700)
    (output / "logs").mkdir()
    runs = {}
    for repeat in (1, 2):
        runs[str(repeat)] = {}
        for profile in PROFILES:
            runs[str(repeat)][profile] = {}
            for mode in CONTRAST_MODES:
                runs[str(repeat)][profile][mode] = run_scene(
                    config, output, repeat, profile, mode)
    report = {"source_commit": config["source_commit"], "source_tree": config["source_tree"],
              "source_manifest_sha256": config["source_manifest_sha256"],
              "config_sha256": config_sha, "actual_os_forced_mode": False,
              "synthetic_forced_colors": "Headless Gallery CSS Color Adjustment test palettes",
              "runs": runs}
    write_json(output / "report.json", report)
    (output / "SHA256SUMS").write_text("\n".join(inventory(output)) + "\n")
    print(json.dumps(verify_run(config, config_sha, output), indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("run", "verify"))
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--run-sha256")
    args = parser.parse_args()
    config_path = args.config.resolve(strict=True)
    require(config_path == ROOT / "config.json", "config must be the bound native-reader config")
    config = json.loads(config_path.read_text())
    check_runtime_pins(config, args.config_sha256)
    output = args.out.resolve()
    require(output.is_relative_to(ROOT) and output != ROOT,
            "native run output must stay inside native-reader")
    if args.mode == "run":
        require(not output.exists(), "run output already exists")
        run(config, args.config_sha256, output)
    else:
        require(output.is_dir(), "run output is missing")
        print(json.dumps(verify_run(config, args.config_sha256, output, args.run_sha256), indent=2))


if __name__ == "__main__":
    main()

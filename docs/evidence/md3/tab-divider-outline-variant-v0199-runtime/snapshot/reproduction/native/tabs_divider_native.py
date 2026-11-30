#!/usr/bin/env python3
"""Headless native replay for q99 Tabs divider, focus, and selection."""
import argparse
import json
import math
import os
from pathlib import Path
import re
import subprocess
import time
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, launch
from render_helpers import capture, find, layout, node, settle
from window_check import onscreen_windows

SECTION = "section-0"
SHOW = "tabs-demo-show"
BACK = "tabs-demo-back"
THEME = "tabs-demo-theme"
RTL = "tabs-demo-rtl"
LARGE = "tabs-demo-large"
AUTOMATIC = "tabs-demo-automatic"
PRIMARY = "tabs-demo-primary"
SECONDARY = "tabs-demo-secondary"
OVERVIEW = "tabs-demo-overview"
LOCK = "tabs-demo-lock"
ACTIVITY = "tabs-demo-activity"
UNREAD = "tabs-demo-unread"
ALL = "tabs-demo-all"
PROFILES = {
    "wide-light": (960, 800, False, False, False),
    "compact-dark-rtl-200": (320, 960, True, True, True),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")
CONFIG_FIELDS = {
    "source", "source_commit", "source_tree", "source_parent", "source_files",
    "source_manifest", "source_manifest_sha256", "binary_manifest",
    "binary_manifest_sha256", "build", "build_complete_sha256",
    "stock_manifest", "stock_manifest_sha256",
}


def config_inputs(path, expected):
    path = Path(path).resolve(strict=True)
    require(SHA.fullmatch(expected or "") and digest(path) == expected,
            "config SHA-256 differs")
    config = json.loads(path.read_text(encoding="utf-8"))
    require(set(config) == CONFIG_FIELDS, "config fields differ")
    require((config["source_commit"], config["source_tree"], config["source_parent"],
             config["source_files"], config["source_manifest_sha256"])
            == ("3361c50016bfb3ee5d520a0dd8f66280f9f3d66a",
                "8e54430883cffefb856ba46cc4ff5d570f5abe83",
                "15f53bb689386eb4eba4a23007c0a9a41cb6fea6", 735,
                "dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad"),
            "q99 source pins differ")
    source = Path(config["source"]).resolve(strict=True)
    manifest = Path(config["source_manifest"]).resolve(strict=True)
    require(digest(manifest) == config["source_manifest_sha256"],
            "source manifest digest differs")
    require(len(manifest.read_text(encoding="utf-8").splitlines()) == 735,
            "source manifest file count differs")
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    rev = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^"],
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
    require(rev == [config["source_commit"], config["source_tree"], config["source_parent"]]
            and len(tracked) == 735 and not status,
            "source revision, tree, file count, or clean status differs")
    build = Path(config["build"]).resolve(strict=True)
    marker = build / "BUILD-COMPLETE"
    require(digest(marker) == config["build_complete_sha256"]
            and marker.read_text(encoding="utf-8").splitlines()
            == [config["source_tree"], config["source_manifest_sha256"]],
            "stock BUILD-COMPLETE marker differs")
    stock = Path(config["stock_manifest"]).resolve(strict=True)
    require(stock == build / "stock.sha256"
            and digest(stock) == config["stock_manifest_sha256"],
            "stock manifest digest differs")
    require(all(re.fullmatch(r"[0-9a-f]{64}  stock/.+", line)
                for line in stock.read_text(encoding="utf-8").splitlines()),
            "stock manifest has malformed rows")
    binary_manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(binary_manifest == build / "native" / "SHA256SUMS"
            and digest(binary_manifest) == config["binary_manifest_sha256"],
            "native binary manifest digest differs")
    binaries = {}
    for row in binary_manifest.read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        require(match is not None, "invalid binary manifest row")
        checksum, name = match.groups()
        binary = binary_manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and name not in binaries and binary.is_file()
                and not binary.is_symlink() and digest(binary) == checksum
                and os.access(binary, os.X_OK), f"invalid native binary: {name}")
        binaries[name] = checksum
    require(set(binaries) == {"surface-material-gallery", "surface-devtools"},
            "native manifest must contain Gallery and DevTools only")
    return config, binaries


def wait_for(app, predicate, message, timeout=6.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(0.04)
    raise RuntimeError(message)


def focus_to(app, target, limit=128):
    trace = []
    for _ in range(limit):
        app.key("tab")
        current = app.dom()["interaction"]["focused"]
        trace.append(current)
        if current == target:
            return trace
    raise RuntimeError(f"Tab did not reach {target}: {trace!r}")


def press_enter(app, target, events, limit=128):
    trace = focus_to(app, target, limit)
    frame = wait_for(app, lambda current: current["interaction"]["focused"] == target,
                     f"Tab did not focus {target}")
    app.key("enter")
    events.append({"key": "enter", "target": target, "focus_trace": trace})
    return settle(app)


def select_toggle(app, frame, stable_id, selected, events):
    current = node(frame, stable_id).get("selected") is True
    if current != selected:
        frame = press_enter(app, stable_id, events)
    frame = wait_for(app, lambda f: node(f, stable_id).get("selected") is selected,
                     f"Could not set {stable_id} to {selected}")
    return frame


def rgb(value, label):
    require(isinstance(value, list) and len(value) == 4
            and all(type(channel) is int and 0 <= channel <= 255 for channel in value),
            f"{label} is not RGBA8")
    return tuple(value)


def sample_pixel(rows, point):
    x, y = point
    require(0 <= x < len(rows[0]) // 4 and 0 <= y < len(rows),
            f"pixel point falls outside PNG: {point}")
    return tuple(rows[y][x * 4:x * 4 + 4])


def divider_proof(frame, png, profile):
    width, height, rows = read_png(png.read_bytes())
    viewport = frame["layout"]["viewport"]
    expected_size = (int(viewport["width"]), int(viewport["height"]))
    require((width, height) == expected_size,
            f"native screenshot size differs from dp viewport: {width}x{height}")
    proofs = []
    for tablist in (PRIMARY, SECONDARY):
        bar = node(frame, tablist)
        divider_id = f"{tablist}-divider"
        divider = node(frame, divider_id)
        bounds = layout(frame, divider_id)["bounds"]
        bar_bounds = layout(frame, tablist)["bounds"]
        require(abs(bounds["width"] - bar_bounds["width"]) <= 0.75
                and abs(bounds["height"] - 1.0) <= 0.75,
                f"{divider_id} is not a full-width 1 dp strip: {bounds}")
        expected = rgb(divider["style"].get("background"), f"{divider_id} background")
        surface = rgb(bar["style"].get("background"), f"{tablist} background")
        require(expected != surface, f"{divider_id} does not differ from its tab-list surface")
        point = (math.floor(bounds["x"] + bounds["width"] / 2),
                 math.floor(bounds["y"] + bounds["height"] / 2))
        actual = sample_pixel(rows, point)
        require(actual == expected, f"{divider_id} pixel {actual} differs from Outline {expected}")
        proofs.append({"tablist": tablist, "bounds": bounds, "point": point,
                       "expected_rgba": list(expected), "actual_rgba": list(actual),
                       "surface_rgba": list(surface)})
    if profile == "wide-light":
        require(proofs[0]["expected_rgba"] != proofs[0]["surface_rgba"],
                "light Outline variant does not differ from surface")
    return proofs


def focus_proof(frame, png, tab):
    target = f"{tab}-focus-ring"
    ring = layout(frame, target)["bounds"]
    point = (math.floor(ring["x"] + 12.0), math.floor(ring["y"] + 1.5))
    _, _, rows = read_png(png.read_bytes())
    pixel = sample_pixel(rows, point)
    tab_surface = rgb(node(frame, PRIMARY)["style"].get("background"),
                      "primary tab-list background")
    require(pixel != tab_surface,
            "unselected focused tab has no visible focus stroke at the measured point")
    return {"target": target, "bounds": ring, "point": point, "rgba": list(pixel),
            "tab_surface_rgba": list(tab_surface)}


def visible_window(app, samples, label):
    require(app.proc.poll() is None, f"Gallery exited during {label}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"Gallery has a visible window during {label}")
    samples[label] = count


def save(app, plan, title, frame, profile, windows):
    shot = capture(app, plan, title, frame=frame)
    visible_window(app, windows, title)
    path = plan.out / shot["name"]
    shot["divider_proofs"] = divider_proof(frame, path, profile)
    return shot


def run_profile(config, profile, repeat, root):
    width, height, dark, rtl, large = PROFILES[profile]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    folder = root / f"repeat-{repeat}" / profile
    folder.mkdir(parents=True)
    name = f"{profile}-repeat-{repeat}"
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder,
                           logs=root / "logs")
    events, windows = [], {}
    with launch(plan, name, width, height) as app:
        visible_window(app, windows, "ready")
        frame = settle(app)
        require((frame["layout"]["viewport"]["width"],
                 frame["layout"]["viewport"]["height"]) == (width, height),
                f"viewport differs for {profile}")
        if find(frame, SHOW)[1] is None:
            press_enter(app, SECTION, events)
            frame = wait_for(app, lambda f: find(f, SHOW)[1] is not None,
                             "Tabs demo action is missing")
        press_enter(app, SHOW, events)
        frame = wait_for(app, lambda f: find(f, PRIMARY)[1] is not None
                         and find(f, OVERVIEW)[1] is not None
                         and find(f, BACK)[1] is not None,
                         "standard Tabs demo did not open")
        for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large)):
            frame = select_toggle(app, frame, stable_id, target, events)
        require(node(frame, THEME).get("selected") is dark
                and node(frame, RTL).get("selected") is rtl
                and node(frame, LARGE).get("selected") is large
                and node(frame, AUTOMATIC).get("selected") is not True,
                f"profile controls or manual activation differ: {profile}")
        require(node(frame, OVERVIEW).get("selected") is True
                and node(frame, UNREAD).get("selected") is True,
                "initial selected tabs differ")
        initial_activity_ring = layout(frame, f"{ACTIVITY}-focus-ring")["bounds"]
        focus_trace = focus_to(app, OVERVIEW)
        frame = wait_for(app, lambda f: f["interaction"]["focused"] == OVERVIEW,
                         "Tab did not focus selected Overview")
        require(node(frame, OVERVIEW).get("selected") is True,
                "focus on Overview changed selection")
        initial = save(app, plan, f"{profile}-initial", frame, profile, windows)
        initial["focus_proof"] = focus_proof(frame, plan.out / initial["name"], OVERVIEW)
        initial["state_proof"] = {"selected": [OVERVIEW, UNREAD], "focused": OVERVIEW}

        direction = "left" if rtl else "right"
        app.key(direction)
        frame = wait_for(app, lambda f: f["interaction"]["focused"] == ACTIVITY,
                         "Arrow did not skip disabled Lock to Activity")
        require(node(frame, LOCK).get("disabled") is True
                and node(frame, OVERVIEW).get("selected") is True
                and node(frame, ACTIVITY).get("selected") is False,
                "focus and selection are not distinct before Enter")
        events.append({"key": direction, "from": OVERVIEW, "focus": ACTIVITY,
                       "selected_before_enter": OVERVIEW, "tab_trace": focus_trace})
        focused = save(app, plan, f"{profile}-focused-unselected", frame, profile, windows)
        focused["focus_proof"] = focus_proof(frame, plan.out / focused["name"], ACTIVITY)
        _, _, initial_rows = read_png((plan.out / initial["name"]).read_bytes())
        initial_point = (math.floor(initial_activity_ring["x"] + 12.0),
                         math.floor(initial_activity_ring["y"] + 1.5))
        unfocused_pixel = sample_pixel(initial_rows, initial_point)
        focused_pixel = tuple(focused["focus_proof"]["rgba"])
        focused["focus_proof"]["unfocused_rgba"] = list(unfocused_pixel)
        require(unfocused_pixel != focused_pixel,
                "Activity focus pixel did not change from the unfocused initial frame")
        focused["state_proof"] = {"selected": [OVERVIEW, UNREAD], "focused": ACTIVITY}

        app.key("enter")
        frame = wait_for(app, lambda f: node(f, ACTIVITY).get("selected") is True
                         and node(f, OVERVIEW).get("selected") is False,
                         "Enter did not select focused Activity")
        require(frame["interaction"]["focused"] == ACTIVITY,
                "Enter did not retain focus on Activity")
        events.append({"key": "enter", "target": ACTIVITY, "selected": ACTIVITY})
        selected = save(app, plan, f"{profile}-activity-selected", frame, profile, windows)
        selected["state_proof"] = {"selected": [ACTIVITY, UNREAD], "focused": ACTIVITY}
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    event_path = plan.logs / f"{name}.events.jsonl"
    event_path.write_text("".join(json.dumps(e, sort_keys=True) + "\n" for e in events),
                          encoding="utf-8")
    gallery_log = plan.logs / f"{name}.gallery.log"
    return {"profile": profile, "repeat": repeat, "pid": pid, "reaped": True,
            "viewport": [width, height], "dark": dark, "rtl": rtl,
            "text_scale": 2 if large else 1, "window_samples": windows,
            "states": {"initial": initial, "focused_unselected": focused,
                       "activity_selected": selected},
            "event_log": event_path.relative_to(root).as_posix(),
            "gallery_log": gallery_log.relative_to(root).as_posix()}


def verify(root, config, evidence_sha):
    root = Path(root).resolve(strict=True)
    require(SHA.fullmatch(evidence_sha or "")
            and digest(root / "SHA256SUMS") == evidence_sha,
            "evidence seal differs")
    rows = {}
    for line in (root / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "bad evidence manifest row")
        checksum, name = match.groups()
        path = root / name
        require(name not in rows and path.is_file() and not path.is_symlink()
                and digest(path) == checksum, f"evidence file differs: {name}")
        rows[name] = checksum
    report = json.loads((root / "report.json").read_text(encoding="utf-8"))
    require(report["source_commit"] == config["source_commit"]
            and report["source_tree"] == config["source_tree"]
            and report["source_parent"] == config["source_parent"]
            and report["source_files"] == config["source_files"]
            and report["source_manifest_sha256"] == config["source_manifest_sha256"]
            and report["binary_manifest_sha256"] == config["binary_manifest_sha256"]
            and report["build_complete_sha256"] == config["build_complete_sha256"]
            and report["stock_manifest_sha256"] == config["stock_manifest_sha256"],
            "report pins differ from config")
    require(digest(root / "source.sha256") == config["source_manifest_sha256"]
            and digest(root / "binary.sha256") == config["binary_manifest_sha256"],
            "archived source or native manifest differs")
    expected = {"report.json", "config.json", "source.sha256", "binary.sha256"}
    parity = {}
    for repeat in (1, 2):
        for profile in PROFILES:
            result = report["runs"][str(repeat)][profile]
            require(result["window_samples"]
                    and all(x == 0 for x in result["window_samples"].values()),
                    "window check was not always zero")
            for state, shot in result["states"].items():
                require(set(shot["transport_pngs"]) == set(TRANSPORTS),
                        "screenshot transport inventory differs")
                hashes = [shot["transport_pngs"][name]["sha256"]
                          for name in TRANSPORTS]
                require(len(set(hashes)) == 1, "Page, CLI and MCP PNG bytes differ")
                parity.setdefault((profile, state), []).append(hashes[0])
                name = shot["name"]
                relative = f"repeat-{repeat}/{profile}/{name}"
                require(rows.get(relative) == hashes[0], f"capture hash differs: {relative}")
                expected.add(relative)
                png = root / relative
                _, _, pixels = read_png(png.read_bytes())
                for proof in shot["divider_proofs"]:
                    require(sample_pixel(pixels, tuple(proof["point"]))
                            == tuple(proof["actual_rgba"])
                            == tuple(proof["expected_rgba"]),
                            f"independent divider pixel differs: {profile}/{state}/{proof['tablist']}")
                expected_state = {
                    "initial": {"selected": [OVERVIEW, UNREAD], "focused": OVERVIEW},
                    "focused_unselected": {"selected": [OVERVIEW, UNREAD], "focused": ACTIVITY},
                    "activity_selected": {"selected": [ACTIVITY, UNREAD], "focused": ACTIVITY},
                }[state]
                require(shot.get("state_proof") == expected_state,
                        f"focus or selection state differs: {profile}/{state}")
                if state == "focused_unselected":
                    focus = shot.get("focus_proof")
                    require(focus is not None
                            and sample_pixel(pixels, tuple(focus["point"]))
                            == tuple(focus["rgba"])
                            and tuple(focus["rgba"]) != tuple(focus["tab_surface_rgba"])
                            and tuple(focus["rgba"]) != tuple(focus["unfocused_rgba"]),
                            "independent focus-stroke pixel differs")
                for transport in ("Page.screenshot", "MCP"):
                    transport_path = shot["transport_pngs"][transport]["name"]
                    rel = f"repeat-{repeat}/{profile}/{transport_path}"
                    require(rows.get(rel) == hashes[0], f"transport hash differs: {rel}")
                    expected.add(rel)
            for key in (result["event_log"], result["gallery_log"]):
                expected.add(key)
                require(key in rows, f"missing log: {key}")
            events = [json.loads(line) for line in
                      (root / result["event_log"]).read_text(encoding="utf-8").splitlines()]
            require(any(event.get("key") in {"left", "right"}
                        and event.get("focus") == ACTIVITY
                        and event.get("selected_before_enter") == OVERVIEW
                        for event in events)
                    and any(event.get("key") == "enter"
                            and event.get("target") == ACTIVITY
                            and event.get("selected") == ACTIVITY
                            for event in events),
                    "transcript lacks separate focus and selection actions")
    require(all(len(values) == 2 and values[0] == values[1]
                for values in parity.values()), "repeat PNG parity differs")
    actual = {path.relative_to(root).as_posix() for path in root.rglob("*")
              if path.is_file() and path.name != "SHA256SUMS"}
    require(expected == actual == set(rows), "sealed evidence inventory differs")
    return {"profiles": len(PROFILES), "repeats": 2, "states_per_profile": 3,
            "screenshots": len(parity) * 3, "transports": list(TRANSPORTS),
            "repeat_parity": "byte-identical", "visible_windows": 0}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check-inputs", action="store_true")
    mode.add_argument("--run", action="store_true")
    mode.add_argument("--verify", action="store_true")
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    config, _ = config_inputs(args.config, args.config_sha256)
    if args.check_inputs:
        print(json.dumps({key: config[key] for key in (
            "source_commit", "source_tree", "source_files", "source_manifest_sha256",
            "binary_manifest_sha256")}, indent=2))
        return
    if args.verify:
        require(args.out is not None, "verify needs --out")
        print(json.dumps(verify(args.out, config, args.evidence_sha256), indent=2))
        return
    require(args.out is not None and not args.out.exists(),
            "run needs a fresh --out path")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()),
            "live evidence output must stay under /tmp")
    out.mkdir(mode=0o700)
    (out / "logs").mkdir()
    (out / "config.json").write_bytes(Path(args.config).read_bytes())
    (out / "source.sha256").write_bytes(Path(config["source_manifest"]).read_bytes())
    (out / "binary.sha256").write_bytes(Path(config["binary_manifest"]).read_bytes())
    runs = {str(repeat): {profile: run_profile(config, profile, repeat, out)
                          for profile in PROFILES} for repeat in (1, 2)}
    config, _ = config_inputs(args.config, args.config_sha256)
    report = {"config_sha256": args.config_sha256,
              "source_commit": config["source_commit"],
              "source_tree": config["source_tree"],
              "source_parent": config["source_parent"],
              "source_files": config["source_files"],
              "source_manifest_sha256": config["source_manifest_sha256"],
              "binary_manifest_sha256": config["binary_manifest_sha256"],
              "build_complete_sha256": config["build_complete_sha256"],
              "stock_manifest_sha256": config["stock_manifest_sha256"],
              "transports": list(TRANSPORTS), "runs": runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n",
                                     encoding="utf-8")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()), encoding="utf-8")
    seal = digest(out / "SHA256SUMS")
    print(json.dumps({"seal": seal, **verify(out, config, seal)}, indent=2))


if __name__ == "__main__":
    main()

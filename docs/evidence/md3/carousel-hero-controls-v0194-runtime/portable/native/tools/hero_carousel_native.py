#!/usr/bin/env python3
"""Headless native replay for the q94 Material Hero Carousel controls."""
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
SHOW = "carousel-demo-show"
BACK = "carousel-demo-back"
THEME = "carousel-theme"
RTL = "carousel-direction"
LARGE = "carousel-large-text"
POSITION = "carousel-position"
WRAPPER = "carousel-track-with-controls"
PREVIOUS = "carousel-hero-prev"
NEXT = "carousel-hero-next"
SELECTION = "carousel-selection"
COUNT = 6
PROFILES = {
    "wide-light": (960, 800, False, False, False, "carousel-hero-start"),
    "compact-dark-rtl-200": (320, 960, True, True, True, "carousel-hero-center"),
}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}\Z")
CONFIG_FIELDS = {
    "source", "source_commit", "source_tree", "source_files",
    "binary_manifest", "binary_sha256",
}


def has(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def selected(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("checked") is True or item.get("selected") is True


def position(frame):
    text = node(frame, POSITION).get("text", "")
    match = re.fullmatch(r"\s*(\d+)\s*/\s*(\d+)\s*", text)
    require(match is not None and int(match.group(2)) == COUNT,
            f"unexpected carousel position: {text!r}")
    return int(match.group(1))


def config_inputs(config_path, expected, need_binaries=True):
    require(SHA.fullmatch(expected or "") and digest(config_path) == expected,
            "config SHA-256 differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS, "unexpected config fields")
    require(re.fullmatch(r"[0-9a-f]{40}", config["source_commit"] or "")
            and re.fullmatch(r"[0-9a-f]{40}", config["source_tree"] or "")
            and type(config["source_files"]) is int and config["source_files"] > 0,
            "source pins must be filled from the committed candidate")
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
        "crates/surface-material/src/carousel.rs": ("carousel_with_controls",),
        "examples/material-gallery/src/carousel_demo.rs": (
            "carousel-hero-prev", "carousel-hero-next", "carousel-position",
        ),
    }
    for relative, needles in required.items():
        text = (source / relative).read_text()
        require(all(needle in text for needle in needles),
                f"source pin lacks required Hero control entry points: {relative}")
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


def wait_for(app, predicate, message, timeout=5.):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(.04)
    raise RuntimeError(message)


def enter_by_tab(app, stable_id, events, focus_after=None):
    trace = focus_by_tab(app, stable_id)
    frame = wait_for(
        app, lambda current: current["interaction"]["focused"] == stable_id,
        f"Tab did not focus {stable_id}",
    )
    visible(frame, stable_id)
    events.append({"event": "tab-focus", "target": stable_id, "focus_trace": trace})
    app.key("enter")
    focus_after = focus_after or stable_id
    events.append({"event": "enter", "target": stable_id,
                   "focus_after": focus_after})
    frame = wait_for(
        app, lambda current: current["interaction"]["focused"] == focus_after,
        f"Enter did not focus {focus_after} after {stable_id}",
    )
    return frame


def focus_only(app, stable_id, events):
    trace = focus_by_tab(app, stable_id)
    frame = wait_for(
        app, lambda current: current["interaction"]["focused"] == stable_id,
        f"Tab did not focus {stable_id}",
    )
    visible(frame, stable_id)
    events.append({"event": "tab-focus", "target": stable_id, "focus_trace": trace})
    return frame


def set_control(app, stable_id, target, events):
    frame = settle(app)
    if selected(frame, stable_id) != target:
        frame = enter_by_tab(app, stable_id, events)
    require(selected(settle(app), stable_id) == target,
            f"could not set {stable_id} to {target}")


def configure_route(app, profile_name, width, height, dark, rtl, large, variant, events):
    frame = settle(app)
    require((frame["layout"]["viewport"]["width"],
             frame["layout"]["viewport"]["height"]) == (width, height),
            f"wrong viewport for {profile_name}")
    if not has(frame, SHOW):
        app.activate(SECTION)
        events.append({"event": "semantic-activate", "target": SECTION})
        wait_for(app, lambda current: has(current, SHOW),
                 "Action section did not show the Carousel route")
    enter_by_tab(app, SHOW, events, focus_after=BACK)
    wait_for(app, lambda current: has(current, "carousel-hero-start")
             and has(current, POSITION),
             "Carousel demo did not open with Hero variant controls")
    for stable_id, target in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        set_control(app, stable_id, target, events)
    frame = settle(app)
    if not selected(frame, variant):
        enter_by_tab(app, variant, events)
    frame = wait_for(app, lambda current: selected(current, variant)
                     and has(current, PREVIOUS) and has(current, NEXT),
                     f"Hero variant did not become active: {variant}")
    require(selected(frame, THEME) is dark and selected(frame, RTL) is rtl
            and selected(frame, LARGE) is large,
            "Gallery profile controls differ from the requested profile")
    return frame


def assert_controls(frame, current):
    previous, next_item = node(frame, PREVIOUS), node(frame, NEXT)
    wrapper = node(frame, WRAPPER)
    require(wrapper.get("role", "").lower() == "group"
            and wrapper.get("name") == "風景輪播",
            "Hero carousel wrapper semantics differ")
    require(previous.get("role", "").lower() == "button"
            and next_item.get("role", "").lower() == "button",
            "Hero controls are not buttons")
    require(previous.get("name") == "上一張" and next_item.get("name") == "下一張",
            "localized Hero control names differ")
    require(previous.get("disabled") is (current == 1)
            and next_item.get("disabled") is (current == COUNT),
            f"disabled endpoints differ at carousel position {current}")
    visible(frame, PREVIOUS)
    visible(frame, NEXT)
    require(not has(frame, SELECTION), "carousel card was activated by a control key")
    return layout(frame, PREVIOUS)["bounds"], layout(frame, NEXT)["bounds"]


def assert_physical_order(frame, rtl):
    previous, next_item = assert_controls(frame, 1)
    require((next_item["x"] < previous["x"]) is rtl,
            f"control physical order does not mirror in RTL: {previous} / {next_item}")
    return {"previous": previous, "next": next_item}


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
    width, height, dark, rtl, large, variant = PROFILES[profile_name]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    folder = root / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    log_root = root / "logs"
    plan = SimpleNamespace(
        gallery=str(binary_dir / "surface-material-gallery"),
        cli=str(binary_dir / "surface-devtools"), out=folder,
        logs=log_root,
    )
    events = []
    samples = {}
    name = f"repeat-{repeat}-{profile_name}"
    with launch(plan, name, width, height) as app:
        sample_windows(app, samples, "ready")
        frame = configure_route(
            app, profile_name, width, height, dark, rtl, large, variant, events)
        position(frame)
        require(position(frame) == 1, "Hero carousel must start at item 1")
        physical = assert_physical_order(frame, rtl)

        frame = focus_only(app, NEXT, events)
        require(frame["interaction"]["focused"] == NEXT
                and node(frame, NEXT)["name"] == "下一張",
                "Tab did not focus the named enabled Next control")
        control_receipts = {
            "initial": {
                "position": position(frame), "focus": frame["interaction"]["focused"],
                "previous_disabled": node(frame, PREVIOUS).get("disabled") is True,
                "next_disabled": node(frame, NEXT).get("disabled") is True,
                "card_activation": has(frame, SELECTION),
            }
        }
        initial = save(app, plan, f"{profile_name}-{variant}-initial", frame, samples)

        moves = []
        current = 1
        while current < COUNT:
            app.key("enter")
            expected = current + 1
            events.append({"event": "enter", "target": NEXT,
                           "from_position": current, "expected_position": expected})
            expected_focus = PREVIOUS if expected == COUNT else NEXT
            frame = wait_for(
                app,
                lambda snap: position(snap) == expected
                and snap["interaction"]["focused"] == expected_focus,
                f"Next did not move from {current} to {expected} with expected focus",
            )
            current = expected
            assert_controls(frame, current)
            moves.append({"position": current, "focus": frame["interaction"]["focused"]})
            require(not has(frame, SELECTION), "Enter on a Hero control activated a card")
        require(node(frame, NEXT).get("disabled") is True
                and frame["interaction"]["focused"] == PREVIOUS,
                "endpoint did not disable Next and transfer focus to Previous")
        control_receipts["endpoint"] = {
            "position": position(frame), "focus": frame["interaction"]["focused"],
            "previous_disabled": node(frame, PREVIOUS).get("disabled") is True,
            "next_disabled": node(frame, NEXT).get("disabled") is True,
            "card_activation": has(frame, SELECTION),
        }
        endpoint = save(app, plan, f"{profile_name}-{variant}-endpoint", frame, samples)

        app.key("enter")
        events.append({"event": "enter", "target": PREVIOUS})
        frame = wait_for(
            app, lambda snap: position(snap) == COUNT - 1
            and snap["interaction"]["focused"] == PREVIOUS,
            "focused Previous action did not retreat one item",
        )
        require(node(frame, PREVIOUS).get("disabled") is False
                and node(frame, NEXT).get("disabled") is False
                and not has(frame, SELECTION),
                "retreat state or card activation differs")
        control_receipts["retreat"] = {
            "position": position(frame), "focus": frame["interaction"]["focused"],
            "previous_disabled": node(frame, PREVIOUS).get("disabled") is True,
            "next_disabled": node(frame, NEXT).get("disabled") is True,
            "card_activation": has(frame, SELECTION),
        }
        retreat = save(app, plan, f"{profile_name}-{variant}-retreat", frame, samples)
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")

    event_path = log_root / f"{name}.events.jsonl"
    event_path.write_text("".join(json.dumps(event, sort_keys=True) + "\n"
                                  for event in events))
    return {
        "profile": profile_name, "repeat": repeat, "pid": pid, "reaped": True,
        "viewport": [width, height], "dark": dark, "rtl": rtl,
        "text_scale": 2 if large else 1, "variant": variant,
        "window_samples": samples, "physical_controls": physical,
        "position_trace": [{"position": 1, "focus": NEXT}, *moves,
                            {"position": COUNT - 1, "focus": PREVIOUS}],
        "control_receipts": control_receipts,
        "card_activation_checked": True,
        "event_log": event_path.relative_to(root).as_posix(),
        "gallery_log": (log_root / f"{name}.gallery.log").relative_to(root).as_posix(),
        "captures": {"initial": initial, "endpoint": endpoint, "retreat": retreat},
    }


def verify(out, config_path, config_sha, evidence_sha, offline_archive=False):
    out = out.resolve(strict=True)
    if not offline_archive:
        require(out.is_relative_to(Path("/tmp").resolve()),
                "live evidence output must stay under /tmp")
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config SHA differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS
            and isinstance(config.get("source_commit"), str)
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_commit", ""))
            and isinstance(config.get("source_tree"), str)
            and re.fullmatch(r"[0-9a-f]{40}", config.get("source_tree", ""))
            and type(config.get("source_files")) is int and config["source_files"] > 0
            and isinstance(config.get("binary_sha256"), str)
            and SHA.fullmatch(config.get("binary_sha256", "")),
            "archive config pins are incomplete")
    if not offline_archive:
        live_config, _ = config_inputs(config_path, config_sha, need_binaries=True)
        require(live_config == config, "live source or binary pins differ from the config")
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
    pids = set()
    images = 0
    parity = {}
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile_name, result in profiles.items():
            width, height, dark, rtl, large, variant = PROFILES[profile_name]
            require(result["reaped"] and result["pid"] not in pids,
                    "Gallery process was not uniquely reaped")
            pids.add(result["pid"])
            require(result["viewport"] == [width, height]
                    and result["dark"] is dark and result["rtl"] is rtl
                    and result["text_scale"] == (2 if large else 1)
                    and result["variant"] == variant, "profile receipt differs")
            require(result["window_samples"] and all(
                count == 0 for count in result["window_samples"].values()),
                "visible-window evidence is not all zero")
            trace = result["position_trace"]
            require([entry["position"] for entry in trace] == [1, 2, 3, 4, 5, 6, 5]
                    and [entry["focus"] for entry in trace]
                    == [NEXT, NEXT, NEXT, NEXT, NEXT, PREVIOUS, PREVIOUS],
                    "controlled movement or focus trace differs")
            receipts = result["control_receipts"]
            expected_receipts = {
                "initial": (1, NEXT, True, False),
                "endpoint": (COUNT, PREVIOUS, False, True),
                "retreat": (COUNT - 1, PREVIOUS, False, False),
            }
            require(set(receipts) == set(expected_receipts)
                    and result["card_activation_checked"] is True,
                    "control receipt inventory differs")
            for state, (index, focus_id, previous_disabled, next_disabled) in expected_receipts.items():
                receipt = receipts[state]
                require((receipt["position"], receipt["focus"],
                         receipt["previous_disabled"], receipt["next_disabled"],
                         receipt["card_activation"])
                        == (index, focus_id, previous_disabled, next_disabled, False),
                        f"control state differs: {profile_name}/{state}")
            physical = result["physical_controls"]
            require((physical["next"]["x"] < physical["previous"]["x"]) is rtl,
                    f"physical control order differs for {profile_name}")
            for log_key in ("event_log", "gallery_log"):
                path = result[log_key]
                expected.add(path)
                require((out / path).is_file(), f"missing replay log {path}")
            events = [json.loads(line) for line in
                      (out / result["event_log"]).read_text().splitlines()]
            next_events = [event for event in events
                           if event.get("event") == "enter" and event.get("target") == NEXT
                           and "from_position" in event]
            require(any(event.get("target") == SHOW and event.get("focus_after") == BACK
                        for event in events if event.get("event") == "enter")
                    and any(event.get("target") == variant
                            for event in events if event.get("event") == "enter")
                    and any(event.get("target") == NEXT
                            for event in events if event.get("event") == "tab-focus")
                    and [event.get("from_position") for event in next_events] == [1, 2, 3, 4, 5]
                    and any(event.get("target") == PREVIOUS
                            for event in events if event.get("event") == "enter"),
                    "replay event transcript omits the route, named Tab focus, or Enter actions")
            require(set(result["captures"]) == {"initial", "endpoint", "retreat"},
                    "capture state inventory differs")
            state_pos = {"initial": 1, "endpoint": COUNT, "retreat": COUNT - 1}
            for state, shot in result["captures"].items():
                relative = f"repeat-{repeat}/{profile_name}/{shot['name']}"
                path = out / relative
                require(path.is_file() and digest(path) == shot["sha256"],
                        f"capture differs: {relative}")
                width_px, height_px, _ = read_png(path.read_bytes())
                require((width_px, height_px) == (width, height)
                        and shot["scale"] == 1, "capture dimensions or scale differ")
                require(result["control_receipts"][state]["position"] == state_pos[state],
                        "capture state position differs from its semantic receipt")
                expected.add(relative)
                images += 1
                parity.setdefault((profile_name, state), []).append(shot["sha256"])
    require(all(len(hashes) == 2 and hashes[0] == hashes[1]
                for hashes in parity.values()), "repeat PNG hashes differ")
    actual = {path.relative_to(out).as_posix() for path in out.rglob("*")
              if path.is_file() and path != out / "SHA256SUMS"}
    require(set(rows) == expected == actual, "sealed evidence inventory differs")
    return {
        "runs": len(pids), "profiles": len(PROFILES), "screenshots": images,
        "visible_windows": 0, "transports": list(TRANSPORTS),
        "repeat_png_parity": "byte-identical", "scope": "native Tab and Enter, Hero control semantics, focus, endpoint state, layout, and PNG paint",
        "offline_archive": offline_archive,
        "external_input_check": (
            "archive stage must verify reconstructed source bundle and native binary manifest"
            if offline_archive else "source and native binaries were checked live"
        ),
        "limits": ["No browser WebGPU proof", "No physical pointer or touch proof",
                   "No spoken VoiceOver proof"],
    }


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
    runs = {}
    for repeat in (1, 2):
        runs[str(repeat)] = {
            profile: run_profile(config, profile, repeat, out)
            for profile in PROFILES
        }
    require(config == config_inputs(args.config, args.config_sha256,
                                   need_binaries=True)[0],
            "source or native binaries changed during replay")
    report = {
        "config_sha256": args.config_sha256,
        "source_commit": config["source_commit"], "source_tree": config["source_tree"],
        "source_files": config["source_files"], "binary_sha256": config["binary_sha256"],
        "transports": list(TRANSPORTS), "runs": runs,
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

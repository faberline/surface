#!/usr/bin/env python3
"""Replay and independently read q100 native typography captures."""

import argparse
import importlib.util
import json
import math
import re
import shutil
import time
from pathlib import Path, PurePosixPath
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focused, launch, same_box
from render_helpers import capture, find, layout, node, settle
from window_check import onscreen_windows

ROOT = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("q100_native_config", ROOT / "create-config.py")
PINS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PINS)

SOURCE = PINS.SOURCE
COMMIT, TREE, PARENT = PINS.COMMIT, PINS.TREE, PINS.PARENT
SOURCE_SHA, FILES = PINS.SOURCE_SHA, PINS.FILES
SECTION = "section-3"
SHOW = "font-weight-demo-show"
BACK = "font-weight-demo-back"
THEME = "font-weight-demo-theme"
CARD = "font-weight-demo"
SAMPLE = "Surface 繁體中文"
SPECIMENS = (
    ("regular", "font-weight-demo-regular", 400),
    ("medium", "font-weight-demo-medium", 500),
    ("bold", "font-weight-demo-bold", 700),
)
PROFILES = {"wide-light": (960, 800, False), "compact-dark": (320, 720, True)}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
CONFIG_FIELDS = {
    "source", "source_commit", "source_tree", "source_parent", "source_files",
    "source_manifest", "source_manifest_sha256", "build", "build_complete_sha256",
    "stock_manifest", "stock_manifest_sha256", "binary_manifest",
    "binary_manifest_sha256", "gallery_binary_sha256", "devtools_binary_sha256",
}
SHA = re.compile(r"[0-9a-f]{64}")


def data(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write_json(path, value):
    Path(path).write_text(
        json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )


def config_inputs(path, config_sha):
    path = Path(path).resolve(strict=True)
    require(SHA.fullmatch(config_sha or "") and digest(path) == config_sha,
            "config digest differs")
    config = data(path)
    require(set(config) == CONFIG_FIELDS, "config fields differ")
    require(
        (
            config["source"], config["source_commit"], config["source_tree"],
            config["source_parent"], config["source_files"], config["source_manifest"],
            config["source_manifest_sha256"],
        )
        == (
            str(SOURCE), COMMIT, TREE, PARENT, FILES, str(PINS.MANIFEST), SOURCE_SHA,
        ),
        "q100 source pins differ",
    )
    PINS.source_check()
    build = PINS.stock_check(Path(config["build"]))
    for name, value in build.items():
        require(config.get(name) == value, f"build or executable pin differs: {name}")
    return config


def config_shape(config):
    require(set(config) == CONFIG_FIELDS, "archived config fields differ")
    require(
        (
            config["source_commit"], config["source_tree"], config["source_parent"],
            config["source_files"], config["source_manifest_sha256"],
        )
        == (COMMIT, TREE, PARENT, FILES, SOURCE_SHA),
        "archived q100 source pins differ",
    )
    for name in (
        "build_complete_sha256", "stock_manifest_sha256", "binary_manifest_sha256",
        "gallery_binary_sha256", "devtools_binary_sha256",
    ):
        require(SHA.fullmatch(config[name] or "") is not None,
                f"invalid archived pin: {name}")


def check_archive_inputs(out, config):
    config_shape(config)
    require(digest(out / "source.sha256") == SOURCE_SHA,
            "archived source manifest differs")
    require(len((out / "source.sha256").read_text().splitlines()) == FILES,
            "archived source manifest count differs")
    require(digest(out / "native/SHA256SUMS") == config["binary_manifest_sha256"],
            "archived executable manifest differs")
    require(digest(out / "build/stock.sha256") == config["stock_manifest_sha256"],
            "archived stock manifest differs")
    marker = out / "build/BUILD-COMPLETE"
    require(digest(marker) == config["build_complete_sha256"]
            and marker.read_text().splitlines() == [TREE, SOURCE_SHA],
            "archived stock build marker differs")
    binaries = {}
    for row in (out / "native/SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(
            r"([0-9a-f]{64})  (surface-material-gallery|surface-devtools)", row
        )
        require(match is not None, "archived executable manifest row differs")
        checksum, name = match.groups()
        require(name not in binaries, "duplicate executable in archived manifest")
        binaries[name] = checksum
    require(
        binaries == {
            "surface-material-gallery": config["gallery_binary_sha256"],
            "surface-devtools": config["devtools_binary_sha256"],
        },
        "archived executable hashes differ from config",
    )
    stock_rows = (out / "build/stock.sha256").read_text().splitlines()
    require(stock_rows and all(
        re.fullmatch(r"[0-9a-f]{64}  stock/.+", row) for row in stock_rows
    ), "archived stock inventory differs")


def checked(frame, stable_id):
    item = node(frame, stable_id)
    return item.get("checked") is True or item.get("selected") is True


def wait_for(app, predicate, message, timeout=6.0):
    deadline = time.monotonic() + timeout
    last = None
    while time.monotonic() < deadline:
        last = app.dom()
        if predicate(last):
            return last
        time.sleep(0.04)
    latest_focus = focused(last) if last else None
    raise RuntimeError(f"{message}; latest focus={latest_focus}")


def rust_round(value):
    require(value >= 0, "negative screenshot coordinate")
    return math.floor(value + 0.5)


def foreground_count(rows, image_width, image_height, bounds, foreground):
    x, y, width, height = (float(bounds[key]) for key in ("x", "y", "width", "height"))
    left, right = rust_round(x), rust_round(x + width)
    top, bottom = rust_round(y), rust_round(y + height)
    require(
        0 <= left < right <= image_width and 0 <= top < bottom <= image_height,
        "specimen crop falls outside the original PNG",
    )
    rgb = foreground[:3]
    count = 0
    for row in rows[top:bottom]:
        for offset in range(left * 4, right * 4, 4):
            pixel = row[offset:offset + 4]
            if all(abs(pixel[channel] - rgb[channel]) <= 8 for channel in range(3)):
                count += 1
    return count, [left, top, right - left, bottom - top]


def measure(frame, png_path, width, height, dark):
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height),
            "semantic viewport differs")
    viewport_box = {"x": 0.0, "y": 0.0, "width": float(width), "height": float(height)}
    card = layout(frame, CARD)
    card_bounds = card["bounds"]
    require(same_box(viewport_box, card_bounds), "typography card leaves the viewport")
    require(checked(frame, THEME) == dark, "captured frame theme differs")
    image_width, image_height, rows = read_png(Path(png_path).read_bytes())
    require((image_width, image_height) == (width, height),
            "original PNG dimensions differ from the logical viewport")

    measured_rows = []
    foreground = None
    for label, stable_id, wanted_weight in SPECIMENS:
        index, semantic = find(frame, stable_id)
        require(semantic is not None, f"missing semantic text node {stable_id}")
        require(semantic.get("text") == SAMPLE, f"{stable_id} text differs")
        style = semantic.get("style") or {}
        weight = style.get("font_weight")
        weight = 400 if weight is None else weight
        require(weight == wanted_weight, f"{stable_id} weight differs")
        size, line_height = style.get("font_size"), style.get("line_height")
        require(size == 16.0 and line_height == 24.0, f"{stable_id} type metrics differ")
        color = style.get("foreground")
        require(isinstance(color, list) and len(color) == 4 and color[3] == 255,
                f"{stable_id} foreground is not opaque RGBA")
        if foreground is None:
            foreground = color
        require(color == foreground, "all specimens must use one foreground")

        geometry = frame["layout"]["nodes"][index]
        bounds = geometry["bounds"]
        require(same_box(card_bounds, bounds), f"{stable_id} is outside the card")
        require(same_box(geometry["clip"], bounds), f"{stable_id} is clipped")
        count, pixel_bounds = foreground_count(
            rows, width, height, bounds, color
        )
        require(count > 11, f"{stable_id} has too few foreground pixels: {count}")
        measured_rows.append({
            "label": label, "stable_id": stable_id, "text": semantic["text"],
            "weight": weight, "font_size": size, "line_height": line_height,
            "foreground": color, "bounds": bounds, "clip": geometry["clip"],
            "pixel_bounds": pixel_bounds, "ink_pixels": count,
        })
    counts = [row["ink_pixels"] for row in measured_rows]
    require(0 < counts[0] < counts[1] < counts[2],
            f"foreground count order is not Regular < Medium < Bold: {counts}")
    return {
        "viewport": [width, height], "canvas_origin": [0, 0], "card": card_bounds,
        "foreground_count_rule": {
            "rgb_tolerance_per_channel": 8, "minimum": 12,
            "crop": "rounded node bounds inside the unclipped card",
        },
        "specimens": measured_rows,
    }


def sample_windows(app, samples, phase):
    require(app.proc.poll() is None, f"Gallery exited during {phase}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"visible Gallery window during {phase}")
    samples[phase] = count


def open_demo(app, dark, events):
    settle(app)
    app.activate(SECTION)
    events.append({"event": "semantic-activate", "target": SECTION})
    wait_for(app, lambda frame: find(frame, SHOW)[1] is not None,
             "Typography section did not reveal its Gallery route")
    app.activate(SHOW)
    events.append({"event": "semantic-activate", "target": SHOW})
    frame = wait_for(
        app,
        lambda current: find(current, CARD)[1] is not None and focused(current) == BACK,
        "opening the font-weight route did not focus its Back action",
    )
    require(find(frame, THEME)[1] is not None, "theme switch is missing")
    events.append({"event": "focus-after-open", "target": focused(frame)})
    route_frame = frame
    if checked(frame, THEME) != dark:
        app.activate(THEME)
        events.append({"event": "semantic-toggle", "target": THEME, "checked": dark})
        frame = wait_for(app, lambda current: checked(current, THEME) == dark,
                         "requested theme did not become active")
    require(checked(frame, THEME) == dark, "theme differs from requested profile")
    return settle(app), route_frame


def run_profile(config, profile, repeat, out):
    width, height, dark = PROFILES[profile]
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    folder = out / f"repeat-{repeat}" / profile
    folder.mkdir(parents=True)
    logs = out / "logs"
    plan = SimpleNamespace(
        gallery=str(binary_dir / "surface-material-gallery"),
        cli=str(binary_dir / "surface-devtools"),
        out=folder, logs=logs,
    )
    events, windows = [], {}
    name = f"repeat-{repeat}-{profile}"
    with launch(plan, name, width, height) as app:
        sample_windows(app, windows, "ready")
        frame, route_frame = open_demo(app, dark, events)
        sample_windows(app, windows, "demo-open")
        frame_path = out / "receipts" / f"{name}.json"
        write_json(frame_path, frame)
        route_path = out / "receipts" / f"{name}-opened.json"
        write_json(route_path, route_frame)
        shot = capture(app, plan, f"{profile}-font-weight", frame=frame)
        sample_windows(app, windows, "captured")
        measurement = measure(frame, folder / shot["name"], width, height, dark)
        event_path = logs / f"{name}.events.jsonl"
        event_path.write_text(
            "".join(json.dumps(event, ensure_ascii=False, sort_keys=True) + "\n"
                    for event in events),
            encoding="utf-8",
        )
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    gallery_log = logs / f"{name}.gallery.log"
    require(gallery_log.is_file(), "sanitized Gallery log is missing")
    return {
        "profile": profile, "repeat": repeat, "pid": pid, "reaped": True,
        "viewport": [width, height], "dark": dark, "focus_after_open": BACK,
        "window_samples": windows,
        "frame_receipt": frame_path.relative_to(out).as_posix(),
        "route_receipt": route_path.relative_to(out).as_posix(),
        "event_log": event_path.relative_to(out).as_posix(),
        "gallery_log": gallery_log.relative_to(out).as_posix(),
        "capture": shot, "measurement": measurement,
    }


def load_json_lines(path):
    return [json.loads(line) for line in Path(path).read_text().splitlines()]


def inventory(out):
    return sorted(
        path.relative_to(out).as_posix()
        for path in out.rglob("*")
        if path.is_file() and path != out / "SHA256SUMS"
    )


def verify(out, config_path, config_sha, evidence_sha, offline=False):
    out = Path(out).resolve(strict=True)
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha,
            "config hash differs")
    config = data(config_path)
    config_shape(config)
    require(digest(out / "config.json") == config_sha, "saved config differs")
    if offline:
        check_archive_inputs(out, config)
    else:
        require(config_inputs(config_path, config_sha) == config,
                "live source or native build changed")
    require(SHA.fullmatch(evidence_sha or "") and digest(out / "SHA256SUMS") == evidence_sha,
            "evidence seal differs")

    rows = {}
    for line in (out / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "malformed evidence inventory row")
        checksum, name = match.groups()
        rel = PurePosixPath(name)
        path = out / name
        require(
            rel.as_posix() == name and not rel.is_absolute() and ".." not in rel.parts
            and name not in rows and path.is_file() and not path.is_symlink()
            and digest(path) == checksum,
            f"evidence file differs: {name}",
        )
        rows[name] = checksum
    report = data(out / "report.json")
    require(
        report["config_sha256"] == config_sha
        and report["source_commit"] == COMMIT
        and report["source_tree"] == TREE
        and report["source_files"] == FILES
        and report["source_manifest_sha256"] == SOURCE_SHA
        and report["binary_manifest_sha256"] == config["binary_manifest_sha256"]
        and report["transports"] == list(TRANSPORTS),
        "report pins differ",
    )
    require(set(report["runs"]) == {"1", "2"}, "two fresh repeats are required")

    expected = {
        "report.json", "config.json", "source.sha256", "native/SHA256SUMS",
        "build/BUILD-COMPLETE", "build/stock.sha256",
    }
    pids, repeat_hashes = set(), {}
    png_count = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile, result in profiles.items():
            width, height, dark = PROFILES[profile]
            require(
                result["profile"] == profile and result["repeat"] == int(repeat)
                and result["viewport"] == [width, height] and result["dark"] is dark,
                "profile receipt differs",
            )
            require(
                result["reaped"] and type(result["pid"]) is int
                and result["pid"] not in pids,
                "Gallery process was not uniquely reaped",
            )
            pids.add(result["pid"])
            require(
                result["focus_after_open"] == BACK and result["window_samples"]
                and all(value == 0 for value in result["window_samples"].values()),
                "focus or zero-window receipt differs",
            )
            for key in ("frame_receipt", "route_receipt", "event_log", "gallery_log"):
                rel = result[key]
                require(rel in rows and (out / rel).is_file(), f"missing receipt {rel}")
                expected.add(rel)
            events = load_json_lines(out / result["event_log"])
            require(
                events[:2] == [
                    {"event": "semantic-activate", "target": SECTION},
                    {"event": "semantic-activate", "target": SHOW},
                ]
                and any(event.get("event") == "focus-after-open"
                        and event.get("target") == BACK for event in events),
                "semantic route or Back focus transcript differs",
            )
            if dark:
                require(any(
                    event.get("event") == "semantic-toggle"
                    and event.get("target") == THEME
                    and event.get("checked") is True
                    for event in events
                ), "dark profile does not record its theme change")
            log = (out / result["gallery_log"]).read_text(errors="replace")
            require(
                not re.search(r"/(?:Users|private|tmp)/[^\s\"']+", log)
                and not any(marker in log.lower()
                            for marker in ("authorization:", "password:", "api_key:", "token:")),
                "Gallery log contains a private path or credential",
            )

            frame = data(out / result["frame_receipt"])
            opened = data(out / result["route_receipt"])
            require(focused(opened) == BACK and find(opened, CARD)[1] is not None,
                    "saved route receipt does not show restored Back focus")
            shot = result["capture"]
            require(
                shot["scale"] == 1 and (shot["width"], shot["height"]) == (width, height),
                "screenshot scale or dimensions differ",
            )
            image_rel = f"repeat-{repeat}/{profile}/{shot['name']}"
            image_path = out / image_rel
            require(image_rel in rows and digest(image_path) == shot["sha256"],
                    "original CLI PNG receipt differs")
            measured = measure(frame, image_path, width, height, dark)
            require(measured == result["measurement"],
                    "independent original PNG raster readback differs")

            require(set(shot["transport_pngs"]) == set(TRANSPORTS),
                    "screenshot transport set differs")
            transported = []
            for receipt in shot["transport_pngs"].values():
                rel = f"repeat-{repeat}/{profile}/{receipt['name']}"
                path = out / rel
                require(rel in rows and path.is_file()
                        and digest(path) == receipt["sha256"],
                        f"transport PNG receipt differs: {rel}")
                transported.append(path.read_bytes())
                expected.add(rel)
                png_count += 1
            require(
                transported[0] == transported[1] == transported[2] == image_path.read_bytes(),
                "Page.screenshot, CLI and MCP images differ",
            )
            repeat_hashes.setdefault(profile, []).append(shot["sha256"])

    require(all(len(values) == 2 and values[0] == values[1]
                for values in repeat_hashes.values()),
            "repeat screenshots differ")
    require(png_count == 12, "expected 12 original transport PNGs")
    require(set(rows) == expected == set(inventory(out)),
            "sealed file inventory has missing or extra files")
    return {
        "status": "PASS", "repeats": 2, "profiles": 2,
        "transport_pngs": png_count, "visible_windows": 0,
        "transport_parity": "byte-identical", "repeat_parity": "byte-identical",
        "ink_order": {
            profile: [
                row["ink_pixels"]
                for row in report["runs"]["1"][profile]["measurement"]["specimens"]
            ]
            for profile in PROFILES
        },
        "limits": ["No Browser or WebGPU proof", "No font face identity proof"],
    }


def run(config_path, config_sha, out):
    config = config_inputs(config_path, config_sha)
    out = Path(out).resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "run output must be a fresh path under /tmp")
    out.mkdir(mode=0o700)
    for name in ("logs", "receipts", "native", "build"):
        (out / name).mkdir()
    shutil.copy2(config_path, out / "config.json")
    shutil.copy2(config["source_manifest"], out / "source.sha256")
    shutil.copy2(config["binary_manifest"], out / "native/SHA256SUMS")
    shutil.copy2(Path(config["build"]) / "BUILD-COMPLETE", out / "build/BUILD-COMPLETE")
    shutil.copy2(config["stock_manifest"], out / "build/stock.sha256")
    runs = {
        str(repeat): {
            profile: run_profile(config, profile, repeat, out)
            for profile in PROFILES
        }
        for repeat in (1, 2)
    }
    require(config_inputs(config_path, config_sha) == config,
            "source or native binaries changed during replay")
    report = {
        "config_sha256": config_sha, "source_commit": COMMIT,
        "source_tree": TREE, "source_files": FILES,
        "source_manifest_sha256": SOURCE_SHA,
        "binary_manifest_sha256": config["binary_manifest_sha256"],
        "transports": list(TRANSPORTS), "runs": runs,
    }
    (out / "report.json").write_text(
        json.dumps(report, ensure_ascii=False, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )
    inventory_text = "".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*")) if path.is_file()
    )
    (out / "SHA256SUMS").write_text(inventory_text, encoding="utf-8")
    seal = digest(out / "SHA256SUMS")
    return verify(out, config_path, config_sha, seal), seal


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--check-inputs", action="store_true")
    modes.add_argument("--run", action="store_true")
    modes.add_argument("--verify", action="store_true")
    modes.add_argument("--verify-archive", action="store_true")
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--evidence-sha256")
    args = parser.parse_args()
    if args.check_inputs:
        config = config_inputs(args.config, args.config_sha256)
        print(json.dumps({
            "status": "PASS", "source_commit": COMMIT, "source_tree": TREE,
            "source_files": FILES,
            "binary_manifest_sha256": config["binary_manifest_sha256"],
        }, sort_keys=True))
        return
    if args.run:
        require(args.out is not None, "--run needs --out")
        result, seal = run(args.config, args.config_sha256, args.out)
        print(json.dumps({**result, "evidence_sha256": seal, "out": str(args.out)},
                         indent=2, ensure_ascii=False))
        return
    require(args.out is not None and args.evidence_sha256 is not None,
            "verification needs --out and --evidence-sha256")
    print(json.dumps(
        verify(args.out, args.config, args.config_sha256, args.evidence_sha256,
               offline=args.verify_archive),
        indent=2, ensure_ascii=False,
    ))


if __name__ == "__main__":
    main()

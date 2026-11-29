#!/usr/bin/env python3
"""Headless native replay for the Surface Material Checkbox Gallery."""
import argparse
import json
from pathlib import Path
import re
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from radio_native import inputs, pinned, visible_windows
from render_helpers import capture, layout, node, settle, visible

SHOW = "checkbox-demo-show"
THEME = "checkbox-demo-theme"
RTL = "checkbox-demo-rtl"
LARGE = "checkbox-demo-large-text"
ALL = "checkbox-demo-all"
NOTES = "checkbox-demo-notes"
ATTACHMENTS = "checkbox-demo-attachments"
LOCKED = "checkbox-demo-locked"
CONSENT = "checkbox-demo-consent"
HELP = "checkbox-demo-error-hint"
IDS = (ALL, NOTES, ATTACHMENTS, LOCKED, CONSENT)
NAMES = ("同步全部", "筆記", "附件", "已鎖定的專案", "允許在行動網路上同步大型附件")
MIXED = {ALL, LOCKED}
CHECKED = {NOTES}
DISABLED = {LOCKED}
PROFILES = (
    ("wide-light", 960, 800, False, False, False),
    ("wide-dark", 960, 800, True, False, False),
    ("compact-dark-rtl-200", 320, 640, True, True, True),
    ("wide-forced-colors-preview", 960, 800, False, False, False),
)
FORCED = "wide-forced-colors-preview"
COMPACT = "compact-dark-rtl-200"
SHA = re.compile(r"[0-9a-f]{64}\Z")


def checkbox(frame, stable_id, name, *, checked, mixed, disabled):
    item = node(frame, stable_id)
    require(item.get("role") == "Checkbox", f"wrong native role for {stable_id}: {item}")
    require(item.get("name") == name, f"wrong native name for {stable_id}: {item}")
    require(item.get("checked") is checked, f"wrong checked value for {stable_id}: {item}")
    require(item.get("mixed") is mixed, f"wrong mixed value for {stable_id}: {item}")
    require(item.get("disabled", False) is disabled, f"wrong disabled value for {stable_id}: {item}")
    return item


def initial_state(frame):
    for stable_id, name in zip(IDS, NAMES):
        item = checkbox(frame, stable_id, name,
                        checked=stable_id in CHECKED or stable_id in MIXED,
                        mixed=stable_id in MIXED,
                        disabled=stable_id in DISABLED)
        box = layout(frame, stable_id + "-box")["bounds"]
        mark = layout(frame, stable_id + "-mark")["bounds"]
        row = layout(frame, stable_id)["bounds"]
        require(box["width"] == 18 and box["height"] == 18,
                f"{stable_id} box geometry differs: {box}")
        require(mark == box, f"{stable_id} mark does not share the box: {mark} != {box}")
        require(row["width"] >= 48 and row["height"] >= 48,
                f"{stable_id} misses its 48 dp target: {row}")
        visible(frame, stable_id, 48.)
        require(item.get("stable_id") in (None, stable_id),
                f"unexpected native ID for {stable_id}")
    return {key: {"checked": key in CHECKED, "mixed": key in MIXED,
                  "disabled": key in DISABLED} for key in IDS}


def frame_state(frame, expected, profile):
    name, width, height, dark, rtl, large = profile
    viewport = frame["layout"]["viewport"]
    require((viewport["width"], viewport["height"]) == (width, height),
            f"{name} viewport differs: {viewport}")
    controls = ((THEME, dark), (RTL, rtl), (LARGE, large))
    for stable_id, selected in controls:
        require(node(frame, stable_id).get("selected", False) is selected,
                f"{name} display setting differs: {stable_id}")
    require(node(frame, "checkbox-demo").get("role") == "Window",
            f"{name} Checkbox page is not open")
    values = initial_state(frame)
    docs_index = next(index for index, item in enumerate(frame["dom"]["nodes"])
                      if item.get("stable_id") == "checkbox-demo-documents")
    preview_index = next(index for index, item in enumerate(frame["dom"]["nodes"])
                         if item.get("stable_id") == "checkbox-demo-scroll")
    for stable_id in IDS:
        item = node(frame, stable_id)
        expected_parent = preview_index if stable_id == CONSENT else docs_index
        require(item.get("parent") == expected_parent,
                f"{name} unexpected Checkbox grouping for {stable_id}")
    consent = node(frame, CONSENT)
    require(consent.get("invalid") is True,
            f"{name} consent error state is missing: {consent}")
    require(consent.get("disabled", False) is False,
            f"{name} consent must remain enabled")
    return {"viewport": viewport, "settings": {key: selected for key, selected in controls},
            "checkboxes": values}


def pixel_probe(frame, path, stable_id):
    width, height, rows = read_png(path.read_bytes())
    viewport = frame["layout"]["viewport"]
    require((width, height) == (viewport["width"], viewport["height"]),
            "screenshot dimensions differ from the logical viewport")
    face = layout(frame, stable_id + "-box")["bounds"]
    fill = node(frame, stable_id + "-box")["style"]["background"]
    require(type(fill) is list and len(fill) == 4, f"missing box face color for {stable_id}")
    x0, y0 = int(face["x"]), int(face["y"])
    x1, y1 = int(face["x"] + face["width"]), int(face["y"] + face["height"])
    require(x0 > 0 and y0 > 0, f"{stable_id} box has no surrounding canvas sample")
    backdrop = list(rows[y0 - 1][4 * (x0 - 1):4 * (x0 - 1) + 4])
    alpha = fill[3]
    resolved = [int((fill[channel] * alpha + backdrop[channel] * (255 - alpha)) / 255 + 0.5)
                for channel in range(3)] + [255]
    pixels = [list(rows[y][4*x:4*x+4]) for y in range(y0, y1) for x in range(x0, x1)]
    face_pixels = sum(pixel == resolved for pixel in pixels)
    interior = [list(rows[y][4*x:4*x+4])
                for y in range(y0+3, y1-3) for x in range(x0+3, x1-3)]
    mark_pixels = sum(pixel != resolved and pixel[3] == 255 for pixel in interior)
    require(face_pixels > 80, f"{stable_id} selected face is not visible in PNG: {face_pixels}")
    require(mark_pixels > 4, f"{stable_id} checked/mixed mark is not visible in PNG: {mark_pixels}")
    return {"id": stable_id, "bounds": face, "style_rgba": fill,
            "backdrop_rgba": backdrop, "resolved_face_rgba": resolved,
            "face_pixels": face_pixels, "non_face_opaque_pixels": mark_pixels}


def configure(app, profile):
    name, _, _, dark, rtl, large = profile
    app.activate(SHOW)
    frame = settle(app)
    if dark:
        app.activate(THEME)
        frame = settle(app)
    if rtl:
        app.activate(RTL)
        frame = settle(app)
    if large:
        app.activate(LARGE)
        frame = settle(app)
    if name == FORCED:
        frame = app.dom()
    trace = focus_by_tab(app, ALL)
    frame = settle(app)
    require(frame["interaction"]["focused"] == ALL,
            f"{name} Tab did not focus the parent Checkbox")
    return frame, trace


def keyboard_and_disabled(app, initial_trace):
    before = settle(app)
    require(node(before, ALL).get("mixed") is True, "parent starts in mixed state")
    app.key("space")
    after_space = settle(app)
    require(node(after_space, ALL).get("checked") is True
            and node(after_space, ALL).get("mixed") is False,
            "Space did not accept Checked on the parent")
    app.key("tab")
    at_notes = settle(app)
    require(at_notes["interaction"]["focused"] == NOTES,
            "Tab did not move from the parent to Notes")
    app.key("enter")
    after_enter = settle(app)
    require(after_enter["interaction"]["focused"] == NOTES,
            "Enter moved focus from Notes")
    require(node(after_enter, NOTES).get("checked") is False,
            "Enter did not toggle Notes to unchecked")
    require(node(after_enter, ATTACHMENTS).get("checked") is True,
            "parent update did not preserve the sibling's accepted value")
    require(node(after_enter, ALL).get("mixed") is True,
            "parent did not return to the mixed state")
    before_disabled = after_enter
    error = app.wire("Action.activate", {"id": LOCKED}, expected_error="disabled")
    after_disabled = settle(app)
    require(after_disabled["interaction"]["focused"] == before_disabled["interaction"]["focused"]
            and [(node(after_disabled, key).get("checked"), node(after_disabled, key).get("mixed"))
                 for key in IDS]
            == [(node(before_disabled, key).get("checked"), node(before_disabled, key).get("mixed"))
                for key in IDS], "disabled activation changed selection or focus")
    return {"initial_tab_trace": initial_trace,
            "space":{"focus":ALL,"checked":node(after_space, ALL).get("checked"),
                     "mixed":node(after_space, ALL).get("mixed")},
            "enter":{"focus":NOTES,"notes_checked":False,"attachments_checked":True,
                     "parent_mixed":True},
            "disabled":{"id":LOCKED,"error":error,"focus_unchanged":True,
                        "selection_unchanged":True}}


def pose(plan, profile, repeat):
    name, width, height, *_ = profile
    plan.native_args = ["--forced-colors", "light"] if name == FORCED else []
    phases, captures = {}, []
    with launch(plan, f"repeat-{repeat}-{name}", width, height) as app:
        visible_windows(app, phases, "ready")
        frame, trace = configure(app, profile)
        proof = frame_state(frame, initial_state(frame), profile)
        visible_windows(app, phases, "configured")
        shot = capture(app, plan, name, frame=frame)
        path = plan.out / shot["name"]
        mark_samples = {stable_id: pixel_probe(frame, path, stable_id)
                        for stable_id in (ALL, NOTES, LOCKED)}
        captures.append({"shot": shot, "frame": frame, "state": proof,
                         "mark_samples": mark_samples})
        visible_windows(app, phases, "captured")
        keyboard = None
        if name == "wide-light":
            keyboard = keyboard_and_disabled(app, trace)
            frame = settle(app)
            shot = capture(app, plan, "wide-light-keyboard", frame=frame)
            path = plan.out / shot["name"]
            captures.append({"shot": shot, "frame": frame,
                             "keyboard_state":{"all_mixed":node(frame, ALL).get("mixed"),
                                               "notes_checked":node(frame, NOTES).get("checked"),
                                               "attachments_checked":node(frame, ATTACHMENTS).get("checked")},
                             "mark_samples":{key:pixel_probe(frame, path, key)
                                             for key in (ALL, ATTACHMENTS, LOCKED)}})
            visible_windows(app, phases, "keyboard")
        pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery child was not reaped")
    return {"profile":name,"pid":pid,"reaped":True,"window_samples":phases,
            "captures":captures,"keyboard":keyboard}


def verify(out, config_sha, evidence_sha):
    out = out.resolve(strict=True)
    files = pinned(out, out / "SHA256SUMS", evidence_sha)
    payload = {path.relative_to(out).as_posix() for path in out.rglob("*")
               if path.is_file() and path != out / "SHA256SUMS"}
    require(payload == set(files), "evidence file inventory differs")
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha
            and report["transports"] == ["Page.screenshot", "CLI", "MCP"]
            and report["inputs_before"] == report["inputs_after"],
            "config or screenshot transport receipt differs")
    require(set(report["runs"]) == {"1", "2"}, "expected two independent replay runs")
    expected_files = {"report.json"}
    expected_profiles = {item[0] for item in PROFILES}
    pids = set()
    for repeat in ("1", "2"):
        runs = report["runs"][repeat]
        require(set(runs) == expected_profiles, "profile inventory differs")
        for profile in PROFILES:
            name = profile[0]
            row = runs[name]
            phases = {"ready", "configured", "captured"}
            if name == "wide-light":
                phases.add("keyboard")
            require(row["reaped"] is True and row["pid"] not in pids
                    and set(row["window_samples"]) == phases
                    and all(value == 0 for value in row["window_samples"].values()),
                    f"{name} process/window cleanup differs")
            pids.add(row["pid"])
            expected_captures = 2 if name == "wide-light" else 1
            require(len(row["captures"]) == expected_captures, f"{name} capture count differs")
            for capture_record in row["captures"]:
                shot = capture_record["shot"]
                expected_files.add(f"repeat-{repeat}/{shot['name']}")
                path = out / f"repeat-{repeat}" / shot["name"]
                require(digest(path) == shot["sha256"], "PNG digest differs")
                require(read_png(path.read_bytes())[:2] == (shot["width"], shot["height"]),
                        "PNG dimensions differ")
                frame = capture_record["frame"]
                if "state" in capture_record:
                    require(capture_record["state"] == frame_state(frame, initial_state(frame), profile),
                            "Checkbox semantics or geometry readback differs")
                if "keyboard_state" in capture_record:
                    keyboard_state = capture_record["keyboard_state"]
                    require(keyboard_state == {"all_mixed":True,"notes_checked":False,
                                               "attachments_checked":True}
                            and node(frame, ALL).get("mixed") is True
                            and node(frame, NOTES).get("checked") is False
                            and node(frame, ATTACHMENTS).get("checked") is True,
                            "keyboard Checkbox state readback differs")
                for stable_id, recorded in capture_record["mark_samples"].items():
                    require(recorded == pixel_probe(frame, path, stable_id),
                            f"independent Checkbox PNG readback differs for {stable_id}")
            if name == "wide-light":
                require(row["keyboard"] is not None
                        and row["keyboard"]["disabled"] == {
                            "id":LOCKED,"error":"disabled","focus_unchanged":True,
                            "selection_unchanged":True}, "keyboard/disabled receipt differs")
    require(payload == expected_files, "missing or unexpected payload")
    for profile in expected_profiles:
        one = [capture["shot"]["sha256"] for capture in report["runs"]["1"][profile]["captures"]]
        two = [capture["shot"]["sha256"] for capture in report["runs"]["2"][profile]["captures"]]
        require(one == two, f"repeat PNG bytes differ for {profile}")
    return {"captures":10,"independent_gallery_processes":8,"window_samples":26,
            "transports":"Page.screenshot, CLI, MCP byte parity",
            "forced_colors":"generic light preview; no selected-item pair proof"}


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
    require(SHA.fullmatch(args.config_sha256) is not None, "bad config SHA-256")
    require(digest(args.config) == args.config_sha256, "config SHA-256 differs")
    if args.verify:
        print(json.dumps(verify(args.verify, args.config_sha256, args.evidence_sha256), indent=2))
        return
    config, binary = inputs(args.config, args.config_sha256, args.check_source)
    if args.check_source or args.check_inputs:
        print("source verified" if binary is None else "source and native binaries verified")
        return
    require(args.out is not None, "--out is required")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
            "output must be a new path under /tmp")
    out.mkdir(mode=0o700)
    runs = {}
    for repeat in (1, 2):
        folder = out / f"repeat-{repeat}"
        folder.mkdir()
        plan = SimpleNamespace(gallery=str(binary / "surface-material-gallery"),
                               cli=str(binary / "surface-devtools"), out=folder)
        runs[str(repeat)] = {profile[0]: pose(plan, profile, repeat) for profile in PROFILES}
    after, _ = inputs(args.config, args.config_sha256)
    require(config["source_sha256"] == after["source_sha256"]
            and config["binary_sha256"] == after["binary_sha256"],
            "source/native build inputs changed during replay")
    report = {"config_sha256":args.config_sha256,"source_commit":config["source_commit"],
              "source_tree":config["source_tree"],"source_sha256":config["source_sha256"],
              "binary_sha256":config["binary_sha256"],
              "inputs_before":{"source_sha256":config["source_sha256"],
                               "binary_sha256":config["binary_sha256"]},
              "inputs_after":{"source_sha256":after["source_sha256"],
                              "binary_sha256":after["binary_sha256"]},
              "transports":["Page.screenshot","CLI","MCP"],"runs":runs}
    (out / "report.json").write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out).as_posix()}\n"
        for path in sorted(out.rglob("*"), key=lambda item:item.relative_to(out).as_posix())
        if path.is_file()))
    print(json.dumps(verify(out, args.config_sha256, digest(out / "SHA256SUMS")), indent=2))


if __name__ == "__main__":
    main()

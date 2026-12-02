#!/usr/bin/env python3
"""Pinned headless Native Snackbar replay; no browser or timed-motion claim."""

import argparse
import importlib.util
import json
import sys
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / "carousel-audit/matrix"
sys.path.insert(0, str(MATRIX / "tools"))
from gallery_transport import require
from native_runtime import digest, focused, launch
from render_helpers import capture, find, layout, node, settle

spec = importlib.util.spec_from_file_location("snackbar_pins", MATRIX / "matrix.py")
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

SHOW_TEXT = "snackbar-show-text"
SHOW_UNDO = "snackbar-show-undo"
SHOW_LONG = "snackbar-show-long"
INLINE = "snackbar-inline-feedback"
TEXT = "變更已儲存"
UNDO = "專案已移到封存"
LONG = "已將跨部門協作專案移到另一個工作區。你可以復原這項變更。"
PROFILES = {
    "wide-light": {"viewport": (960, 804), "dark": False, "rtl": False, "large": False},
    "compact-dark-rtl-200": {"viewport": (320, 720), "dark": True, "rtl": True, "large": True},
}


def wait(app, predicate, message, timeout=8.0):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        frame = app.dom()
        if predicate(frame):
            return frame
        time.sleep(0.04)
    raise RuntimeError(message)


def exists(frame, stable_id):
    return find(frame, stable_id)[1] is not None


def compact_controls(app, frame):
    if not node(frame, "theme").get("checked"):
        app.activate("theme")
        frame = settle(app)
    require(node(frame, "theme").get("checked") is True, "dark theme did not apply")
    for stable_id, original, switched in (
        ("snackbar-direction", "由右至左", "由左至右"),
        ("snackbar-scale", "放大文字", "一般文字"),
    ):
        label = node(frame, stable_id).get("name")
        require(label in (original, switched), "unknown control label: " + stable_id)
        if label == original:
            app.activate(stable_id)
            frame = settle(app)
        require(node(frame, stable_id).get("name") == switched, "option did not apply: " + stable_id)
    return frame


def present(app, trigger, message, *, action_label=None):
    focus_to(app, trigger)
    app.key("enter")
    frame = wait(app, lambda f: exists(f, trigger), "Snackbar trigger disappeared")
    frame = wait(app, lambda f: any(
        item.get("text") == message and item.get("stable_id", "").startswith("gallery-snackbar-")
        for item in frame_nodes(f)), "Snackbar message did not appear")
    owner = node(frame, trigger)
    require(focused(frame) == trigger, "Snackbar trigger focus differs")
    text_id = next(item["stable_id"] for item in frame_nodes(frame)
                   if item.get("text") == message
                   and item.get("stable_id", "").startswith("gallery-snackbar-")
                   and item.get("stable_id", "").endswith("-text"))
    view_id = text_id[:-5]
    status = node(frame, text_id)
    require(status.get("role", "").lower() == "status" and status.get("text") == message,
            "Snackbar status semantics differ")
    measured = layout(frame, view_id)
    require(measured["bounds"]["width"] > 0 and measured["bounds"]["height"] > 0,
            "Snackbar panel has empty bounds")
    action_id, dismiss_id = view_id + "-action", view_id + "-dismiss"
    if action_label is not None:
        for stable_id, expected_name in ((action_id, action_label),
                                         (dismiss_id, "關閉通知")):
            control = node(frame, stable_id)
            require(control.get("role", "").lower() == "button"
                    and control.get("name") == expected_name,
                    "Snackbar control semantics differ: " + stable_id)
            box = layout(frame, stable_id)["bounds"]
            require(box["width"] >= 48 and box["height"] >= 48,
                    "Snackbar control is below 48 dp: " + stable_id)
    else:
        require(not exists(frame, action_id) and not exists(frame, dismiss_id),
                "Passive Snackbar has action controls")
    return frame, {"trigger": trigger, "view": view_id, "text": text_id,
                   "action": action_id if action_label else None,
                   "dismiss": dismiss_id if action_label else None,
                   "trigger_role": owner.get("role"), "trigger_name": owner.get("name"),
                   "panel": measured["bounds"]}


def frame_nodes(frame):
    return frame["dom"]["nodes"]


def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    (plan.out / (label + ".json")).write_text(
        json.dumps(frame, indent=2, ensure_ascii=False) + "\n")
    return {"shot": shot, "frame": label + ".json", "focused": focused(frame)}


def focus_to(app, stable_id):
    if focused(app.dom()) == stable_id:
        return []
    trace = []
    for _ in range(36):
        app.key("tab")
        current = focused(app.dom())
        trace.append(current)
        if current == stable_id:
            return trace
    raise RuntimeError(f"Tab did not reach {stable_id}: {trace!r}")


def reverse_tab(app):
    app.wire("Action.key", {"key": "tab", "extend": True})
    return settle(app)


def case_wide(args):
    label = "wide-light"
    folder = args.out / label
    folder.mkdir()
    (folder / "logs").mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder,
                           logs=folder / "logs")
    with launch(plan, label, *PROFILES[label]["viewport"]) as app:
        app.activate("section-2")
        frame = settle(app)
        require(not node(frame, "theme").get("checked", False), "wide profile is not light")

        frame, passive = present(app, SHOW_TEXT, TEXT)
        require(node(frame, passive["text"]).get("tab_index") in (None, -1),
                "Passive status is keyboard focusable")
        passive_start = time.monotonic()
        inline_before = layout(frame, INLINE)["bounds"]
        captures = {"passive-visible": take(app, plan, "passive-visible", frame)}
        frame = wait(app, lambda f: not exists(f, passive["view"])
                     and exists(f, INLINE) and node(f, INLINE).get("text") == TEXT,
                     "Passive Snackbar did not expire or inline feedback changed", timeout=12)
        passive_elapsed = time.monotonic() - passive_start
        require(passive_elapsed >= 3.0, "Passive Snackbar expired too early")
        inline_after = layout(frame, INLINE)["bounds"]
        require(inline_before == inline_after, "Passive expiry moved retained inline feedback")
        require(focused(frame) == SHOW_TEXT, "Passive expiry did not restore trigger focus")
        captures["passive-expired"] = take(app, plan, "passive-expired", frame)

        frame, actionable = present(app, SHOW_UNDO, UNDO, action_label="復原")
        action_start = time.monotonic()
        captures["actionable"] = take(app, plan, "actionable", frame)
        # Wait past one passive-message interval and keep the same actionable item.
        while time.monotonic() - action_start < 4.2:
            time.sleep(0.04)
            frame = app.dom()
        require(exists(frame, actionable["view"]) and exists(frame, actionable["action"])
                and exists(frame, actionable["dismiss"]),
                "Actionable Snackbar did not survive the passive duration")

        trace = focus_to(app, actionable["action"])
        frame = app.dom()
        require(focused(frame) == actionable["action"], "Tab did not focus Snackbar action")
        app.key("tab")
        frame = wait(app, lambda f: focused(f) == actionable["dismiss"],
                     "Tab did not move from action to close")
        reverse = reverse_tab(app)
        require(focused(reverse) == actionable["action"], "Shift+Tab did not return to action")
        app.key("enter")
        frame = wait(app, lambda f: not exists(f, actionable["view"])
                     and focused(f) == SHOW_UNDO,
                     "Enter action did not dismiss and restore trigger focus")
        captures["action-dismissed"] = take(app, plan, "action-dismissed", frame)

        frame, close_case = present(app, SHOW_UNDO, UNDO, action_label="復原")
        focus_to(app, close_case["action"])
        app.key("tab")
        frame = wait(app, lambda f: focused(f) == close_case["dismiss"],
                     "Tab did not reach close control")
        app.key("enter")
        frame = wait(app, lambda f: not exists(f, close_case["view"])
                     and focused(f) == SHOW_UNDO,
                     "Close did not dismiss and restore trigger focus")
        captures["close-dismissed"] = take(app, plan, "close-dismissed", frame)

        frame, escape_case = present(app, SHOW_UNDO, UNDO, action_label="復原")
        focus_to(app, escape_case["action"])
        app.key("escape")
        frame = wait(app, lambda f: not exists(f, escape_case["view"])
                     and focused(f) == SHOW_UNDO,
                     "Escape did not dismiss and restore trigger focus")
        captures["escape-dismissed"] = take(app, plan, "escape-dismissed", frame)
        require(app.proc.poll() is None, "Gallery exited during replay")
    require(app.proc.poll() is not None, "headless Gallery survived cleanup")
    result = {"profile": label, "viewport": list(PROFILES[label]["viewport"]),
              "dark": False, "rtl": False, "text_scale": 1,
              "passive": passive, "inline_before": inline_before, "inline_after": inline_after,
              "actionable": actionable, "close": close_case,
              "escape": escape_case, "elapsed": {"passive_expiry_seconds": passive_elapsed,
                                                   "actionable_wait_seconds": 4.2},
              "tab_trace": trace, "reverse_focus": focused(reverse), "captures": captures,
              "window_samples": plan.window_samples, "window_errors": plan.window_errors}
    return result


def case_compact(args):
    label = "compact-dark-rtl-200"
    profile = PROFILES[label]
    folder = args.out / label
    folder.mkdir()
    (folder / "logs").mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder,
                           logs=folder / "logs")
    with launch(plan, label, *profile["viewport"]) as app:
        app.activate("section-2")
        frame = settle(app)
        compact_controls(app, frame)
        frame, long_case = present(app, SHOW_LONG, LONG, action_label="復原工作區移動")
        panel = layout(frame, long_case["view"])["bounds"]
        text_box = layout(frame, long_case["text"])["bounds"]
        action_box = layout(frame, long_case["action"])["bounds"]
        dismiss_box = layout(frame, long_case["dismiss"])["bounds"]
        require(panel["x"] >= 0 and panel["y"] >= 0
                and panel["x"] + panel["width"] <= profile["viewport"][0]
                and panel["y"] + panel["height"] <= profile["viewport"][1],
                "Snackbar panel exceeds compact viewport")
        require(text_box["height"] > 40, "Large CJK text did not wrap")
        for box in (text_box, action_box, dismiss_box):
            require(box["x"] >= panel["x"] - 1 and box["y"] >= panel["y"] - 1
                    and box["x"] + box["width"] <= panel["x"] + panel["width"] + 1
                    and box["y"] + box["height"] <= panel["y"] + panel["height"] + 1,
                    "Snackbar child is outside the panel")
        require(dismiss_box["x"] + dismiss_box["width"] <= action_box["x"] + 1
                and min(action_box["y"], dismiss_box["y"]) >= text_box["y"] + text_box["height"] - 1,
                "RTL controls are not mirrored in a separate row below the message")
        capture_result = take(app, plan, "long-dark-rtl-200", frame)
        require(app.proc.poll() is None, "Gallery exited during compact replay")
    require(app.proc.poll() is not None, "headless Gallery survived cleanup")
    return {"profile": label, "viewport": list(profile["viewport"]), "dark": True,
            "rtl": True, "text_scale": 2, "long": long_case,
            "geometry": {"panel": panel, "text": text_box, "action": action_box,
                         "dismiss": dismiss_box}, "captures": {"long": capture_result},
            "window_samples": plan.window_samples, "window_errors": plan.window_errors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "source-manifest", "gallery", "cli", "out"):
        parser.add_argument("--" + key, type=Path, required=True)
    for key in ("commit", "tree", "parent", "manifest-sha256", "gallery-sha256", "cli-sha256"):
        parser.add_argument("--" + key, required=True)
    args = parser.parse_args()
    for key in ("source", "source_manifest", "gallery", "cli"):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    args.out = args.out.resolve()
    require(not args.out.exists(), "output already exists")
    initial = reference.check_pins(args)
    source_text = (args.source / "examples/material-gallery/src/snackbar_demo.rs").read_text()
    required_source = (SHOW_TEXT, SHOW_UNDO, SHOW_LONG, INLINE, "shortcut_target",
                      "snackbar_with_escape")
    require(all(value in source_text for value in required_source),
            "exact Snackbar source controls differ")
    args.out.mkdir(mode=0o700, parents=False)
    cases = [case_wide(args), case_compact(args)]
    final = reference.check_pins(args)
    require(final == initial, "source, manifest, Gallery or CLI changed during replay")
    report = {
        "status": "PASS", "pins": initial, "cases": cases,
        "limits": [
            "headless Native requests Reduce Motion; intermediate entry and exit paint needs timed real Metal",
            "native DOM semantics and screenshots do not prove emitted polite announcement count or spoken output",
            "Gallery Native control protocol has no pointer action; pointer release remains Browser/direct evidence",
            "native replay uses bounded host-time polling and does not control the clock",
            "source and binaries were checked against the same positive manifest before and after the replay",
        ],
    }
    (args.out / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    (args.out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(args.out).as_posix()}\n"
        for path in sorted(args.out.rglob("*")) if path.is_file() and path.name != "SHA256SUMS"))
    print(json.dumps({"status": "PASS", "profiles": len(cases), "pins": initial}))


if __name__ == "__main__":
    main()

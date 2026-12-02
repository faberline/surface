#!/usr/bin/env python3
"""Run exact-pin headless Native Checkbox evidence. Does not build."""
import argparse
import importlib.util
import json
import re
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
RECEIPTS = ROOT / "receipts"
MATRIX = ROOT / "carousel-audit/matrix"
sys.path.insert(0, str(MATRIX / "tools"))
from gallery_transport import require
from native_runtime import digest, focused, launch, same_box
from render_helpers import capture, layout, node, settle

spec = importlib.util.spec_from_file_location("carousel_pins", MATRIX / "matrix.py")
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

SHOW = "checkbox-demo-show"
THEME = "checkbox-demo-theme"
RTL = "checkbox-demo-rtl"
LARGE = "checkbox-demo-large-text"
ALL = "checkbox-demo-all"
NOTES = "checkbox-demo-notes"
ATTACHMENTS = "checkbox-demo-attachments"
LOCKED = "checkbox-demo-locked"
CONSENT = "checkbox-demo-consent"
ERRORS_SHOW = "checkbox-demo-errors-show"
ERRORS = {
    "checkbox-error-unchecked": ("未選取錯誤", "unchecked", "checkbox-error-unchecked-hint", "請確認未選取項目。"),
    "checkbox-error-checked": ("已選取錯誤", "checked", "checkbox-error-checked-hint", "請確認已選取項目。"),
    "checkbox-error-mixed": ("部分選取錯誤", "mixed", "checkbox-error-mixed-hint", "請確認部分選取項目。"),
}
WIDE = (960, 804)
COMPACT = (320, 960)
BASE_NAMES = {
    ALL: "同步全部",
    NOTES: "筆記",
    ATTACHMENTS: "附件",
    LOCKED: "已鎖定的專案",
    CONSENT: "允許在行動網路上同步大型附件",
}
BASE_STATES = {
    ALL: "mixed",
    NOTES: "checked",
    ATTACHMENTS: "unchecked",
    LOCKED: "mixed",
    CONSENT: "unchecked",
}
HELP_ID = "checkbox-demo-error-hint"
HELP_TEXT = "請勾選後再繼續。"


def selected(frame, stable_id):
    item = node(frame, stable_id)
    for key in ("selected", "checked"):
        if type(item.get(key)) is bool:
            return item[key]
    raise RuntimeError("missing selected state: " + stable_id)


def choose(app, frame, stable_id, wanted):
    if selected(frame, stable_id) != wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(selected(frame, stable_id) is wanted, "control state differs: " + stable_id)
    return frame


def focus_to(app, stable_id):
    trace = []
    for _ in range(36):
        if focused(app.dom()) == stable_id:
            return trace
        app.key("tab")
        frame = settle(app)
        trace.append(focused(frame))
        if trace[-1] == stable_id:
            return trace
    raise RuntimeError("Tab did not reach " + stable_id + ": " + repr(trace))


def checkbox(frame, stable_id, *, name, value, disabled=False, invalid=False, described_by=None,
             description_text=None, require_wrap=False):
    item = node(frame, stable_id)
    require(item.get("role", "").lower() == "checkbox", "checkbox role differs: " + stable_id)
    require(item.get("name") == name, "checkbox accessible name differs: " + stable_id)
    require(item.get("checked") is (value != "unchecked"), "checked value differs: " + stable_id)
    require(item.get("mixed", False) is (value == "mixed"), "mixed value differs: " + stable_id)
    require(item.get("disabled", False) is disabled, "disabled value differs: " + stable_id)
    require(item.get("invalid", False) is invalid, "invalid value differs: " + stable_id)
    require(item.get("described_by_text") == described_by,
            "described-by reference differs: " + stable_id)

    measured = layout(frame, stable_id)
    label_id = stable_id + "-label"
    label_layout = layout(frame, label_id)
    box_layout = layout(frame, stable_id + "-box")
    target, label, box, clip = (measured["bounds"], label_layout["bounds"],
                                box_layout["bounds"], measured["clip"])
    require(target["width"] >= 48 and target["height"] >= 48,
            "checkbox target is below 48 dp: " + stable_id)
    require(box["width"] == 18 and box["height"] == 18,
            "checkbox artwork is not 18 dp: " + stable_id)
    require(label["width"] > 0 and label["height"] > 0 and same_box(target, label)
            and same_box(target, box) and same_box(clip, target),
            "checkbox label, artwork, or target is clipped: " + stable_id)
    if require_wrap:
        require(label["height"] >= 96, "200% consent label did not wrap to three lines")

    linked_text = None
    if described_by is not None:
        hint = node(frame, described_by)
        require(hint.get("role", "").lower() == "text"
                and hint.get("text") == description_text,
                "visible help text differs: " + stable_id)
        hint_bounds = layout(frame, described_by)["bounds"]
        require(hint_bounds["width"] > 0 and hint_bounds["height"] > 0
                and same_box(clip, hint_bounds), "linked help text is clipped: " + stable_id)
        linked_text = hint.get("text")

    return {
        "id": stable_id,
        "role": item["role"],
        "name": item["name"],
        "checked": item["checked"],
        "mixed": item.get("mixed", False),
        "disabled": item.get("disabled", False),
        "invalid": item.get("invalid", False),
        "described_by_text": item.get("described_by_text"),
        "description_text_node": linked_text,
        "bounds": target,
        "label_bounds": label,
        "box_bounds": box,
        "clip": clip,
    }


def base_rows(frame, *, compact=False, group_value=None):
    expected = BASE_STATES.copy()
    if group_value is not None:
        expected.update(dict.fromkeys((ALL, NOTES, ATTACHMENTS), group_value))
    rows = {}
    for stable_id, value in expected.items():
        invalid = stable_id == CONSENT
        rows[stable_id] = checkbox(
            frame,
            stable_id,
            name=BASE_NAMES[stable_id],
            value=value,
            disabled=stable_id == LOCKED,
            invalid=invalid,
            described_by=HELP_ID if invalid else None,
            description_text=HELP_TEXT if invalid else None,
            require_wrap=compact and stable_id == CONSENT,
        )
    return rows


def take(app, plan, label, frame):
    shot = capture(app, plan, label, frame=frame)
    frame_name = label + ".json"
    (plan.out / frame_name).write_text(json.dumps(frame, indent=2, ensure_ascii=False) + "\n")
    return {"screenshot": shot, "frame": frame_name, "focus": focused(frame)}


def open_demo(app):
    frame = settle(app)
    require(node(frame, SHOW).get("role", "").lower() == "button",
            "Checkbox Gallery entry is missing")
    app.activate(SHOW)
    frame = settle(app)
    require(node(frame, ALL).get("role", "").lower() == "checkbox",
            "Checkbox Gallery route did not open")
    return frame


def plan_for(args, out, label):
    folder = out / label
    folder.mkdir()
    logs = folder / "logs"
    logs.mkdir()
    return folder, SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=logs)


def case_wide(args, out):
    name = "wide-light-ltr"
    folder, plan = plan_for(args, out, name)
    with launch(plan, name, *WIDE) as app:
        frame = open_demo(app)
        for stable_id, wanted in ((THEME, False), (RTL, False), (LARGE, False)):
            frame = choose(app, frame, stable_id, wanted)
        mixed = base_rows(frame)
        require(mixed[ALL]["mixed"] and mixed[NOTES]["checked"]
                and not mixed[ATTACHMENTS]["checked"],
                "Select All mixed state does not match its child values")
        require(mixed[LOCKED]["mixed"] and mixed[LOCKED]["disabled"],
                "disabled mixed row differs")
        require(mixed[CONSENT]["description_text_node"] == HELP_TEXT,
                "consent help is not linked to visible text")

        trace = focus_to(app, ALL)
        frame = settle(app)
        require(focused(frame) == ALL, "Tab did not focus the mixed parent")
        focused_capture = take(app, plan, "wide-mixed-focused", frame)

        app.key("space")
        frame = settle(app)
        checked_rows = base_rows(frame, group_value="checked")
        require(checked_rows[ALL]["checked"] and not checked_rows[ALL]["mixed"]
                and checked_rows[NOTES]["checked"] and checked_rows[ATTACHMENTS]["checked"],
                "Space did not request checked on the parent and both children")
        require(focused(frame) == ALL, "Space moved focus away from the parent")
        space_capture = take(app, plan, "wide-space-checked", frame)

        app.key("enter")
        frame = settle(app)
        unchecked_rows = base_rows(frame, group_value="unchecked")
        require(not unchecked_rows[ALL]["checked"] and not unchecked_rows[ALL]["mixed"]
                and not unchecked_rows[NOTES]["checked"]
                and not unchecked_rows[ATTACHMENTS]["checked"],
                "Enter did not clear the parent and both children")
        require(unchecked_rows[LOCKED]["mixed"] and unchecked_rows[LOCKED]["disabled"],
                "parent activation changed the disabled mixed row")
        enter_capture = take(app, plan, "wide-enter-unchecked", frame)
        require(app.proc.poll() is None, "Gallery exited during wide replay")

    require(app.proc.poll() is not None, "wide Gallery survived cleanup")
    require(plan.window_samples and all(type(value) in (int, float) and value == 0
                                        for value in plan.window_samples),
            "wide replay saw an onscreen Gallery window")
    require(not plan.window_errors, "wide window observer failed")
    return {
        "profile": name,
        "viewport": list(WIDE),
        "dark": False,
        "rtl": False,
        "text_scale": 1,
        "initial_rows": mixed,
        "after_space": checked_rows,
        "after_enter": unchecked_rows,
        "tab_trace_to_parent": trace,
        "captures": {"mixed_focused": focused_capture, "space_checked": space_capture,
                     "enter_unchecked": enter_capture},
        "process_exited": True,
        "process_exit_status": app.proc.returncode,
        "window_samples": plan.window_samples,
        "window_errors": plan.window_errors,
    }


def case_compact(args, out):
    name = "compact-dark-rtl-200"
    folder, plan = plan_for(args, out, name)
    with launch(plan, name, *COMPACT) as app:
        frame = open_demo(app)
        for stable_id, wanted in ((THEME, True), (RTL, True), (LARGE, True)):
            frame = choose(app, frame, stable_id, wanted)
        require(selected(frame, THEME) and selected(frame, RTL) and selected(frame, LARGE),
                "dark RTL 200% profile did not apply")
        base = base_rows(frame, compact=True)
        require(base[ALL]["mixed"] and base[NOTES]["checked"]
                and not base[ATTACHMENTS]["checked"],
                "compact parent and child values differ")
        consent_trace = focus_to(app, CONSENT)
        frame = settle(app)
        base = base_rows(frame, compact=True)
        require(focused(frame) == CONSENT, "Tab did not focus the long consent checkbox")
        consent_capture = take(app, plan, "compact-consent-error", frame)

        errors_trace = focus_to(app, ERRORS_SHOW)
        frame = settle(app)
        require(focused(frame) == ERRORS_SHOW, "Tab did not focus the error samples control")
        app.key("enter")
        frame = settle(app)
        error_rows = {}
        for stable_id, (name_text, value, hint_id, hint_text) in ERRORS.items():
            error_rows[stable_id] = checkbox(
                frame,
                stable_id,
                name=name_text,
                value=value,
                invalid=True,
                described_by=hint_id,
                description_text=hint_text,
            )
        require(len(error_rows) == 3, "not all three error values were checked")
        screenshots = {}
        for stable_id in ERRORS:
            trace = focus_to(app, stable_id)
            frame = settle(app)
            name_text, value, hint_id, hint_text = ERRORS[stable_id]
            error_rows[stable_id] = checkbox(
                frame,
                stable_id,
                name=name_text,
                value=value,
                invalid=True,
                described_by=hint_id,
                description_text=hint_text,
            )
            require(focused(frame) == stable_id, "Tab focus differs: " + stable_id)
            screenshots[stable_id] = take(app, plan, stable_id, frame)
            error_rows[stable_id]["focus_trace"] = trace
        require(app.proc.poll() is None, "Gallery exited during compact replay")

    require(app.proc.poll() is not None, "compact Gallery survived cleanup")
    require(plan.window_samples and all(type(value) in (int, float) and value == 0
                                        for value in plan.window_samples),
            "compact replay saw an onscreen Gallery window")
    require(not plan.window_errors, "compact window observer failed")
    return {
        "profile": name,
        "viewport": list(COMPACT),
        "dark": True,
        "rtl": True,
        "text_scale": 2,
        "base_rows": base,
        "tab_trace_to_consent": consent_trace,
        "tab_trace_to_error_samples": errors_trace,
        "error_rows": error_rows,
        "captures": {"consent_error": consent_capture, "error_values": screenshots},
        "process_exited": True,
        "process_exit_status": app.proc.returncode,
        "window_samples": plan.window_samples,
        "window_errors": plan.window_errors,
    }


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
    require(args.out.parent == RECEIPTS and args.out.name.startswith("checkbox-")
            and not args.out.exists(), "output must be a fresh Checkbox child of durable receipts")
    pins = reference.check_pins(args)
    args.out.mkdir(mode=0o700, parents=False)
    cases = [case_wide(args, args.out), case_compact(args, args.out)]
    require(reference.check_pins(args) == pins, "source or stock binary changed during replay")
    report = {
        "status": "PASS",
        "pins": pins,
        "cases": cases,
        "limits": [
            "Native DOM snapshots verify Surface role, name, checked, mixed, disabled, invalid, and visible help-node linkage; they do not prove screen-reader speech.",
            "This protocol uses semantic key and activation actions only; it does not send pointer or physical touch input.",
            "The compact profile uses a 320 by 960 logical viewport to keep long labels, help, and all error samples reachable.",
            "PNG parity proves identical bytes from Page.screenshot, CLI, and MCP for each saved frame; it is not a cross-platform visual comparison.",
            "Source and executable digests must also be bound to the separate exact stock build receipt.",
        ],
    }
    (args.out / "report.json").write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    files = sorted(path for path in args.out.rglob("*") if path.is_file() and path.name != "SHA256SUMS")
    (args.out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(args.out).as_posix()}\n" for path in files))
    print(json.dumps({"status": "PASS", "profiles": len(cases), "captures": 7}))


if __name__ == "__main__":
    main()

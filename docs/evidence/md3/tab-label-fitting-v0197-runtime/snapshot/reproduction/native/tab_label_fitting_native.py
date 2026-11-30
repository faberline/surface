#!/usr/bin/env python3
"""Headless native replay for adaptive Material Tabs label fitting."""
import argparse, json, os, re, subprocess, time
from pathlib import Path
from types import SimpleNamespace
from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import capture, find, layout, node, settle, visible
from window_check import onscreen_windows

SECTION, SHOW, BACK = "section-0", "tabs-demo-fitting-show", "tabs-demo-back"
THEME, RTL, LARGE = "tabs-demo-theme", "tabs-demo-rtl", "tabs-demo-large"
LIST, LAST, PANEL = "tabs-demo-primary", "tabs-demo-history", "tabs-demo-history-panel"
TABS = ("tabs-demo-overview", "tabs-demo-lock", "tabs-demo-activity", "tabs-demo-people", LAST)
PROFILES = {"wide-light-fixed": (960, 800, False, False, True),
            "compact-dark-rtl-200": (320, 960, True, True, True)}
TRANSPORTS = ("Page.screenshot", "CLI", "MCP")
SHA = re.compile(r"[0-9a-f]{64}")
CONFIG_FIELDS = {"source", "source_commit", "source_tree", "source_files", "binary_manifest", "binary_sha256"}

def wait_for(app, predicate, message, timeout=6.):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        frame = app.dom()
        if predicate(frame): return frame
        time.sleep(.04)
    raise RuntimeError(message)

def config_inputs(path, expected, binaries=True):
    require(SHA.fullmatch(expected or "") and digest(path) == expected, "config SHA differs")
    config = json.loads(path.read_text())
    require(set(config) == CONFIG_FIELDS, "unexpected config fields")
    require(re.fullmatch(r"[0-9a-f]{40}", config["source_commit"] or "") and
            re.fullmatch(r"[0-9a-f]{40}", config["source_tree"] or "") and
            type(config["source_files"]) is int and config["source_files"] > 0, "source pins incomplete")
    if not binaries: return config, None
    manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(SHA.fullmatch(config["binary_sha256"] or "") and digest(manifest) == config["binary_sha256"], "binary manifest SHA differs")
    names = {}
    for row in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        require(match is not None, "invalid binary manifest row")
        checksum, name = match.groups(); binary = manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"} and name not in names and
                binary.is_file() and not binary.is_symlink() and digest(binary) == checksum and os.access(binary, os.X_OK),
                f"invalid native binary: {name}")
        names[name] = checksum
    require(set(names) == {"surface-material-gallery", "surface-devtools"}, "manifest must list Gallery and DevTools")
    return config, names

def check_source(config):
    source = Path(config["source"]).resolve(strict=True); env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    revs = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"], text=True, env=env).splitlines()
    files = subprocess.check_output(["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"], text=True, env=env).splitlines()
    status = subprocess.check_output(["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"], text=True, env=env)
    require(revs == [config["source_commit"], config["source_tree"]] and len(files) == config["source_files"] and not status,
            "source commit/tree/count or clean state differs")
    required = {"examples/material-gallery/src/tabs_demo.rs": (SHOW, "fit_labels", '"tabs-demo-history-panel"', '"搜尋歷史記錄"'),
                "crates/surface-material/src/tab_bar.rs": ("fit_labels", "SCROLL_CELL_MIN", "MIN_TARGET: f32 = 48."),
                "examples/material-gallery/src/lib.rs": ("TabsDemo::show_fitting_button",),
                "e2e/src/material_tabs.rs": ('LABEL_FITTING_STEPS: [&str; 2] = ["M417", "M418"]',)}
    for rel, needles in required.items():
        text = (source / rel).read_text()
        require(all(value in text for value in needles), f"label-fitting source entry point missing: {rel}")

def tab_state(frame, stable_id):
    value = node(frame, stable_id)
    return {"name": value.get("name"), "selected": value.get("selected"), "disabled": value.get("disabled"), "role": value.get("role")}

def check_tab_geometry(target, label, tab_id):
    require(target["width"] >= 47.5 and target["height"] >= 47.5,
            f"{tab_id} target is below 48 dp: {target}")
    require(label["width"] > 0 and 0 < label["height"] <= 81.5,
            f"{tab_id} label is empty or exceeds two lines: {label}")
    for axis, size in (("x", "width"), ("y", "height")):
        require(label[axis] >= target[axis] - .5
                and label[axis] + label[size] <= target[axis] + target[size] + .5,
                f"{tab_id} label leaves its target: {label}, {target}")

def assert_fit(frame, layout_name, rtl, large):
    states, boxes, widths = {}, {}, []
    for tab_id in TABS:
        value = node(frame, tab_id); require(value.get("role", "").lower() == "tab", f"{tab_id} is not a tab")
        measured = layout(frame, tab_id); box = measured["bounds"]
        widths.append(box["width"])
        label = layout(frame, f"{tab_id}-label")["bounds"]
        check_tab_geometry(box, label, tab_id)
        require(measured["clip"]["width"] > 0., f"{tab_id} has no viewport clip")
        states[tab_id] = tab_state(frame, tab_id)
        boxes[tab_id] = {"target": box, "label": label, "clip": measured["clip"]}
    viewport_width = frame["layout"]["viewport"]["width"]
    if layout_name == "fixed":
        require(max(widths) - min(widths) <= .5 and sum(widths) <= viewport_width + .5,
                "wide tabs are not equal-width fixed cells")
    else:
        require(sum(widths) > viewport_width + .5,
                "compact tabs do not require a scrollable strip")
    first_x, last_x = boxes[TABS[0]]["target"]["x"], boxes[LAST]["target"]["x"]
    require((first_x > last_x) is rtl, "tab order did not follow the requested reading direction")
    return {"layout": layout_name, "rtl": rtl, "text_scale": 2 if large else 1, "tabs": states, "geometry": boxes}

def enter_tab(app, target, events, after=None):
    trace = focus_by_tab(app, target, limit=64)
    frame = wait_for(app, lambda f: f["interaction"]["focused"] == target, f"Tab did not focus {target}")
    visible(frame, target); events.append({"event": "tab-focus", "target": target, "trace": trace})
    app.key("enter"); expected = after or target
    events.append({"event": "enter", "target": target, "focus_after": expected})
    return wait_for(app, lambda f: f["interaction"]["focused"] == expected, f"Enter did not leave focus at {expected}")

def configure(app, dims, dark, rtl, large, events):
    frame = settle(app); require((frame["layout"]["viewport"]["width"], frame["layout"]["viewport"]["height"]) == dims, "viewport differs")
    if find(frame, SHOW)[1] is None:
        app.activate(SECTION); events.append({"event": "semantic-activate", "target": SECTION})
        wait_for(app, lambda f: find(f, SHOW)[1] is not None, "section 0 did not reveal fitting route")
    enter_tab(app, SHOW, events, BACK)
    frame = wait_for(app, lambda f: find(f, LIST)[1] is not None, "fitting route did not open")
    for stable_id, expected in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        item = node(frame, stable_id); actual = item.get("selected", item.get("checked"))
        if actual is not expected:
            enter_tab(app, stable_id, events); frame = settle(app)
    frame = settle(app)
    for stable_id, expected in ((THEME, dark), (RTL, rtl), (LARGE, large)):
        item = node(frame, stable_id); require(item.get("selected", item.get("checked")) is expected, f"profile control differs: {stable_id}")
    return frame

def sample_windows(app, samples, key):
    require(app.proc.poll() is None, f"Gallery exited during {key}")
    samples[key] = onscreen_windows(app.proc.pid); require(samples[key] == 0, f"visible window during {key}")

def save(app, plan, title, frame, windows):
    shot = capture(app, plan, title, frame=frame); sample_windows(app, windows, title)
    width, height, _ = read_png((plan.out / shot["name"]).read_bytes()); vp = frame["layout"]["viewport"]
    require((width, height) == (vp["width"], vp["height"]), "PNG dimensions differ")
    return shot

def run_profile(config, profile, repeat, out):
    width, height, dark, rtl, large = PROFILES[profile]; folder = out / f"repeat-{repeat}" / profile; folder.mkdir(parents=True)
    binary_dir = Path(config["binary_manifest"]).resolve().parent; logs = out / "logs"
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"), cli=str(binary_dir / "surface-devtools"), out=folder, logs=logs)
    events, windows, run_name = [], {}, f"repeat-{repeat}-{profile}"
    with launch(plan, run_name, width, height) as app:
        sample_windows(app, windows, "ready")
        frame = configure(app, (width, height), dark, rtl, large, events)
        label = "fixed" if width == 960 else "fitted-scrollable"
        initial_geometry = assert_fit(frame, label, rtl, large)
        initial = save(app, plan, f"{profile}-initial", frame, windows)
        trace = focus_by_tab(app, TABS[0]); frame = wait_for(app, lambda f: f["interaction"]["focused"] == TABS[0], "Tab did not focus first tab")
        events.append({"event": "tab-focus", "target": TABS[0], "trace": trace})
        app.key("end"); events.append({"event": "end", "target": TABS[0]})
        frame = wait_for(app, lambda f: f["interaction"]["focused"] == LAST, "End did not focus final tab")
        require(tab_state(frame, LAST)["selected"] is False, "End selected before Enter")
        app.key("enter"); events.append({"event": "enter", "target": LAST})
        frame = wait_for(app, lambda f: tab_state(f, LAST)["selected"] is True and find(f, PANEL)[1] is not None and
                         f["interaction"]["focused"] == LAST, "Enter did not select named tab/panel and retain focus")
        target = node(frame, LAST)
        require(target.get("tab_controls") == PANEL, "final tab does not identify its panel")
        final_geometry = assert_fit(frame, label, rtl, large)
        final = save(app, plan, f"{profile}-history-selected", frame, windows); pid = app.proc.pid
    require(app.proc.returncode is not None, "Gallery process was not reaped")
    event_path = logs / f"{run_name}.events.jsonl"
    event_path.write_text("".join(json.dumps(e, ensure_ascii=False, sort_keys=True) + "\n" for e in events))
    return {"profile": profile, "repeat": repeat, "pid": pid, "reaped": True, "viewport": [width, height],
            "dark": dark, "rtl": rtl, "text_scale": 2 if large else 1, "window_samples": windows,
            "initial": initial_geometry, "selected": final_geometry, "selected_tab": LAST, "selected_panel": PANEL,
            "focus_retained": LAST, "event_log": event_path.relative_to(out).as_posix(),
            "gallery_log": (logs / f"{run_name}.gallery.log").relative_to(out).as_posix(),
            "captures": {"initial": initial, "history_selected": final}}

def verify(out, config_path, config_sha, evidence_sha, archive=False):
    out = out.resolve(strict=True)
    if not archive: require(out.is_relative_to(Path("/tmp").resolve()), "live evidence must be under /tmp")
    require(SHA.fullmatch(config_sha or "") and digest(config_path) == config_sha, "config seal differs")
    config = json.loads(config_path.read_text())
    require(set(config) == CONFIG_FIELDS and SHA.fullmatch(config.get("binary_sha256", "")) and
            re.fullmatch(r"[0-9a-f]{40}", config.get("source_commit", "")) and
            re.fullmatch(r"[0-9a-f]{40}", config.get("source_tree", "")) and
            type(config.get("source_files")) is int and config["source_files"] > 0, "archive pins incomplete")
    if not archive:
        live, _ = config_inputs(config_path, config_sha); check_source(live); require(live == config, "live pins changed")
    require(SHA.fullmatch(evidence_sha or "") and digest(out / "SHA256SUMS") == evidence_sha, "evidence seal differs")
    inventory = {}
    for line in (out / "SHA256SUMS").read_text().splitlines():
        m = re.fullmatch(r"([0-9a-f]{64})  (.+)", line); require(m is not None, "bad evidence row")
        checksum, name = m.groups(); rel = Path(name); path = out / rel
        require(not rel.is_absolute() and ".." not in rel.parts and name not in inventory and path.is_file() and
                not path.is_symlink() and digest(path) == checksum, f"invalid sealed file {name}")
        inventory[name] = checksum
    report = json.loads((out / "report.json").read_text())
    require(report["config_sha256"] == config_sha and report["source_commit"] == config["source_commit"] and
            report["source_tree"] == config["source_tree"] and report["source_files"] == config["source_files"] and
            report["binary_sha256"] == config["binary_sha256"] and report["transports"] == list(TRANSPORTS), "report pins differ")
    require(set(report["runs"]) == {"1", "2"}, "two repeats required")
    expected, pids, count, repeat_hashes = {"report.json"}, set(), 0, {}
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for profile, result in profiles.items():
            width, height, dark, rtl, large = PROFILES[profile]
            require(result["reaped"] and result["pid"] not in pids, "process was not uniquely reaped"); pids.add(result["pid"])
            require(result["viewport"] == [width, height] and result["dark"] is dark and result["rtl"] is rtl and
                    result["text_scale"] == (2 if large else 1), "profile differs")
            require(result["selected_tab"] == LAST and result["selected_panel"] == PANEL and result["focus_retained"] == LAST,
                    "final tab/panel/focus receipt differs")
            require(result["window_samples"] and all(x == 0 for x in result["window_samples"].values()), "window receipt is not zero")
            for state in ("initial", "selected"):
                for tab in TABS:
                    box = result[state]["geometry"][tab]
                    check_tab_geometry(box["target"], box["label"], tab)
            for key in ("event_log", "gallery_log"):
                rel = result[key]; expected.add(rel); require((out / rel).is_file(), f"missing log {rel}")
            log_text = (out / result["gallery_log"]).read_text()
            require(not re.search(r"/(?:Users|private/tmp|tmp)/[^\s]+", log_text) and
                    not any(word in log_text.lower() for word in ("authorization:", "password:", "api_key:")),
                    "Gallery process log is not sanitized")
            events = [json.loads(s) for s in (out / result["event_log"]).read_text().splitlines()]
            require(events[0]["event"] in {"semantic-activate", "tab-focus"},
                    "unexpected Gallery keyboard journey start")
            if events[0]["event"] == "semantic-activate":
                require(events.pop(0)["target"] == SECTION, "unexpected Gallery section")
            require([(e["event"], e["target"]) for e in events[:2]] ==
                    [("tab-focus", SHOW), ("enter", SHOW)]
                    and events[1]["focus_after"] == BACK
                    and [(e["event"], e["target"]) for e in events[-3:]] ==
                    [("tab-focus", TABS[0]), ("end", TABS[0]), ("enter", LAST)],
                    "ordered launcher and Tab, End, Enter evidence is missing")
            require(set(result["captures"]) == {"initial", "history_selected"}, "capture states differ")
            for state, shot in result["captures"].items():
                hashes = set()
                for transport, receipt in shot["transport_pngs"].items():
                    rel = f"repeat-{repeat}/{profile}/{receipt['name']}"; expected.add(rel)
                    require(rel in inventory and digest(out / rel) == receipt["sha256"], f"PNG differs: {transport}")
                    hashes.add(receipt["sha256"])
                require(hashes == {shot["sha256"]}, "Page/CLI/MCP bytes differ")
                repeat_hashes.setdefault((profile, state), set()).add(shot["sha256"])
                w, h, _ = read_png((out / f"repeat-{repeat}/{profile}/{shot['name']}").read_bytes())
                require((w, h) == (width, height) and shot["scale"] == 1, "PNG dimensions/scale differ")
                count += 3
    require(set(inventory) == expected, "sealed inventory differs")
    require(all(len(values) == 1 for values in repeat_hashes.values()), "the two exact repeats differ")
    return {"source_commit": config["source_commit"], "source_tree": config["source_tree"], "repeats": 2,
            "profiles": len(PROFILES), "screenshots": count, "visible_windows": 0, "transports": list(TRANSPORTS),
            "transport_png_parity": "byte-identical", "offline_archive": archive,
            "limits": ["No Browser/WebGPU proof", "No spoken VoiceOver proof"]}

def main():
    p = argparse.ArgumentParser(description=__doc__); modes = p.add_mutually_exclusive_group(required=True)
    modes.add_argument("--check-source", action="store_true"); modes.add_argument("--check-inputs", action="store_true"); modes.add_argument("--run", action="store_true")
    modes.add_argument("--verify", action="store_true"); modes.add_argument("--verify-archive", action="store_true")
    p.add_argument("--config", type=Path, required=True); p.add_argument("--config-sha256", required=True)
    p.add_argument("--out", type=Path); p.add_argument("--evidence-sha256"); a = p.parse_args()
    if a.verify or a.verify_archive:
        require(a.out is not None and a.evidence_sha256 is not None, "verify needs --out and evidence SHA")
        print(json.dumps(verify(a.out, a.config, a.config_sha256, a.evidence_sha256, a.verify_archive), indent=2)); return
    config, _ = config_inputs(a.config, a.config_sha256, binaries=not a.check_source); check_source(config)
    if a.check_source:
        print(json.dumps({k: config[k] for k in ("source_commit", "source_tree", "source_files")}, indent=2)); return
    if a.check_inputs:
        print(json.dumps({k: config[k] for k in ("source_commit", "source_tree", "source_files", "binary_sha256")}, indent=2)); return
    require(a.out is not None, "run needs --out"); out = a.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(), "choose a new /tmp output")
    out.mkdir(mode=0o700); (out / "logs").mkdir()
    runs = {str(i): {profile: run_profile(config, profile, i, out) for profile in PROFILES} for i in (1, 2)}
    require(config == config_inputs(a.config, a.config_sha256)[0], "source or binaries changed during replay")
    report = {"config_sha256": a.config_sha256, "source_commit": config["source_commit"], "source_tree": config["source_tree"],
              "source_files": config["source_files"], "binary_sha256": config["binary_sha256"], "transports": list(TRANSPORTS), "runs": runs}
    (out / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2, sort_keys=True) + "\n")
    (out / "SHA256SUMS").write_text("".join(f"{digest(f)}  {f.relative_to(out).as_posix()}\n" for f in sorted(out.rglob("*")) if f.is_file()))
    print(json.dumps(verify(out, a.config, a.config_sha256, digest(out / "SHA256SUMS")), indent=2))

if __name__ == "__main__": main()

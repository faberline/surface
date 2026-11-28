#!/usr/bin/env python3
"""Portable integrity and source/runtime readback for q93 Tab page swipe evidence."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import runpy
import subprocess
import sys
import tempfile

HEX = re.compile(r"[0-9a-f]{64}\Z")


def need(ok, message):
    if not ok:
        raise RuntimeError(message)


def sha(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def data(path):
    return json.loads(Path(path).read_text())


def rows(path, allow_dot=False):
    found, names = {}, []
    for line in Path(path).read_text().splitlines():
        value, name = line.split("  ", 1)
        if allow_dot:
            name = name.removeprefix("./")
        rel = PurePosixPath(name)
        need(HEX.fullmatch(value) and not rel.is_absolute() and ".." not in rel.parts
             and rel.as_posix() == name and name not in found, f"bad manifest row: {name}")
        found[name] = value
        names.append(name)
    need(names == sorted(names) and names, f"empty or unsorted manifest: {path}")
    return found


def inventory(root, index, expected_sha):
    root, index = Path(root).resolve(strict=True), Path(index).resolve(strict=True)
    need(sha(index) == expected_sha, f"manifest digest differs: {index}")
    members = rows(index)
    for name, expected in members.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == expected, f"manifest member differs: {name}")
    actual = {path.relative_to(root).as_posix() for path in root.rglob("*")
              if path.is_file() and path != index}
    need(actual == set(members), f"manifest inventory differs: {root}")
    return members


def verify_source(root, pins):
    source = root / "source"
    manifest = source / "source.sha256"
    bundle = source / "source.bundle"
    patch = source / "forward.patch"
    need(sha(manifest) == pins["source"]["manifest_sha256"]
         and sha(bundle) == pins["source"]["bundle_sha256"]
         and sha(patch) == pins["source"]["patch_sha256"], "source seals differ")
    with tempfile.TemporaryDirectory(prefix="surface-q93-tab-swipe-source-", dir="/tmp") as tmp:
        checkout = Path(tmp) / "source"
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", str(bundle), str(checkout)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "bundle", "verify", str(bundle)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach",
                        pins["source"]["commit"]], check=True, capture_output=True, text=True)
        commit, tree = subprocess.check_output(
            ["git", "-C", str(checkout), "rev-parse", "HEAD", "HEAD^{tree}"], text=True).splitlines()
        need((commit, tree) == (pins["source"]["commit"], pins["source"]["tree"]),
             "bundled source commit/tree differs")
        manifest_rows = rows(manifest)
        need(len(manifest_rows) == pins["source"]["files"], "source file count differs")
        for name, expected in manifest_rows.items():
            path = checkout / name
            need(path.is_file() and sha(path) == expected, f"source file differs: {name}")
        actual = {path.relative_to(checkout).as_posix() for path in checkout.rglob("*")
                  if path.is_file() and ".git" not in path.relative_to(checkout).parts}
        need(actual == set(manifest_rows), "bundled source inventory differs")

        base_commit = pins["source"]["base_commit"]
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach", base_commit],
                       check=True, capture_output=True, text=True)
        base_tree = subprocess.check_output(["git", "-C", str(checkout), "rev-parse", "HEAD^{tree}"],
                                            text=True).strip()
        need(base_tree == pins["source"]["base_tree"], "synthetic base tree differs")
        subprocess.run(["git", "-C", str(checkout), "apply", "--index", str(patch)],
                       check=True, capture_output=True, text=True)
        reconstructed = subprocess.check_output(["git", "-C", str(checkout), "write-tree"],
                                                text=True).strip()
        need(reconstructed == pins["source"]["tree"], "forward patch did not reconstruct exact tree")
    return len(manifest_rows)


def test_totals(path):
    text = Path(path).read_text(errors="replace")
    found = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                       text, re.M)
    need(found and all(state == "ok" and failed == "0" for state, _, failed, _ in found),
         f"test log has a failure or no result: {path}")
    return {"passed":sum(int(passed) for _, passed, _, _ in found),
            "ignored":sum(int(ignored) for _, _, _, ignored in found), "sha256":sha(path)}


def verify_build(root, pins):
    build = root / "build"
    need((build / "BUILD-COMPLETE").read_text().splitlines()
         == [pins["source"]["tree"], pins["source"]["manifest_sha256"]],
         "build marker differs from exact source")
    need((build / "source-before.log").read_bytes() == (build / "source-after.log").read_bytes(),
         "source changed during build")
    need(sha(build / "stock.sha256") == pins["build"]["stock_manifest_sha256"],
         "stock build manifest digest differs")
    stock = rows(build / "stock.sha256")
    need(len(stock) == pins["build"]["stock_files"]
         and all(name.startswith("stock/") for name in stock), "stock manifest differs")
    need(sha(build / "gpu.sha256") == pins["build"]["gpu_manifest_sha256"],
         "Metal manifest digest differs")
    gpu = inventory(build / "gpu", build / "gpu.sha256", pins["build"]["gpu_manifest_sha256"])
    gpu_results = {}
    for item in pins["build"]["metal_logs"]:
        path = build / "gpu" / item["name"]
        need(sha(path) == item["sha256"] == gpu[item["name"]], f"Metal log changed: {item['name']}")
        result = test_totals(path)
        need(result["passed"] > 0 and result["ignored"] == 0
             and "Metal" in path.read_text(errors="replace"),
             f"Metal test did not run as recorded: {item['name']}")
        gpu_results[item["name"]] = result
    check = test_totals(build / "logs/check.log")
    for item in pins["build"]["logs"]:
        need(sha(build / "logs" / item["name"]) == item["sha256"],
             f"build log changed: {item['name']}")
    need(not (build / "stock").exists(), "compiled Browser binaries must not be in the package")
    return {"workspace_check":check,"metal":gpu_results,
            "stock_files":len(stock),"gpu_files":len(gpu),
            "build_logs":pins["build"]["logs"]}


def verify_native(root, pins):
    config = root / "native/config.json"
    need(sha(config) == pins["native"]["config_sha256"], "native config digest differs")
    cfg = data(config)
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"], cfg["binary_sha256"])
         == (pins["source"]["commit"], pins["source"]["tree"],
             pins["source"]["files"], pins["native"]["binary_sha256"]),
         "native config does not bind the packaged source/build")
    native_manifest = root / "build/native/SHA256SUMS"
    need(sha(native_manifest) == pins["build"]["native_manifest_sha256"]
         == cfg["binary_sha256"], "native binary manifest digest differs")
    native_rows = rows(native_manifest)
    need(set(native_rows) == {"surface-devtools", "surface-material-gallery"},
         "native binary manifest inventory differs")
    tool_dir = root / "native/tools"
    sys.path.insert(0, str(tool_dir))
    runner = runpy.run_path(str(tool_dir / "tab_page_swipe_native.py"))
    report = data(root / "native/run/report.json")
    need(report["config_sha256"] == sha(config)
         and report["source_commit"] == pins["source"]["commit"]
         and report["source_tree"] == pins["source"]["tree"]
         and report["source_files"] == pins["source"]["files"]
         and report["binary_sha256"] == pins["native"]["binary_sha256"]
         and report["transports"] == list(runner["TRANSPORTS"])
         and report["native_gesture_support"] is False,
         "native run source or transport identity differs")
    archive = root / "native/run"
    index = archive / "SHA256SUMS"
    need(sha(index) == pins["native"]["archive_sha256"], "native evidence manifest digest differs")
    members = inventory(archive, index, pins["native"]["archive_sha256"])
    profiles_spec = runner["PROFILES"]
    need(set(report["runs"]) == {"1", "2"}, "native evidence needs two repeats")
    expected_files = {"report.json"}
    pids = set()
    screenshots = 0
    for repeat, profiles in report["runs"].items():
        need(set(profiles) == set(profiles_spec), "native profile inventory differs")
        for profile, run in profiles.items():
            need(run["reaped"] and run["pid"] not in pids,
                 "native process exit or PID receipt differs")
            pids.add(run["pid"])
            need(len(run["window_samples"]) == 4
                 and all(value == 0 for value in run["window_samples"].values()),
                 "native visible-window samples differ")
            captures = run["captures"]
            phase_names = {
                f"{profile}-initial", f"{profile}-primary-selected",
                f"{profile}-secondary-selected",
            }
            need(set(captures) == phase_names, "native screenshot phases differ")
            width, height = profiles_spec[profile][:2]
            for phase, capture in captures.items():
                shot = capture["screenshot"]
                name = shot["name"]
                need(Path(name).name == name, "native screenshot name is unsafe")
                relative = f"repeat-{repeat}/{name}"
                path = archive / relative
                need(path.is_file() and members.get(relative) == sha(path) == shot["sha256"],
                     f"native screenshot seal differs: {relative}")
                png_width, png_height, scanlines = runner["read_png"](path.read_bytes())
                need((png_width, png_height) == (width, height)
                     == (shot["width"], shot["height"]),
                     f"native screenshot dimensions differ: {relative}")
                probes = capture["panel_pixels"]
                need(len(probes) == 2, "native panel pixel probes are missing")
                for probe in probes:
                    x, y = probe["sample"]
                    need(list(scanlines[y][4*x:4*x+4]) == probe["rgba"],
                         f"native original panel pixel differs: {probe['panel']}")
                expected = {
                    f"{profile}-initial": (
                        ["tabs-demo-overview-panel", "tabs-demo-unread-panel"], True, False),
                    f"{profile}-primary-selected": (
                        ["tabs-demo-activity-panel", "tabs-demo-unread-panel"], False, False),
                    f"{profile}-secondary-selected": (
                        ["tabs-demo-activity-panel", "tabs-demo-all-panel"], False, True),
                }[phase]
                panels, overview_selected, all_selected = expected
                state = capture["state"]
                tabs = state["tabs"]
                need(state["panels"] == panels
                     and tabs["tabs-demo-overview"]["selected"] is overview_selected
                     and tabs["tabs-demo-activity"]["selected"] is not overview_selected
                     and tabs["tabs-demo-all"]["selected"] is all_selected
                     and tabs["tabs-demo-lock"]["disabled"]
                     and tabs["tabs-demo-private"]["disabled"],
                     f"native selection or disabled state differs: {phase}")
                expected_files.add(relative)
                screenshots += 1
    need(set(members) == expected_files, "native archive has missing or extra files")
    result = {
        "runs": len(pids), "profiles": len(profiles_spec),
        "screenshots": screenshots, "visible_windows": 0,
        "transports": list(runner["TRANSPORTS"]),
        "scope": "keyboard tab selection and panel rendering; native pointer or touch swipe is not available",
    }
    need(result == pins["native"]["result"], "native receipt differs on portable readback")
    return result


def verify_browser(root, pins):
    run, artifacts = root / "browser/run", root / "browser/run/artifacts"
    need(sha(root / "browser/config.json") == pins["browser"]["config_sha256"],
         "Browser config digest differs")
    invocation = data(run / "invocation.json")
    after = data(run / "inputs-after.json")
    inputs = invocation["inputs"]
    need(inputs == after and inputs["source_commit"] == pins["source"]["commit"]
         and inputs["source_tree"] == pins["source"]["tree"]
         and inputs["source_sha256"] == pins["source"]["manifest_sha256"],
         "Browser source/build pins changed")
    observation = data(run / "headless-window-observation.json")
    need(observation["stock_exit"] == 0 and observation["problems"] == []
         and observation["visible_owned_windows"] == []
         and observation["remaining_observed_processes"] == [],
         "headless Chrome cleanup evidence differs")
    ledgers = sorted((run / "guard-ledger").glob("*.json"))
    events = sorted(observation["guard_events"], key=lambda event:event["pid"])
    ledger_rows = sorted((data(path) for path in ledgers), key=lambda event:event["pid"])
    need(len(events) == 1 and events[0]["role"] == "chrome-primary"
         and events[0]["allowed"] is True and ledger_rows == events,
         "Chrome guard ledger differs")
    log = (run / "runner.log").read_text(errors="replace")
    steps = re.findall(r"^  \[(M\d+)\]", log, re.M)
    expected = [f"M{i}" for i in range(1, 405) if i != 23]
    need(steps == expected, "stock Browser log does not contain ordered M1–M404 except M23")
    summary = re.findall(r"^case material \.\.\. ok \((\d+) steps, (\d+) checks,", log, re.M)
    need(len(summary) == 1 and int(summary[0][0]) == len(expected), "Browser suite summary differs")
    receipt = data(run / "verified-tab-page-swipe-stock.json")
    need(receipt["material_steps"] == len(expected)
         and receipt == pins["browser"]["result"], "stock Browser receipt differs")
    browser = receipt["browser"]
    browser_tools = root / "browser/tools"
    sys.path.insert(0, str(browser_tools))
    browser_module = runpy.run_path(str(browser_tools / "browser.py"))
    independently_checked = browser_module["verify_run"](
        run, observation, pins["browser"]["source_build_inputs"],
        Path(pins["browser"]["original_run_path"]))
    need(independently_checked == json.loads(json.dumps(receipt)),
         "full stock Browser verifier differs on offline readback")
    need(sha(artifacts / "browser-material-tab-page-swipe.json")
         == pins["browser"]["tab_page_swipe_report_sha256"], "M403–M404 report digest differs")
    tools = root / "browser/tools"
    sys.path.insert(0, str(tools))
    reader = runpy.run_path(str(tools / "verify_tab_page_swipe.py"))
    swipe = reader["verify_tab_page_swipe"](artifacts, browser)
    need(swipe == receipt["tab_page_swipe"],
         "Tab page swipe report or original PNG readback differs")
    return {"material_steps":len(expected),"checks":receipt["checks"],"browser":browser,
            "tab_page_swipe":swipe,"chrome_samples":receipt["chrome_samples"],
            "headless_cleanup":"passed",
            "full_suite_receipt_sha256":sha(run / "verified-tab-page-swipe-stock.json")}


def verify_payload(root):
    root = Path(root).resolve(strict=True)
    pins = data(root / "pins.json")
    source_files = verify_source(root, pins)
    native_tools = root / "native/tools"
    native_manifest = native_tools / "TEMPLATES.sha256"
    need(sha(native_manifest) == pins["tools"]["native_manifest_sha256"],
         "native tool manifest digest differs")
    native_rows = rows(native_manifest)
    for name in ("tab_page_swipe_native.py", "native_runtime.py",
                 "gallery_transport.py", "render_helpers.py", "window_check.py"):
        need(name in native_rows and sha(native_tools / name) == native_rows[name],
             f"native readback tool differs: {name}")
    browser_tools = root / "browser/tools"
    browser_inputs = pins["browser"]["source_build_inputs"]
    for name, key in (("browser.py", "verifier_sha256"),
                      ("evidence_common.py", "common_helper_sha256"),
                      ("observe-focused-original.py", "guard_sha256"),
                      ("verify_snackbar_motion.py", "snackbar_reader_sha256"),
                      ("verify_radio_contrast.py", "radio_reader_sha256"),
                      ("verify_checkbox_contrast.py", "checkbox_reader_sha256"),
                      ("verify_switch_contrast.py", "switch_reader_sha256"),
                      ("verify_switch_drag.py", "switch_drag_reader_sha256"),
                      ("verify_tooltip_motion.py", "tooltip_motion_reader_sha256"),
                      ("verify_badge_motion.py", "badge_motion_reader_sha256"),
                      ("verify_tab_page_swipe.py", "tab_page_swipe_reader_sha256")):
        need(sha(browser_tools / name) == browser_inputs[key],
             f"Browser readback tool differs: {name}")
    build = verify_build(root, pins)
    native = verify_native(root, pins)
    browser = verify_browser(root, pins)
    return {"source_files":source_files,"build":build,"native":native,"browser":browser,
            "compiled_binaries_included":False}


def verify_package(root, seal):
    root = Path(root).resolve(strict=True)
    need(HEX.fullmatch(seal or "") and sha(root / "SHA256SUMS") == seal,
         "package seal differs")
    file_count = len(inventory(root, root / "SHA256SUMS", seal))
    return {"files":file_count,"summary":verify_payload(root)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--seal", required=True)
    args = parser.parse_args()
    print(json.dumps(verify_package(args.root, args.seal), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

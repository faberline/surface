#!/usr/bin/env python3
"""Portable integrity and source/runtime readback for q97 icon-only Tabs evidence."""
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


def rows(path, allow_dot=False, *, require_sorted=True):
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
    need(names and (not require_sorted or names == sorted(names)), f"empty or unsorted manifest: {path}")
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
    with tempfile.TemporaryDirectory(prefix="surface-q97-tab-system-colors-source-", dir="/tmp") as tmp:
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
    archive = root / "native/run"
    index = archive / "SHA256SUMS"
    need(sha(index) == pins["native"]["archive_sha256"], "native evidence manifest digest differs")
    inventory(archive, index, pins["native"]["archive_sha256"])
    tool_dir = root / "native/tools"
    sys.path.insert(0, str(tool_dir))
    runner = runpy.run_path(str(tool_dir / "tabs_native.py"))
    result = runner["verify"](archive, config, sha(config), sha(index), offline_archive=True)
    report = data(archive / "report.json")
    need(report["source_commit"] == pins["source"]["commit"]
         and report["source_tree"] == pins["source"]["tree"]
         and report["source_files"] == pins["source"]["files"]
         and report["binary_sha256"] == pins["native"]["binary_sha256"],
         "native run source or binary identity differs")
    live = pins["native"]["result"]
    need(result["offline_archive"] is True and live["offline_archive"] is False,
         "native receipt verification modes differ")
    mode_fields = {"offline_archive", "external_input_check"}
    need({key: value for key, value in result.items() if key not in mode_fields}
         == {key: value for key, value in live.items() if key not in mode_fields},
         "native receipt differs on portable readback")
    return result


def verify_browser(root, pins):
    run, artifacts = root / "browser/run", root / "browser/run/artifacts"
    need(sha(root / "browser/config.json") == pins["browser"]["config_sha256"],
         "Browser config digest differs")
    invocation = data(run / "invocation.json")
    after = data(run / "inputs-after.json")
    inputs = invocation["inputs"]
    need(inputs == after and inputs == pins["browser"]["source_build_inputs"]
         and inputs["source_commit"] == pins["source"]["commit"]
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
    expected = [f"M{i}" for i in range(1, 413) if i != 23]
    need(steps == expected, "stock Browser log does not contain ordered M1–M412 except M23")
    summary = re.findall(r"^case material \.\.\. ok \((\d+) steps, (\d+) checks,", log, re.M)
    need(len(summary) == 1 and int(summary[0][0]) == len(expected), "Browser suite summary differs")
    receipt = data(run / "verified-icon-only-tabs-stock.json")
    need(receipt["material_steps"] == len(expected)
         and receipt["pins"] == inputs
         and receipt == pins["browser"]["result"], "stock Browser receipt differs")
    browser = receipt["browser"]
    browser_tools = root / "browser/tools"
    sys.path.insert(0, str(browser_tools))
    browser_module = runpy.run_path(str(browser_tools / "browser.py"))
    original_run = Path(pins["browser"]["original_run_path"])
    original_profile = Path(observation["guard_events"][0]["profile"])
    need(original_run.is_absolute() and original_profile.is_absolute()
         and original_profile.is_relative_to(original_run / "tmp"),
         "recorded Chrome profile path is not contained by its run")
    independently_checked = browser_module["verify_run"](
        run, observation, pins["browser"]["source_build_inputs"], original_run)
    need(independently_checked == json.loads(json.dumps(receipt)),
         "full stock Browser verifier differs on offline readback")
    need(sha(artifacts / "browser-material-tab-icon-only.json")
         == pins["browser"]["icon_only_tabs_report_sha256"], "M411–M412 report digest differs")
    reader = runpy.run_path(str(browser_tools / "verify_icon_only_tabs.py"))
    icons = reader["verify_icon_only_tabs"](artifacts, browser)
    need(icons == receipt["icon_only_tabs"], "icon-only Tabs PNG readback differs")
    return {"material_steps": len(expected), "checks": receipt["checks"], "browser": browser,
            "icon_only_tabs": icons, "chrome_samples": receipt["chrome_samples"],
            "headless_cleanup": "passed",
            "full_suite_receipt_sha256": sha(run / "verified-icon-only-tabs-stock.json")}


def verify_payload(root):
    root = Path(root).resolve(strict=True)
    pins = data(root / "pins.json")
    source_files = verify_source(root, pins)
    native_tools = root / "native/tools"
    native_manifest = native_tools / "TEMPLATES.sha256"
    need(sha(native_manifest) == pins["tools"]["native_manifest_sha256"],
         "native tool manifest digest differs")
    native_rows = rows(native_manifest, require_sorted=False)
    needed = {"tabs_native.py", "native_runtime.py", "gallery_transport.py",
              "render_helpers.py", "window_check.py"}
    need(needed <= native_rows.keys(), "native replay helpers are missing")
    for name, recorded in native_rows.items():
        need(sha(native_tools / name) == recorded, f"native readback tool differs: {name}")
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
                      ("verify_tab_page_swipe.py", "tab_page_swipe_reader_sha256"),
                      ("verify_tab_badges.py", "tab_badges_reader_sha256"),
                      ("verify_badge_label.py", "badge_label_reader_sha256"),
                      ("verify_tab_system_colors.py", "tab_system_colors_reader_sha256"),
                      ("verify_hero_carousel.py", "hero_carousel_reader_sha256"),
                      ("verify_icon_only_tabs.py", "icon_only_tabs_reader_sha256")):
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

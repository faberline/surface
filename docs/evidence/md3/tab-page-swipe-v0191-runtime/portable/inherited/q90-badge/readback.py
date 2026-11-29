#!/usr/bin/env python3
"""Portable integrity and source/runtime readback for q92 Badge motion evidence."""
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
    with tempfile.TemporaryDirectory(prefix="surface-q92-badge-source-", dir="/tmp") as tmp:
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
    need(sha(build / "build-q90.sh") == pins["build"]["build_script_sha256"],
         "archived build script digest differs")
    need(sha(build / "stock.sha256") == pins["build"]["stock_manifest_sha256"],
         "stock build manifest digest differs")
    stock = rows(build / "stock.sha256")
    need(len(stock) == pins["build"]["stock_files"]
         and all(name.startswith("stock/") for name in stock), "stock manifest differs")
    native = rows(build / "native/SHA256SUMS")
    need(sha(build / "native/SHA256SUMS") == pins["build"]["native_manifest_sha256"]
         and set(native) == {"surface-material-gallery", "surface-devtools"},
         "native binary manifest receipt differs")
    need(sha(build / "gpu.sha256") == pins["build"]["gpu_manifest_sha256"],
         "Metal manifest digest differs")
    gpu = inventory(build / "gpu", build / "gpu.sha256", pins["build"]["gpu_manifest_sha256"])
    expected_names = {"offscreen.log", "text-selection.log"}
    need({name for name in gpu if name.endswith(".log")} == expected_names,
         "GPU log inventory differs")
    expected_integration = {
        "gpu_offscreen_bottom_corners_are_not_swapped",
        "gpu_offscreen_per_corner_shapes",
        "gpu_offscreen_paints_clips_rounding_text_and_order",
        "gpu_offscreen_capture_reads_rgba_in_both_formats",
        "gpu_offscreen_motion_animates_color_and_corners",
        "opacity_group::gpu_offscreen_opacity_groups_reject_invalid_ranges",
        "gpu_offscreen_scaled_text_keeps_both_clipped_lines",
        "isolated_transform::gpu_offscreen_transform_groups_scale_crop_round_and_composite_in_device_pixels",
        "gpu_offscreen_raster_preserves_crop_clip_alpha_and_draw_order_in_both_formats",
        "list_ripple::gpu_offscreen_list_ripple_keeps_photo_focus_and_clip_in_order",
        "isolated_transform::gpu_offscreen_transform_identity_matches_direct_and_opacity_and_rejects_invalid_groups",
        "text_alignment::gpu_offscreen_text_alignment_uses_each_visual_line",
        "loading_indicator::gpu_offscreen_loading_indicator_paints_each_shape_and_reduced_motion",
        "basic_dialog_motion::gpu_offscreen_basic_dialog_motion_blends_scrim_and_isolated_panel",
        "full_screen_dialog_motion::gpu_offscreen_full_screen_fab_moves_and_clips_real_dialog_pixels",
        "opacity_group::gpu_offscreen_opacity_groups_composite_once_and_preserve_draw_lanes",
    }
    expected_new = {
        "raster::tests::gpu_offscreen_raster_cache_reuses_shared_pixels_and_evicts_by_count_and_bytes",
        "raster::tests::gpu_offscreen_raster_cache_custom_limits_keep_thumbnail_bindings_between_frames",
    }
    expected_selection = {
        "right_aligned_wrapped_selection_agrees_with_shaped_geometry",
        "paired_selection_matches_single_draw_references_at_fractional_clip_edges",
    }
    gpu_results, adapters = {}, set()
    for item in pins["build"]["metal_logs"]:
        name = item["name"]
        need(name in expected_names, f"unexpected Metal receipt: {name}")
        path = build / "gpu" / name
        need(sha(path) == item["sha256"] == gpu[name], f"Metal log changed: {name}")
        text = path.read_text(errors="replace")
        result = test_totals(path)
        summaries = [(int(passed), int(failed), int(ignored)) for _, passed, failed, ignored in
                     re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", text, re.M)]
        found_adapters = set(re.findall(r"AdapterInfo (\{[^\n]*backend: Metal \})", text))
        need(len(found_adapters) == 1 and "Metal" in text,
             f"real Metal adapter receipt is missing: {name}")
        adapters.update(found_adapters)
        if name == "offscreen.log":
            need(summaries == [(16, 0, 0), (2, 0, 0)] and result["passed"] == 18
                 and result["ignored"] == 0,
                 "offscreen log must prove 16 integration and 2 raster-cache tests")
            named_tests = set(re.findall(r"^test (.+?) \.\.\. ok$", text, re.M))
            need(named_tests == expected_integration | expected_new,
                 "offscreen test names differ from the exact 16+2 acceptance set")
        else:
            need(summaries == [(2, 0, 0)] and result["passed"] == 2 and result["ignored"] == 0,
                 "text-selection log must prove both named GPU tests")
            named_tests = set(re.findall(r"^test (.+?) \.\.\. ok$", text, re.M))
            need(named_tests == expected_selection,
                 "text-selection test names differ from the exact two-test acceptance set")
        named_tests = set(re.findall(r"^test (.+?) \.\.\. ok$", text, re.M))
        expected_names_for_log = expected_integration | expected_new if name == "offscreen.log" else expected_selection
        need(named_tests == expected_names_for_log
             and result == {key: value for key, value in item["tests"].items() if key in {"passed", "ignored", "sha256"}}
             and sorted(named_tests) == item["tests"]["test_names"],
             f"Metal test names or totals differ: {name}")
        gpu_results[name] = result
    need(set(gpu_results) == expected_names and len(adapters) == 1
         and len(expected_integration | expected_new | expected_selection) == 20,
         "not all GPU logs used the same actual Metal adapter or exact test set")
    need(next(iter(adapters)) == pins["build"]["metal_adapter"], "recorded Metal adapter differs")
    check = test_totals(build / "logs/check.log")
    need(check == pins["build"]["workspace_check"], "workspace check summary differs")
    for item in pins["build"]["logs"]:
        need(sha(build / "logs" / item["name"]) == item["sha256"],
             f"build log changed: {item['name']}")
    need(not (build / "stock").exists() and not any((build / "native" / name).exists() for name in native),
         "compiled binaries must not be in the package")
    return {"workspace_check":check,"metal":gpu_results,"metal_adapter":next(iter(adapters)),
            "stock_files":len(stock),"gpu_files":len(gpu),"build_logs":pins["build"]["logs"]}


def verify_native(root, pins):
    config = root / "native/config.json"
    need(sha(config) == pins["native"]["config_sha256"], "native config digest differs")
    cfg = data(config)
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"], cfg["binary_sha256"])
         == (pins["source"]["commit"], pins["source"]["tree"],
             pins["source"]["files"], pins["native"]["binary_sha256"]),
         "native config does not bind the packaged source/build")
    tool_dir = root / "native/tools"
    sys.path.insert(0, str(tool_dir))
    runner = runpy.run_path(str(tool_dir / "badge_motion_native.py"))
    result = runner["verify"](root / "native/run", config, sha(config), pins["native"]["archive_sha256"])
    need(result == pins["native"]["result"], "native receipt differs on offline readback")
    report = data(root / "native/run/report.json")
    need(report["source_commit"] == pins["source"]["commit"]
         and report["source_tree"] == pins["source"]["tree"]
         and report["binary_sha256"] == pins["native"]["binary_sha256"],
         "native run source/build identity differs")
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
    receipt = data(run / "verified-badge-motion-stock.json")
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
    need(sha(artifacts / "browser-material-badge-motion.json")
         == pins["browser"]["badge_motion_report_sha256"], "M403–M404 report digest differs")
    tools = root / "browser/tools"
    sys.path.insert(0, str(tools))
    reader = runpy.run_path(str(tools / "verify_badge_motion.py"))
    badges = reader["verify_badge_motion"](artifacts, browser)
    need(badges == receipt["badge_motion"], "Badge motion original PNG and animation readback differs")
    return {"material_steps":len(expected),"checks":receipt["checks"],"browser":browser,
            "badge_motion":badges,"chrome_samples":receipt["chrome_samples"],
            "headless_cleanup":"passed","full_suite_receipt_sha256":sha(run / "verified-badge-motion-stock.json")}


def verify_failed_attempt(root, pins):
    failed = root / "browser/history/r2-failed"
    log = (failed / "runner.log").read_text(errors="replace")
    steps = [int(n) for n in re.findall(r"^  \[M(\d+)\]", log, re.M)]
    need(steps == [i for i in range(1, 352) if i != 23]
         and "Chrome exposes one named textbox: expected 1, got 2" in log
         and "last step: M351" in log,
         "archived first R2 failure history differs")
    observation = data(failed / "headless-window-observation.json")
    need(observation["stock_exit"] == 1 and observation["problems"] == []
         and observation["visible_owned_windows"] == []
         and observation["remaining_observed_processes"] == [],
         "archived first R2 cleanup receipt differs")
    failed_inputs = data(failed / "invocation.json")["inputs"]
    failed_after = data(failed / "inputs-after.json")
    historical_pins = ("2a9cc7d2cf8618572057ed165f867b8d99f8ca55",
                       "9c5650bfcc4f094eab78c1ccdee7bee5beb9fb7c",
                       "ef6b9e24a5a39eabed682687151260b653c0c00df2b14ee48ac6ea662c23bd01", 721)
    need(failed_inputs == failed_after
         and (failed_inputs["source_commit"], failed_inputs["source_tree"],
              failed_inputs["source_sha256"], failed_inputs["source_files"]) == historical_pins,
         "archived M351 attempt does not match its own historical source pins")
    expected = pins["failed_attempt"]
    need(expected["outcome"] == "failed at inherited M351 on the old q90 source; retained as history only"
         and expected["source_commit"] == historical_pins[0]
         and expected["source_tree"] == historical_pins[1]
         and expected["source_manifest_sha256"] == historical_pins[2]
         and expected["source_files"] == historical_pins[3]
         and expected["runner_log_sha256"] == sha(failed / "runner.log")
         and expected["headless_observation_sha256"] == sha(failed / "headless-window-observation.json")
         and expected["invocation_sha256"] == sha(failed / "invocation.json"),
         "archived failure history hashes or pins differ")
    return expected


def verify_payload(root):
    root = Path(root).resolve(strict=True)
    pins = data(root / "pins.json")
    source_files = verify_source(root, pins)
    native_tools = root / "native/tools"
    native_manifest = native_tools / "TEMPLATES.sha256"
    need(sha(native_manifest) == pins["tools"]["native_manifest_sha256"],
         "native tool manifest digest differs")
    native_rows = rows(native_manifest)
    for name in ("badge_motion_native.py", "native_runtime.py",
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
                      ("verify_radio_journey.py", "radio_journey_sha256"),
                      ("verify_checkbox_contrast.py", "checkbox_reader_sha256"),
                      ("verify_checkbox_errors.py", "checkbox_errors_reader_sha256"),
                      ("verify_switch_contrast.py", "switch_contrast_reader_sha256"),
                      ("verify_switch_drag.py", "switch_drag_reader_sha256"),
                      ("verify_tooltip_motion.py", "tooltip_reader_sha256"),
                      ("verify_tab_badges.py", "tab_badges_reader_sha256"),
                      ("verify_badge_motion.py", "badge_motion_reader_sha256")):
        need(sha(browser_tools / name) == browser_inputs[key],
             f"Browser readback tool differs: {name}")
    tool_manifest = browser_tools / "TOOLS.sha256"
    need(sha(tool_manifest) == pins["tools"]["browser_manifest_sha256"],
         "Browser tool manifest digest differs")
    for name, digest in rows(tool_manifest).items():
        need(sha(browser_tools / name) == digest, f"Browser tool manifest entry differs: {name}")
    build = verify_build(root, pins)
    native = verify_native(root, pins)
    browser = verify_browser(root, pins)
    failed = verify_failed_attempt(root, pins)
    return {"source_files":source_files,"build":build,"native":native,"browser":browser,
            "failed_attempt":failed,"compiled_binaries_included":False}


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

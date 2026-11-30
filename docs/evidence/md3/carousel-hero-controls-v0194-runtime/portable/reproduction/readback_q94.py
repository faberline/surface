#!/usr/bin/env python3
"""Offline integrity and semantic readback for a staged q94 evidence package."""
import argparse
import hashlib
import json
import math
import re
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path

HEAD = "d8a1466cb2f06cef326a08dc2ba7a82aa71093dd"
TREE = "4f6a626fc1aea35505bc7988defcc88e39835fbd"
PARENT = "fca0e96622d75d56705136e96a96775e043584eb"
PARENT_TREE = "2afa4f8ced0b907a42ec30f64de8ce35d6199815"
SOURCE_SHA = "18530a9a3a8a2d2ec09280f51288671112239042bac0bc8653a5bb63993bf178"
SOURCE_FILES = 730


def need(ok, message):
    if not ok:
        raise RuntimeError(message)


def sha(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def read_json(path):
    return json.loads(Path(path).read_text())


def parse_manifest(path):
    result, names = {}, []
    for line in Path(path).read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        need(match is not None, f"invalid checksum row in {path}")
        digest, name = match.groups()
        relative = Path(name)
        need(not relative.is_absolute() and ".." not in relative.parts and name not in result,
             f"unsafe or repeated path in {path}: {name}")
        result[name] = digest
        names.append(name)
    need(names == sorted(names) and names, f"empty or unsorted manifest: {path}")
    return result


def verify_manifest(root, manifest):
    root = Path(root).resolve(strict=True)
    entries = parse_manifest(manifest)
    for name, expected in entries.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == expected, f"manifest member differs: {name}")
    return entries


def verify_source(root, source):
    bundle = root / "source/source.bundle"
    patch = root / "source/q94-forward.patch"
    need(sha(bundle) == source["bundle_sha256"] and sha(patch) == source["patch_sha256"],
         "source bundle or patch seal differs")
    heads = subprocess.check_output(["git", "bundle", "list-heads", str(bundle)], text=True).splitlines()
    need([line.split() for line in heads] == [[HEAD, "HEAD"]], "bundle head differs")
    with tempfile.TemporaryDirectory(prefix="surface-q94-source-readback-", dir="/tmp") as tmp:
        checkout = Path(tmp) / "surface"
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", str(bundle), str(checkout)], check=True)

        def git(*args):
            return subprocess.check_output(["git", "-C", str(checkout), *args], text=True).strip()

        git("switch", "--quiet", "--detach", HEAD)
        need(git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^", "HEAD^^{tree}").splitlines()
             == [HEAD, TREE, PARENT, PARENT_TREE], "source and base commit pins differ")
        files = verify_manifest(checkout, root / "source/source.sha256")
        need(list(files) == git("ls-files").splitlines() and len(files) == SOURCE_FILES,
             "bundle source inventory differs")
        git("switch", "--quiet", "--detach", PARENT)
        git("apply", "--index", str(patch))
        need(git("write-tree") == TREE, "forward patch does not recreate the exact candidate")


def verify_package(root, expected_seal):
    root = Path(root).resolve(strict=True)
    seal = root / "SHA256SUMS"
    need(sha(seal) == expected_seal, "package SHA256SUMS seal differs")
    entries = verify_manifest(root, seal)
    actual = {path.relative_to(root).as_posix() for path in root.rglob("*")
              if path.is_file() and path != seal}
    need(actual == set(entries), "package has missing or unsealed files")
    pins = read_json(root / "pins.json")
    source = pins["source"]
    need((source["commit"], source["tree"], source["parent"], source["parent_tree"],
          source["manifest_sha256"], source["files"]) ==
         (HEAD, TREE, PARENT, PARENT_TREE, SOURCE_SHA, SOURCE_FILES),
         "package source pins differ")
    need(sha(root / "source/source.sha256") == SOURCE_SHA
         and len(parse_manifest(root / "source/source.sha256")) == SOURCE_FILES,
         "source manifest pin differs")
    verify_source(root, source)

    build = pins["build"]
    need((root / "build/BUILD-COMPLETE").read_text().splitlines() == [TREE, SOURCE_SHA],
         "stock build marker differs")
    need(sha(root / "build/stock.sha256") == build["stock_manifest_sha256"],
         "stock output manifest seal differs")
    stock_entries = parse_manifest(root / "build/stock.sha256")
    need(stock_entries and all(name.startswith("stock/") for name in stock_entries),
         "stock output manifest paths differ")
    need(sha(root / "build/gpu.sha256") == build["gpu_manifest_sha256"],
         "GPU output manifest seal differs")
    need(sha(root / "build/native/SHA256SUMS") == build["native_manifest_sha256"],
         "native binary manifest seal differs")
    for filename, expected in build["logs"].items():
        need(sha(root / "build/logs" / filename) == expected,
             f"build log seal differs: {filename}")
    need((root / "build/logs/source-focused-before.log").read_bytes()
         == (root / "build/logs/source-focused-stage-recheck.log").read_bytes(),
         "focused source-before and stage-time source recheck differ")
    for filename, key in (("check.log", "workspace_check"), ("carousel-tests.log", "focused_check")):
        text = (root / "build/logs" / filename).read_text(errors="replace")
        rows = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", text)
        need(rows and all(status == "ok" and failed == "0" for status, _, failed, _ in rows), "stock/focused test results differ")
        need(sum(int(passed) for _, passed, _, _ in rows) == build[key]["passed"] > 0, "test count differs")
        if key == "focused_check":
            need(sum(int(ignored) for _, _, _, ignored in rows) == 0, "focused tests ignored")
    gpu_entries = verify_manifest(root / "build/gpu", root / "build/gpu.sha256")
    gpu_actual = {p.relative_to(root / "build/gpu").as_posix()
                  for p in (root / "build/gpu").rglob("*") if p.is_file() or p.is_symlink()}
    need(gpu_actual == set(gpu_entries), "GPU directory has unsealed files")
    need({"gpu-offscreen.png", "offscreen.log", "gpu-capture.png", "gpu-shapes.png",
          "gpu-motion-midpoint.png", "badge-fade-full.png", "badge-fade-mid.png",
          "badge-fade-clear.png", "text-selection.log"} <= set(gpu_entries)
         and all(Path(name).suffix in {".log", ".png"} for name in gpu_entries),
         "GPU logs or expected original captures are missing")
    metal = verify_gpu_logs(root / "build/gpu")

    browser_result = verify_browser(root / "browser", pins["browser"])
    native_result = verify_native(root / "native", pins["native"])
    need(browser_result == pins["browser"]["verified"], "Browser readback differs from staged receipt")
    need(native_result == pins["native"]["verified"], "native readback differs from staged receipt")
    need((native_result["runs"], native_result["profiles"], native_result["screenshots"]) == (4, 2, 12), "native evidence count differs")
    return {"status": "PASS", "seal_sha256": expected_seal, "files": len(entries),
            "source": source, "GPU": metal,
            "browser": {"steps": browser_result["material_steps"],
                        "checks": browser_result["checks"]},
            "native": native_result}


def verify_gpu_logs(folder):
    # q91's 18 inherited named tests plus q94's Badge mid-fade test.
    expected_offscreen = {
        "gpu_offscreen_bottom_corners_are_not_swapped", "gpu_offscreen_per_corner_shapes",
        "gpu_offscreen_capture_reads_rgba_in_both_formats",
        "gpu_offscreen_paints_clips_rounding_text_and_order",
        "gpu_offscreen_motion_animates_color_and_corners",
        "gpu_offscreen_scaled_text_keeps_both_clipped_lines",
        "opacity_group::gpu_offscreen_opacity_groups_reject_invalid_ranges",
        "isolated_transform::gpu_offscreen_transform_groups_scale_crop_round_and_composite_in_device_pixels",
        "gpu_offscreen_raster_preserves_crop_clip_alpha_and_draw_order_in_both_formats",
        "list_ripple::gpu_offscreen_list_ripple_keeps_photo_focus_and_clip_in_order",
        "text_alignment::gpu_offscreen_text_alignment_uses_each_visual_line",
        "isolated_transform::gpu_offscreen_transform_identity_matches_direct_and_opacity_and_rejects_invalid_groups",
        "loading_indicator::gpu_offscreen_loading_indicator_paints_each_shape_and_reduced_motion",
        "basic_dialog_motion::gpu_offscreen_basic_dialog_motion_blends_scrim_and_isolated_panel",
        "full_screen_dialog_motion::gpu_offscreen_full_screen_fab_moves_and_clips_real_dialog_pixels",
        "opacity_group::gpu_offscreen_opacity_groups_composite_once_and_preserve_draw_lanes",
        "raster::tests::gpu_offscreen_raster_cache_reuses_shared_pixels_and_evicts_by_count_and_bytes",
        "raster::tests::gpu_offscreen_raster_cache_custom_limits_keep_thumbnail_bindings_between_frames",
        "badge_midfade::gpu_offscreen_badge_paints_intermediate_fade_and_keeps_owner_focus",
    }
    expected_selection = {
        "right_aligned_wrapped_selection_agrees_with_shaped_geometry",
        "paired_selection_matches_single_draw_references_at_fractional_clip_edges",
    }
    observed = {}
    for filename, expected in (("offscreen.log", expected_offscreen),
                               ("text-selection.log", expected_selection)):
        text = (folder / filename).read_text(errors="replace")
        # Diagnostics can be interleaved into libtest lines, so match the exact
        # completion row without requiring it to begin at column zero.
        names = re.findall(r"test ([A-Za-z0-9_:]+) \.\.\. ok\b", text, re.M)
        need(len(names) == len(expected) and set(names) == expected,
             f"{filename}: named test rows differ: {names}")
        summaries = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", text)
        need(sum(int(passed) for passed, _ in summaries) == len(expected),
             f"{filename}: summary does not match named successes")
        adapters = re.findall(r"AdapterInfo \{[^\n]*backend: Metal \}", text)
        unique = set(adapters)
        need(unique, f"{filename}: no real Metal adapter is named")
        names_of_adapter = set(re.findall(r'name: "([^"]+)"', "\n".join(unique)))
        need(len(names_of_adapter) == 1, f"{filename}: adapter identity is not unique")
        observed[filename] = {"tests": sorted(names), "adapter": next(iter(names_of_adapter)),
                              "summary_passed": len(expected)}
    return observed


def verify_tools(folder, expected):
    tools = folder / "tools"
    seal = tools / "TOOLS.sha256"
    need(sha(seal) == expected, f"tool checksum differs: {folder}")
    entries = verify_manifest(tools, seal)
    actual = {p.relative_to(tools).as_posix() for p in tools.rglob("*")
              if p.is_file() and p != seal}
    need(actual == set(entries), f"tool inventory differs: {folder}")


def verify_browser(folder, receipt):
    tools = folder / "tools"
    verify_tools(folder, receipt["tools_sha256"])
    sys.path.insert(0, str(tools))
    try:
        module = runpy.run_path(str(tools / "browser.py"))
        out = folder / "run"
        invocation = read_json(out / "invocation.json")
        argv = invocation["argv"]
        artifact_arg = argv.index("--artifacts")
        original_out = Path(argv[artifact_arg + 1]).resolve().parent
        window = read_json(out / "headless-window-observation.json")
        saved = read_json(out / "verified-hero-carousel-stock.json")
        pins = saved["pins"]
        need(sha(folder / "config.json") == pins["config_sha256"] == receipt["config_sha256"]
             and (pins["source_commit"], pins["source_tree"], pins["source_files"], pins["source_sha256"])
             == (HEAD, TREE, SOURCE_FILES, SOURCE_SHA)
             and invocation["inputs"] == pins and read_json(out / "inputs-after.json") == pins,
             "Browser source and capture input pins differ")
        result = json.loads(json.dumps(module["verify_run"](out, window, pins, original_out)))
        need(read_json(out / "artifacts/browser-material-tab-system-colors.json").get("compact_errors") == [], "compact page error evidence missing")
        need(result["material_steps"] == 411 and result["tab_system_colors"]["report_sha256"] and result["hero_carousel"]["report_sha256"], "q94 Hero or forced-color proof missing")
        need(result == saved, "Browser verifier receipt differs from fresh offline readback")
        guard = window["guard_events"]
        need(len(guard) == 1 and guard[0]["role"] == "chrome-primary"
             and guard[0]["allowed"] is True
             and guard[0]["argv"].count("--headless=new") == 1,
             "Browser launch was not recorded as one guarded headless Chrome")
        return result
    finally:
        sys.path.pop(0)


def verify_native(folder, receipt):
    tools = folder / "tools"
    verify_tools(folder, receipt["tools_sha256"])
    sys.path.insert(0, str(tools))
    try:
        module = runpy.run_path(str(tools / "hero_carousel_native.py"))
        config = folder / "config.json"
        run = folder / "run"
        values = read_json(config)
        need(sha(config) == receipt["config_sha256"]
             and (values["source_commit"], values["source_tree"], values["source_files"])
             == (HEAD, TREE, SOURCE_FILES), "native source and capture input pins differ")
        result = module["verify"](run, config, receipt["config_sha256"], sha(run / "SHA256SUMS"), offline_archive=True)
        live = receipt["verified"]
        stable = lambda item: {k: v for k, v in item.items() if k not in {"offline_archive", "external_input_check"}}
        need(stable(result) == stable(live), "offline native Hero readback differs")
        return live
    finally:
        sys.path.pop(0)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--seal-sha256", required=True)
    args = parser.parse_args()
    print(json.dumps(verify_package(args.root, args.seal_sha256), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

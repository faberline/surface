#!/usr/bin/env python3
"""Pin, run, and independently read back stock q99 headless Browser evidence."""
import argparse
import json
import math
import os
from pathlib import Path
import re
from runpy import run_path
import shlex
import signal
import subprocess
import sys
from time import monotonic, sleep

from PIL import Image
from evidence_common import data, digest, json_file, path_entries, require, verify_entries
from verify_snackbar_motion import verify_motion
from verify_radio_contrast import verify_radio
from verify_checkbox_contrast import verify_checkbox
from verify_switch_contrast import verify_switch
from verify_switch_drag import verify_drag
from verify_tooltip_motion import verify_tooltip
from verify_tab_badges import verify_tab_badges
from verify_badge_motion import verify_badge_motion
from verify_tab_page_swipe import verify_tab_page_swipe
from verify_tab_system_colors import verify_tab_system_colors
from verify_badge_label import verify_badge_label
from verify_hero_carousel import verify_hero_carousel
from verify_icon_only_tabs import verify_icon_only_tabs
from verify_app_bar_badges import verify_app_bar_badges
from verify_label_fitting import verify_label_fitting
from verify_keyboard_feedback import verify_keyboard_feedback
from verify_typography import verify_typography
from verify_tab_divider import verify_tab_divider

ROOT = Path(__file__).resolve().parent
GUARD = ROOT / "observe-focused-original.py"
GUARD_SHA = "ae8dab806e95653212495348ba78ea8e4bb0ac396047da3cd3c967b9f9e3eca7"
COMMON_SHA = "a51f3386c63b0cc8408ed1a1d41cae6788886a83b3baec28a2e735092b3716a5"
UPDATER_ARG = "--disable-updater-scheduler"
DISPLAY_VARS = {"DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"}
OVERRIDES = {"SURFACE_CHROME", "SURFACE_CHROME_ARGS", "CHROME_PATH",
             "SURFACE_BRIDGE_SESSION", "SURFACE_DEVTOOLS_SESSION"}
MATERIAL_STEPS = [str(i) for i in range(1, 422) if i != 23]
Q99_COMMIT = "3361c50016bfb3ee5d520a0dd8f66280f9f3d66a"
Q99_TREE = "8e54430883cffefb856ba46cc4ff5d570f5abe83"
Q99_PARENT = "15f53bb689386eb4eba4a23007c0a9a41cb6fea6"
Q99_SOURCE_SHA = "dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad"
Q99_SOURCE_FILES = 735
Q99_SOURCE = Path(os.environ["Q99_SOURCE"]).resolve()
Q99_BUILD = Path(os.environ["Q99_BUILD"]).resolve()
REPORT = "material-adaptive-navigation-badges.json"
SCREENSHOTS = {
    "light_medium": "material-adaptive-navigation-badges-light-medium-600.png",
    "light_rail": "material-adaptive-navigation-badges-light-rail-840.png",
    "dark_rtl_200": "material-adaptive-navigation-badges-dark-rtl-200-count.png",
    "acknowledged": "material-adaptive-navigation-badges-dark-rtl-200-cleared.png",
}
IDS = ["adaptive-navigation-demo-home", "adaptive-navigation-demo-explore",
       "adaptive-navigation-demo-saved", "adaptive-navigation-demo-updates",
       "adaptive-navigation-demo-settings"]
NAMES = ["首頁", "探索路線", "收藏，有新項目", "最新消息，1,234 則未讀", "設定，有新功能"]
UPDATES = IDS[3]


def source_inventory(root, manifest, expected_sha, expected_count):
    require(digest(manifest) == expected_sha, "source manifest hash differs")
    entries = path_entries(manifest)
    names = list(entries)
    require(names == sorted(names) and len(entries) == expected_count, "source manifest inventory differs")
    verify_entries(root, entries)
    actual = {p.relative_to(root).as_posix() for p in root.rglob("*")
              if (p.is_file() or p.is_symlink()) and ".git" not in p.relative_to(root).parts}
    require(actual == set(entries), "source checkout has unpinned or missing files")
    return entries


def inputs(args):
    require(digest(GUARD) == GUARD_SHA and digest(ROOT / "evidence_common.py") == COMMON_SHA,
            "copied q82 observer or common helper changed")
    require(re.fullmatch(r"[0-9a-f]{64}", args.config_sha256 or "")
            and digest(args.config) == args.config_sha256, "config hash differs")
    config = data(args.config)
    required = {"source", "source_manifest", "source_commit", "source_tree", "source_sha256",
                "source_files", "build_root", "build_manifest", "build_sha256", "build_files",
                "runner", "runner_sha256", "web_root"}
    require(set(config) == required, "unexpected q99 config fields")
    source = Path(config["source"]).resolve(strict=True)
    manifest = Path(config["source_manifest"]).resolve(strict=True)
    require(source.is_relative_to(Path("/tmp").resolve()) and manifest.is_relative_to(Path("/tmp").resolve()),
            "source and manifest must remain under /tmp")
    require(re.fullmatch(r"[0-9a-f]{40}", config["source_commit"])
            and re.fullmatch(r"[0-9a-f]{40}", config["source_tree"])
            and re.fullmatch(r"[0-9a-f]{64}", config["source_sha256"])
            and type(config["source_files"]) is int and config["source_files"] > 0,
            "invalid q99 source pins")
    entries = source_inventory(source, manifest, config["source_sha256"], config["source_files"])
    commit, tree = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"], text=True
    ).splitlines()
    require((commit, tree) == (config["source_commit"], config["source_tree"]),
            "q99 source commit or tree differs")
    require((commit, tree, config["source_sha256"], config["source_files"], source)
            == (Q99_COMMIT, Q99_TREE, Q99_SOURCE_SHA, Q99_SOURCE_FILES, Q99_SOURCE),
            "q99 exact source commit, tree, manifest, count, or path differs")
    status = subprocess.check_output(
        ["git", "-C", str(source), "--no-optional-locks", "status", "--porcelain"], text=True
    )
    require(not status, "q99 source checkout is not clean")
    ancestry = subprocess.check_output(
        ["git", "-C", str(source), "show", "-s", "--format=%P", "HEAD"], text=True).strip()
    require(ancestry == Q99_PARENT, "q99 source parent differs")
    require({"e2e/src/material.rs", "e2e/src/main.rs", "e2e/src/material_radio.rs",
             "e2e/src/material_snackbar.rs", "e2e/src/material_checkbox.rs",
             "e2e/src/material_switch.rs", "e2e/src/material_tooltip.rs",
             "e2e/src/material_tabs.rs", "e2e/src/material_badge_motion.rs",
             "e2e/src/material_badge.rs", "examples/material-gallery/src/badge_demo.rs",
             "crates/surface-material/src/badge.rs", "e2e/src/material_carousel.rs",
             "crates/surface-material/src/carousel.rs",
             "examples/material-gallery/src/carousel_demo.rs"} <= set(entries),
            "q99 Material registry, journey, API, or Gallery files are absent")
    module = (source / "e2e/src/material.rs").read_text()
    main = (source / "e2e/src/main.rs").read_text()
    registry = module.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    registry_labels = re.findall(r'"M(\d+)"', registry)
    expected_numeric = [number for number in range(1, 422) if number != 23]
    expected_labels = [str(number) for number in expected_numeric]
    require(registry_labels == expected_labels
            and [int(number) for number in registry_labels] == expected_numeric
            and len(registry_labels) == len(MATERIAL_STEPS),
            "q99 labeled and numeric Material step registries differ")
    badge_api = (source / "crates/surface-material/src/badge.rs").read_text()
    badge_gallery = (source / "examples/material-gallery/src/badge_demo.rs").read_text()
    require("pub fn localized_label" in badge_api
            and "BadgeContent::localized_label" in badge_gallery
            and '"badge-show-material-label"' in badge_gallery,
            "q99 short-label API or Gallery control is missing")
    snackbar = (source / "e2e/src/material_snackbar.rs").read_text()
    require('["M392", "M393"]' in snackbar
            and "material_snackbar::run_motion" in module,
            "Snackbar motion is not registered in the stock suite")
    radio = (source / "e2e/src/material_radio.rs").read_text()
    require('"M391"' in radio and "material_radio::run_forced_colors" in module,
            "Radio forced colors is not registered in the stock suite")
    checkbox = (source / "e2e/src/material_checkbox.rs").read_text()
    require('"M394"' in checkbox and "material_checkbox::run_forced_colors" in module
            and "browser-material-checkbox-forced.json" in checkbox,
            "Checkbox forced colors is not registered in the stock suite")
    switch = (source / "e2e/src/material_switch.rs").read_text()
    require('"M397"' in switch and "material_switch::run_forced_colors" in module,
            "Switch forced colors is not registered in the stock suite")
    require('"M398"' in switch and "material_switch::run_thumb_drag" in module,
            "Switch drag is not registered in the stock suite")
    tooltip = (source / "e2e/src/material_tooltip.rs").read_text()
    require('["M399", "M400"]' in tooltip and "material_tooltip::run_motion" in module,
            "Tooltip motion is not registered in the stock suite")
    tabs = (source / "e2e/src/material_tabs.rs").read_text()
    require('["M401", "M402"]' in tabs and "material_tabs::run_badges" in module,
            "Tab badges are not registered in the stock suite")
    require('["M405", "M406"]' in tabs and "material_tabs::run_page_swipe" in module,
            "Tab page swipe is not registered in the stock suite")
    short_label = (source / "e2e/src/material_badge.rs").read_text()
    require('["M407", "M408"]' in short_label and "material_badge::run_short_labels" in module,
            "Badge short label is not registered in the stock suite")
    require('["M409", "M410"]' in tabs and "material_tabs::run_system_colors" in module
            and "browser-material-tab-system-colors.json" in tabs,
            "Tab system colors are not registered in the stock suite")
    hero = (source / "e2e/src/material_carousel.rs").read_text()
    hero_gallery = (source / "examples/material-gallery/src/carousel_demo.rs").read_text()
    require('["M411", "M412"]' in hero
            and all(f'"M{step}"' in hero for step in range(73, 78))
            and "material_carousel::run_hero_controls" in module
            and "material_carousel::run(env, chrome, &url).await?" in module
            and "carousel_with_controls" in hero_gallery,
            "Hero Carousel and inherited Carousel checks are not registered in the stock suite")
    icons_gallery = (source / "examples/material-gallery/src/tabs_demo.rs").read_text()
    require('["M413", "M414"]' in tabs and "material_tabs::run_icon_only" in module
            and "TabItem::icon_only(" in icons_gallery,
            "icon-only Tabs are not registered in the stock Gallery suite")
    appbar = (source / "e2e/src/material_badge.rs").read_text()
    appbar_gallery = (source / "examples/material-gallery/src/app_bar_badge_demo.rs").read_text()
    require('["M415", "M416"]' in appbar and "material_badge::run_app_bar_badges" in module
            and "app-bar-badge-demo" in appbar_gallery and "browser-material-app-bar-badges.json" in appbar,
            "App bar badges are not registered in the stock Gallery suite")
    require('["M417", "M418"]' in tabs and "material_tabs::run_label_fitting" in module, "label fitting suite missing")
    require('["M419", "M420"]' in snackbar and "material_snackbar::run_keyboard_feedback" in module, "Snackbar keyboard suite missing")
    typography = (source / "e2e/src/material_typography.rs").read_text()
    require('["M383", "M384"]' in typography and "material_typography::run" in module
            and "material-typography-font-weight.json" in typography, "three-weight typography suite missing")
    require('["M421"]' in tabs and "material_tabs::run_divider" in module
            and "material-tabs-divider.json" in tabs, "Tabs divider suite missing")
    badges = (source / "e2e/src/material_badge_motion.rs").read_text()
    require('["M403", "M404"]' in badges and "material_badge_motion::run" in module,
            "Badge motion is not registered in the stock suite")
    require('"material" => material::STEPS' in main, "stock Material suite does not load its step registry")
    order = [module.index(token) for token in (
        "material_radio::run_forced_colors", "material_snackbar::run_motion",
        "material_checkbox::run_forced_colors", "material_checkbox::run_error_variants",
        "material_switch::run_forced_colors", "material_switch::run_thumb_drag",
        "material_tooltip::run_motion", "material_tabs::run_badges",
        "material_badge_motion::run", "material_tabs::run_page_swipe",
        "material_badge::run_short_labels", "material_tabs::run_system_colors",
        "material_carousel::run_hero_controls", "material_tabs::run_icon_only", "material_badge::run_app_bar_badges", "material_tabs::run_label_fitting", "material_snackbar::run_keyboard_feedback", "material_tabs::run_divider")]
    require(order == sorted(order), "q99 Material journeys are out of order")

    build = Path(config["build_root"]).resolve(strict=True)
    stock = Path(config["build_manifest"]).resolve(strict=True)
    runner = Path(config["runner"]).resolve(strict=True)
    web = Path(config["web_root"]).resolve(strict=True)
    require(build == Q99_BUILD, "build root differs from the q99 stock location")
    require(build.is_relative_to(Path("/tmp").resolve()), "build must stay under /tmp")
    require(stock == (build / "stock.sha256").resolve(strict=True), "wrong stock build manifest")
    require(runner == (build / "stock/debug/surface-e2e").resolve(strict=True),
            "runner is not the exact stock E2E executable")
    require(web == (build / "stock/web/release").resolve(strict=True),
            "wrong Web root")
    require(re.fullmatch(r"[0-9a-f]{64}", config["build_sha256"])
            and re.fullmatch(r"[0-9a-f]{64}", config["runner_sha256"])
            and type(config["build_files"]) is int and config["build_files"] > 0,
            "invalid stock build pins")
    require(digest(stock) == config["build_sha256"], "stock manifest SHA differs")
    build_entries = path_entries(stock)
    require(list(build_entries) == sorted(build_entries) and len(build_entries) == config["build_files"]
            and all(name.startswith("stock/") for name in build_entries),
            "stock manifest paths or count differ")
    verify_entries(build, build_entries)
    actual_stock = {p.relative_to(build).as_posix() for p in (build / "stock").rglob("*")
                    if p.is_file() or p.is_symlink()}
    require(actual_stock == set(build_entries), "stock build inventory differs")
    runner_key = runner.relative_to(build).as_posix()
    require(build_entries.get(runner_key) == config["runner_sha256"]
            and digest(runner) == config["runner_sha256"] and os.access(runner, os.X_OK),
            "stock E2E runner bytes differ")
    require(any(name.startswith("stock/web/release/material-gallery/") for name in build_entries),
            "stock Material Gallery Web files are missing")
    marker = (build / "BUILD-COMPLETE").read_text().splitlines()
    require(marker == [tree, config["source_sha256"]], "build marker does not match exact q99 source")
    return {
        "source_commit": commit, "source_tree": tree, "source_sha256": config["source_sha256"],
        "source_files": len(entries), "config_sha256": args.config_sha256,
        "build_sha256": config["build_sha256"], "build_files": len(build_entries),
        "runner_sha256": config["runner_sha256"], "guard_sha256": GUARD_SHA,
        "common_helper_sha256": COMMON_SHA, "verifier_sha256": digest(Path(__file__).resolve()),
        "snackbar_reader_sha256": digest(ROOT / "verify_snackbar_motion.py"),
        "radio_reader_sha256": digest(ROOT / "verify_radio_contrast.py"),
        "checkbox_reader_sha256": digest(ROOT / "verify_checkbox_contrast.py"),
        "switch_reader_sha256": digest(ROOT / "verify_switch_contrast.py"),
        "switch_drag_reader_sha256": digest(ROOT / "verify_switch_drag.py"),
        "tooltip_motion_reader_sha256": digest(ROOT / "verify_tooltip_motion.py"),
        "tab_badges_reader_sha256": digest(ROOT / "verify_tab_badges.py"),
        "badge_motion_reader_sha256": digest(ROOT / "verify_badge_motion.py"),
        "tab_page_swipe_reader_sha256": digest(ROOT / "verify_tab_page_swipe.py"),
        "badge_label_reader_sha256": digest(ROOT / "verify_badge_label.py"),
        "tab_system_colors_reader_sha256": digest(ROOT / "verify_tab_system_colors.py"),
        "hero_carousel_reader_sha256": digest(ROOT / "verify_hero_carousel.py"),
        "icon_only_tabs_reader_sha256": digest(ROOT / "verify_icon_only_tabs.py"),
        "app_bar_badges_reader_sha256": digest(ROOT / "verify_app_bar_badges.py"),
        "label_fitting_reader_sha256": digest(ROOT / "verify_label_fitting.py"),
        "keyboard_feedback_reader_sha256": digest(ROOT / "verify_keyboard_feedback.py"),
        "typography_reader_sha256": digest(ROOT / "verify_typography.py"),
        "tab_divider_reader_sha256": digest(ROOT / "verify_tab_divider.py"),
        "font_and_divider_reader_helper_sha256": digest(ROOT / "common.py"),
        "config_path": str(args.config.resolve()), "source_path": str(source),
        "build_path": str(build), "web_root": str(web),
    }


def verify_log(log):
    require(re.findall(r"^case (\S+) \.\.\.$", log, re.M) == ["material"],
            "expected one stock Material suite")
    steps = re.findall(r"^  \[M(\d+)\]", log, re.M)
    require(steps == MATERIAL_STEPS, "expected ordered M1-M421, except M23")
    numbers = [int(number) for number in steps]
    require(numbers == [number for number in range(1, 422) if number != 23],
            "raw numeric Material steps differ from M1-M421, except M23")
    rows = re.findall(r"^case material \.\.\. ok \((\d+) steps, (\d+) checks,", log, re.M)
    require(len(rows) == 1 and int(rows[0][0]) == len(MATERIAL_STEPS)
            and int(rows[0][1]) >= len(MATERIAL_STEPS), "Material summary differs")
    checks = int(rows[0][1])
    require(re.findall(r"^e2e result: 1 passed; 0 failed; (\d+) checks;", log, re.M) == [str(checks)],
            "E2E suite result disagrees with Material summary")
    return checks


def rect(value, label):
    require(isinstance(value, list) and len(value) == 4
            and all(type(n) in (int, float) and math.isfinite(n) for n in value),
            f"invalid {label} bounds")
    require(value[2] > 0 and value[3] > 0, f"empty {label} bounds")
    return value


def inside(parent, child, tolerance=0.75):
    return (child[0] >= parent[0] - tolerance and child[1] >= parent[1] - tolerance
            and child[0] + child[2] <= parent[0] + parent[2] + tolerance
            and child[1] + child[3] <= parent[1] + parent[3] + tolerance)


def image_crop(path, canvas, bounds, viewport_width):
    with Image.open(path) as source:
        require(source.format == "PNG", f"not a PNG: {path.name}")
        im = source.convert("RGB")
        im.load()
    scale = im.width / viewport_width
    require(scale > 0, f"invalid screenshot scale: {path.name}")
    x, y, w, h = bounds
    rnd = lambda n: math.floor(n + 0.5)
    box = (rnd((canvas[0] + x) * scale), rnd((canvas[1] + y) * scale),
           rnd((canvas[0] + x + w) * scale), rnd((canvas[1] + y + h) * scale))
    require(0 <= box[0] < box[2] <= im.width and 0 <= box[1] < box[3] <= im.height,
            f"crop escapes screenshot: {path.name}")
    return im.crop(box), im.size, scale


def near_count(counter, rgb, tolerance=8):
    return sum(count for color, count in counter.items()
               if all(abs(color[i] - rgb[i]) <= tolerance for i in range(3)))


def readback_error_pixels(crops, reported, label, expected_rgb):
    values = [near_count(counter, expected_rgb) for counter, _ in crops]
    require(values == reported, f"original PNG does not reproduce Error pixels for {label}")
    return {"error_rgb": expected_rgb, "error_pixels_by_owner": values}


def rgba(value, name):
    require(isinstance(value, list) and len(value) == 4
            and all(type(n) is int and 0 <= n <= 255 for n in value), f"invalid {name} token")
    require(value[3] == 255, f"{name} token is not opaque")
    return value[:3]


def readback_on_error_pixels(crop, expected, label, expected_rgb):
    from collections import Counter
    counter = Counter(crop.getdata())
    observed = near_count(counter, expected_rgb)
    require(observed == expected, f"On Error pixels differ in original screenshot: {label}")
    return {"on_error_rgb": expected_rgb, "on_error_pixels": observed}


def access_rows(value, acknowledged=False):
    require(value["landmark"] == "主要導覽", "wrong navigation landmark")
    items = value["items"]
    require(len(items) == len(IDS), "wrong number of accessible destinations")
    names = list(NAMES)
    if acknowledged:
        names[3] = "最新消息"
    current = IDS[3] if acknowledged else IDS[2]
    observed = {}
    for index, item in enumerate(items):
        require(item["id"] == IDS[index] and item["name"] == names[index]
                and item["disabled"] is (index == 1), f"wrong AX name/ID/disabled state at {IDS[index]}")
        require(item["current"] in (None, "page"), f"invalid aria-current value: {item['current']}")
        require((item["current"] == "page") is (item["id"] == current),
                f"wrong current page for {item['id']}")
        observed[item["id"]] = item["current"]
    return observed


def verify_profile(artifacts, profile, name, width, dark, rtl, scale, acknowledged=False):
    required = {"screenshot", "canvas", "navigation", "rtl", "text_scale", "dark",
                "colors", "owners", "count", "accessibility"}
    require(set(profile) == required, f"unexpected q99 report fields: {name}")
    require(profile["screenshot"] == SCREENSHOTS[name], f"wrong screenshot name: {name}")
    canvas = profile["canvas"]
    require(isinstance(canvas, list) and len(canvas) == 4
            and all(type(n) in (int, float) and math.isfinite(n) for n in canvas)
            and canvas[2:] == [float(width), 720.0], f"wrong viewport in {name}")
    require(profile["rtl"] is rtl and profile["dark"] is dark
            and profile["text_scale"] == scale, f"wrong theme/direction/scale: {name}")
    colors = profile["colors"]
    require(set(colors) == {"error", "on_error"}, f"wrong token palette keys in {name}")
    for token, rgb in colors.items():
        require(isinstance(rgb, list) and len(rgb) == 3
                and all(type(n) is int and 0 <= n <= 255 for n in rgb),
                f"invalid {token} RGB color in {name}")
    nav = rect(profile["navigation"], f"{name} navigation")
    require(inside([0.0, 0.0, canvas[2], canvas[3]], nav), f"navigation escapes viewport: {name}")
    if width == 600:
        require(nav[2] > nav[3], "600 dp layout did not use a horizontal navigation bar")
    else:
        require(nav[3] > nav[2], "840 dp layout did not use a vertical navigation rail")
    owners = profile["owners"]
    require(len(owners) == len(IDS), f"missing owner bounds in {name}")
    values = []
    mapped = {}
    for index, row in enumerate(owners):
        require(set(row) == {"id", "bounds", "error_pixels"}, "unexpected badge owner fields")
        require(row["id"] == IDS[index] and type(row["error_pixels"]) is int
                and row["error_pixels"] >= 0, f"wrong owner report for {IDS[index]}")
        bounds = rect(row["bounds"], f"{IDS[index]} in {name}")
        require(inside(nav, bounds), f"{IDS[index]} escapes navigation bounds")
        expected_active = index in (2, 4) or (index == 3 and not acknowledged)
        if expected_active:
            require(row["error_pixels"] >= 8, f"visible badge missing for {IDS[index]} in {name}")
        else:
            require(row["error_pixels"] == 0, f"hidden badge still paints for {IDS[index]} in {name}")
        values.append(row["error_pixels"])
        mapped[row["id"]] = bounds
    image_path = artifacts / profile["screenshot"]
    crop_list = [image_crop(image_path, canvas, mapped[item_id], width) for item_id in IDS]
    counters = []
    device_size = None
    scale = None
    for cropped, size, actual_scale in crop_list:
        from collections import Counter
        counters.append((Counter(cropped.getdata()), size))
        if device_size is None:
            device_size = size
        require(size == device_size, f"capture dimensions changed within {name}")
        if scale is None:
            scale = actual_scale
        require(abs(actual_scale - scale) < 1e-9, f"owner image scale differs within {name}")
    pixel_result = readback_error_pixels(counters, values, name, colors["error"])
    require(device_size[0] >= math.floor((canvas[0] + canvas[2]) * scale + .5)
            and device_size[1] >= math.floor((canvas[1] + canvas[3]) * scale + .5),
            f"PNG is smaller than its reported viewport: {name}")
    count = profile["count"]
    if acknowledged:
        require(count is None, "cleared count still appears in report")
    else:
        require(set(count) == {"bounds", "on_error_pixels"} and type(count["on_error_pixels"]) is int
                and count["on_error_pixels"] >= 4, f"count text evidence missing in {name}")
        count_bounds = rect(count["bounds"], f"999+ count in {name}")
        require(inside(mapped[UPDATES], count_bounds), f"999+ count escaped Updates owner in {name}")
        count_crop, _, _ = image_crop(image_path, canvas, count_bounds, width)
        require(count_crop.width > 0 and count_crop.height > 0, f"empty count crop in {name}")
        on_error_result = readback_on_error_pixels(count_crop, count["on_error_pixels"], name,
                                                   colors["on_error"])
    if acknowledged:
        on_error_result = None
    ax = access_rows(profile["accessibility"], acknowledged)
    return {"screenshot": image_path.name, "sha256": digest(image_path),
            "device_size": list(device_size), "canvas": canvas, "navigation": nav,
            "badge_pixels": pixel_result, "count_pixels": on_error_result,
            "accessibility_current": ax}


def verify_adaptive_badges(artifacts, base_report=None):
    path = artifacts / REPORT
    report = data(path)
    required = {"browser", "steps", "breakpoints", "launcher_accessibility",
                "light_medium", "light_rail", "dark_rtl_200", "acknowledged",
                "initial_accessibility", "acknowledged_accessibility",
                "selected", "activations", "errors"}
    require(set(report) == required, "q99 report schema differs")
    require(report["steps"] == ["M389", "M390"] and report["breakpoints"] == [599, 600, 839, 840],
            "q99 test IDs or responsive breakpoints differ")
    require(report["errors"] == [] and report["selected"] == UPDATES and report["activations"] == 2,
            "q99 runtime errors, selected page, or activation count differ")
    require(report["launcher_accessibility"] == "自適應導覽徽章", "wrong Gallery launcher accessible name")
    require(re.fullmatch(r"Chrome/\d+(?:\.\d+){3}", report["browser"]), "q99 browser identity differs")
    dark_palette = report["dark_rtl_200"]["colors"]
    require(report["light_medium"]["colors"] == report["light_rail"]["colors"],
            "changing the light layout changed the badge palette")
    require(report["acknowledged"]["colors"] == dark_palette,
            "clearing the count changed the dark badge palette")
    require(report["light_medium"]["colors"] != dark_palette,
            "light and dark badge palettes did not change")
    if base_report is not None:
        require(report["browser"] == base_report["browser"], "q99 report browser differs from base")
        state = base_report["state"]
        require(state["dark"] is True, "base Material capture did not retain the M6 dark theme")
        adaptive = state["adaptive_navigation"]
        palette = adaptive["badge_palette"]
        require(set(palette) == {"error", "on_error"}, "base report badge palette fields differ")
        require({token: rgba(value, token) for token, value in palette.items()} == dark_palette,
                "dark palette differs from the base Material capture")
    initial = access_rows(report["initial_accessibility"])
    final = access_rows(report["acknowledged_accessibility"], acknowledged=True)
    require(report["acknowledged_accessibility"] == report["acknowledged"]["accessibility"],
            "final AX state differs from cleared capture")
    require(report["initial_accessibility"] == report["light_medium"]["accessibility"]
            and report["light_rail"]["accessibility"] == report["initial_accessibility"]
            and report["dark_rtl_200"]["accessibility"] == report["initial_accessibility"],
            "breakpoint/theme change lost stable AX names or selection")
    captures = {
        "light_medium": verify_profile(artifacts, report["light_medium"], "light_medium", 600,
                                        False, False, 1.0),
        "light_rail": verify_profile(artifacts, report["light_rail"], "light_rail", 840,
                                      False, False, 1.0),
        "dark_rtl_200": verify_profile(artifacts, report["dark_rtl_200"], "dark_rtl_200", 840,
                                        True, True, 2.0),
        "acknowledged": verify_profile(artifacts, report["acknowledged"], "acknowledged", 840,
                                       True, True, 2.0, acknowledged=True),
    }
    require(report["dark_rtl_200"]["navigation"] == report["acknowledged"]["navigation"],
            "clearing the count changed rail geometry")
    names = {p.name for p in artifacts.glob("material-adaptive-navigation-badges-*.png")}
    require(names == set(SCREENSHOTS.values()), "missing or unexpected q99 original PNGs")
    return {"report_sha256": digest(path), "capture_readbacks": captures,
            "initial_current": initial, "acknowledged_current": final,
            "dark_palette": dark_palette}


def verify_run(out, window, pins, original_out=None):
    require(window["stock_exit"] == 0 and window["problems"] == []
            and window["visible_owned_windows"] == []
            and window["remaining_observed_processes"] == [],
            "visible-window, exit or process cleanup evidence failed")
    launches = window["guard_events"]
    require(len(launches) == 1 and launches[0]["role"] == "chrome-primary"
            and launches[0]["allowed"] is True, "expected one guarded Chrome launch")
    event = launches[0]
    launched_from = original_out if original_out is not None else out
    require(event["argv"].count("--headless=new") == 1
            and event["argv"].count(UPDATER_ARG) == 1
            and event["profile"] and Path(event["profile"]).resolve().is_relative_to(
                (launched_from / "tmp").resolve()),
            "Chrome was not headless with a private profile")
    chrome = window["launch_observations"]["chrome-primary"]
    require(chrome["samples"] > 0 and len(chrome["pids"]) == 1, "Chrome process was not observed")
    log = (out / "runner.log").read_text()
    checks = verify_log(log)
    artifacts = out / "artifacts"
    base = data(artifacts / "browser-material.json")
    require(base.get("errors") == [] and re.fullmatch(r"Chrome/\d+(?:\.\d+){3}", base.get("browser", "")),
            "base Material report has browser errors")
    for candidate in artifacts.glob("browser-material*.json"):
        payload = data(candidate)
        require(payload.get("errors") in (None, [], [[], []]), f"browser errors in {candidate.name}")
    adaptive = verify_adaptive_badges(artifacts, base)
    snackbar = verify_motion(artifacts, base["browser"])
    radio = verify_radio(artifacts, base["browser"])
    checkbox = verify_checkbox(artifacts, base["browser"])
    switch = verify_switch(artifacts, base["browser"])
    drag = verify_drag(artifacts, base["browser"])
    tooltip = verify_tooltip(artifacts, base["browser"])
    tab_badges = verify_tab_badges(artifacts, base["browser"])
    badge_motion = verify_badge_motion(artifacts, base["browser"])
    tab_page_swipe = verify_tab_page_swipe(artifacts, base["browser"])
    badge_label = verify_badge_label(artifacts, base["browser"])
    tab_system_colors = verify_tab_system_colors(artifacts, base["browser"])
    hero_carousel = verify_hero_carousel(artifacts, base["browser"])
    icon_only_tabs = verify_icon_only_tabs(artifacts, base["browser"])
    app_bar_badges = verify_app_bar_badges(artifacts, base["browser"])
    label_fitting = verify_label_fitting(artifacts, base["browser"])
    keyboard_feedback = verify_keyboard_feedback(artifacts, base["browser"])
    typography = verify_typography(artifacts, base["browser"])
    tab_divider = verify_tab_divider(artifacts, base["browser"])
    return {"material_steps": len(MATERIAL_STEPS), "checks": checks, "browser": base["browser"],
            "adaptive_badges": adaptive, "snackbar_motion": snackbar, "radio_contrast": radio,
            "checkbox_contrast": checkbox, "switch_contrast": switch, "switch_drag": drag, "tooltip_motion": tooltip, "tab_badges": tab_badges, "badge_motion": badge_motion, "tab_page_swipe": tab_page_swipe, "badge_label": badge_label, "tab_system_colors": tab_system_colors,
            "hero_carousel": hero_carousel, "icon_only_tabs": icon_only_tabs, "app_bar_badges": app_bar_badges, "label_fitting": label_fitting, "keyboard_feedback": keyboard_feedback, "chrome_samples": chrome["samples"],
            "typography": typography, "tab_divider": tab_divider,
            "headless_and_window_checks": "passed", "pins": pins}


def observe(args, out, pins):
    guard_code = run_path(str(GUARD))
    chrome = (args.chrome or guard_code["CHROME"]).resolve(strict=True)
    require(sys.platform == "darwin" and os.access(chrome, os.X_OK), "requires the reviewed macOS Chrome executable")
    out.mkdir(mode=0o700)
    for name in ("guards", "guard-ledger", "tmp", "artifacts"):
        (out / name).mkdir(mode=0o700)
    guard = out / "guards/chrome"
    prefix = [sys.executable, "-B", str(GUARD), "__guard", "chrome", str(chrome)]
    guard.write_text("#!/bin/sh\nexec " + shlex.join(prefix) + ' "$@"\n')
    guard.chmod(0o700)
    runner = Path(pins["build_path"]) / "stock/debug/surface-e2e"
    command = [str(runner), "--chrome", str(guard), "--chrome-arg", UPDATER_ARG,
               "--web-root", pins["web_root"], "--artifacts", str(out / "artifacts"), "material"]
    environment = {name: value for name, value in os.environ.items()
                   if name not in DISPLAY_VARS | OVERRIDES | {guard_code["JET_MARKER"]}
                   and not (name.startswith("SURFACE_") and name.endswith("_FOCUSED"))}
    environment.update({"TMPDIR": str(out / "tmp"), guard_code["PRIVATE_ROOT"]: str(out)})
    json_file(out / "invocation.json", {"argv": command, "inputs": pins})
    windows = guard_code["WindowOwners"]()
    with (out / "runner.log").open("xb") as log:
        leader = subprocess.Popen(command, cwd=out, env=environment, start_new_session=True,
                                  stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
        observer = guard_code["Observer"](out, windows, Path("/usr/bin/false"), chrome, leader.pid)
        deadline = monotonic() + args.timeout
        problems, owned = [], {}
        try:
            while leader.poll() is None:
                owned = observer.sample()
                if observer.visible or any(not event["allowed"] for event in observer.guards.values()):
                    problems.append("visible window or rejected Chrome guard")
                    break
                if monotonic() >= deadline:
                    problems.append("stock Browser timed out")
                    break
                sleep(0.05)
            if problems:
                guard_code["terminate_owned"](leader, owned)
            owned = observer.sample()
            cleanup = monotonic() + 8
            while owned and monotonic() < cleanup:
                sleep(0.1)
                owned = observer.sample()
            if owned:
                problems.append("owned process survived cleanup window")
        finally:
            if leader.poll() is None or owned:
                guard_code["terminate_owned"](leader, owned)
            try:
                exit_status = leader.wait(timeout=8)
            except subprocess.TimeoutExpired:
                leader.kill()
                exit_status = leader.wait(timeout=5)
                problems.append("runner required forceful cleanup")
            receipt = observer.report(exit_status, observer.sample(), problems)
            json_file(out / "headless-window-observation.json", receipt)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--config", type=Path, required=True)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--chrome", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--timeout", type=int, default=1800)
    modes = parser.add_mutually_exclusive_group(required=True)
    modes.add_argument("--check-inputs", action="store_true")
    modes.add_argument("--run", action="store_true")
    modes.add_argument("--verify", action="store_true")
    args = parser.parse_args()
    pins = inputs(args)
    if args.check_inputs:
        print("PASS q99 source, stock build and guard pins; no application started")
        return
    require(args.out is not None, "provide a fresh output directory")
    out = args.out.resolve()
    require(out.is_relative_to(Path("/tmp").resolve()) and out != Path("/tmp").resolve(),
            "run output must stay under /tmp")
    if args.verify:
        require(data(out / "invocation.json")["inputs"] == pins
                and data(out / "inputs-after.json") == pins, "run inputs differ from config")
        result = verify_run(out, data(out / "headless-window-observation.json"), pins)
        require(data(out / "verified-q99-browser.json") == json.loads(json.dumps(result)),
                "saved q99 receipt differs from independent readback")
    else:
        window = observe(args, out, pins)
        require(inputs(args) == pins, "source or stock build changed during Browser run")
        json_file(out / "inputs-after.json", pins)
        result = verify_run(out, window, pins)
        json_file(out / "verified-q99-browser.json", result)
    print(json.dumps({"status": "PASS", "steps": result["material_steps"], "checks": result["checks"],
                      "run": str(out)}, indent=2))


if __name__ == "__main__":
    main()


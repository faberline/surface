#!/usr/bin/env python3
"""Read-only collection and offline readback for one reviewed q81 CI attempt."""

import argparse
import hashlib
import json
import math
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
from datetime import datetime
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parent
REPO = "faberline/surface"
Q81_TREE = "7003aaa98b356de153c57cdcfc195cc0f7ef476d"
Q81_SOURCE_FILES = 714
Q81_SOURCE_MANIFEST = "dfc49a42c1aebd7e1aed300fdf1495857fbd42eded398426d0f894a17a1d951c"
Q81_BRANCH = "codex/md3-flexible-navigation-badges-v0181"
Q81_HEAD = "4203ba1ec681eff3f0a56e87aee47b2596584157"
Q81_BASE = "15fe1b69f9e09de612f47a95fb5a5a61bbf55337"
Q81_PR_CHECKOUT = "8dfadae34375f2f702dfe5aed2e5bca99182f6a8"
MATERIAL_STEPS = [n for n in range(1, 387) if n != 23]
SUITES = (
    "smoke", "ime", "material", "bridge-native", "bridge-native-compact",
    "bridge-web", "devtools-native", "devtools-headless",
)
REQUIRED = {
    "build-and-behavior": (
        "Run actions/checkout@v4", "Run cargo xtask provenance",
        "Run cargo fmt --all --check",
        "Run cargo clippy --locked --workspace --all-targets --all-features -- -D warnings",
        "Run cargo test --locked --workspace --all-features",
        "Run cargo check --locked --target wasm32-unknown-unknown -p surface-showcase -p surface-material-gallery --all-features --lib",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --all-features --lib --test consumer_contract",
        "Run cargo check --locked --target wasm32-unknown-unknown -p ui-runtime --no-default-features --lib --test consumer_contract",
    ),
    "browser-e2e": ("Run actions/checkout@v4", "Run surface-e2e", "Run actions/upload-artifact@v4"),
}
REPORTS = (
    "browser-material-command-menu.json",
    "browser-material-vertical-menu.json",
    "browser-material-choice-menu.json",
    "browser-material-command-menu-submenus.json",
    "browser-material-choice-menu-forced.json",
)
IMAGES = (
    "material-command-menu-wide.png", "material-command-menu-compact.png",
    "material-command-menu-compact-footer.png", "material-vertical-menu-standard.png",
    "material-vertical-menu-vibrant.png", "material-vertical-menu-dark-rtl.png",
    "material-choice-menu-standard.png", "material-choice-menu-vibrant.png",
    "material-choice-menu-compact-dark-rtl.png",
    "material-command-menu-submenu.png", "material-command-menu-submenu-dark-rtl.png",
    "material-choice-menu-forced-standard.png", "material-choice-menu-forced-vibrant.png",
)
DIVIDER_REPORT = "browser-material-divider-composition.json"
DIVIDER_IMAGES = tuple(
    f"material-divider-composition-{profile}-{scene}.png"
    for profile in ("wide-light", "compact-dark-rtl-200")
    for scene in ("before", "forced", "after", "sheet")
)
TYPOGRAPHY_REPORT = "material-typography-font-weight.json"
TYPOGRAPHY_IMAGES = (
    "material-typography-font-weight-wide-light.png",
    "material-typography-font-weight-compact-dark.png",
)
BADGE_REPORT = "browser-material-flexible-navigation-badges.json"
BADGE_IMAGES = (
    "material-flexible-navigation-badges-wide-light-600.png",
    "material-flexible-navigation-badges-compact-dark-rtl-200.png",
    "material-flexible-navigation-badges-acknowledged.png",
)
SELECTED = REPORTS + IMAGES + (DIVIDER_REPORT,) + DIVIDER_IMAGES + ("browser-material.json", TYPOGRAPHY_REPORT) + TYPOGRAPHY_IMAGES + (BADGE_REPORT,) + BADGE_IMAGES


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_json(path):
    return json.loads(path.read_text())


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True, ensure_ascii=False) + "\n")


def gh(path):
    return json.loads(subprocess.check_output(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"]))


def get(path, out):
    with out.open("xb") as stream:
        subprocess.run(["/opt/homebrew/bin/gh", "api", "--method", "GET", f"repos/{REPO}/{path}"], stdout=stream, check=True)


def load_config(path, expected_sha):
    need(re.fullmatch(r"[0-9a-f]{64}", expected_sha or "") and sha(path) == expected_sha, "reviewed config SHA differs")
    c = read_json(path)
    expected = {
        "pr_number", "branch", "event", "run_id", "run_attempt", "build_job_id",
        "browser_job_id", "head", "base", "checkout", "head_tree", "source_tree",
        "source_files", "source_manifest_sha256",
    }
    need(set(c) == expected, "config fields differ")
    need(c["pr_number"] == 257 and c["event"] in ("pull_request", "push"), "wrong PR or event")
    need(c["head_tree"] == Q81_TREE and c["source_tree"] == Q81_TREE, "q81 source tree differs")
    need(c["source_files"] == Q81_SOURCE_FILES and c["source_manifest_sha256"] == Q81_SOURCE_MANIFEST, "q81 source manifest differs")
    need(c["branch"] == Q81_BRANCH and c["run_attempt"] == 1, "q81 branch or attempt differs")
    need(c["base"] == Q81_BASE and c["head"] == Q81_HEAD, "q81 lineage differs")
    expected = (46201360828, 141154053551, 141154053262, c["head"]) if c["event"] == "push" else (
        46201366821, 141154072924, 141154072703, Q81_PR_CHECKOUT
    )
    need((c["run_id"], c["build_job_id"], c["browser_job_id"], c["checkout"]) == expected,
         "q80 first run jobs or checkout differ")
    for key in ("head", "base", "checkout"):
        need(re.fullmatch(r"[0-9a-f]{40}", c[key] or ""), f"invalid {key} SHA")
    for key in ("pr_number", "run_id", "run_attempt", "build_job_id", "browser_job_id", "source_files"):
        need(type(c[key]) is int and c[key] > 0, f"invalid {key}")
    need(c["run_attempt"] > 0 and isinstance(c["branch"], str) and c["branch"], "invalid run attempt or branch")
    return c


def check_metadata(c, pr, commit, run, jobs, artifact):
    need(pr["number"] == c["pr_number"] and pr["head"]["sha"] == c["head"] and pr["head"]["ref"] == c["branch"] and pr["base"]["sha"] == c["base"] and pr["base"]["ref"] == "main" and pr["head"]["repo"]["full_name"] == pr["base"]["repo"]["full_name"] == REPO, "PR source differs")
    need(commit["sha"] == c["checkout"] and commit["tree"]["sha"] == Q81_TREE, "synthetic checkout differs")
    parents = [c["base"], c["head"]] if c["event"] == "pull_request" else [c["base"]]
    need([parent["sha"] for parent in commit["parents"]] == parents, "checkout parent lineage differs")
    need((run["id"], run["run_attempt"], run["head_sha"], run["event"], run["head_branch"], run["path"], run["status"], run["conclusion"]) == (c["run_id"], c["run_attempt"], c["head"], c["event"], c["branch"], ".github/workflows/ci.yml", "completed", "success"), "run differs or not green")
    if c["event"] == "pull_request":
        need([(p["number"], p["head"]["sha"], p["base"]["sha"]) for p in run["pull_requests"]] == [(c["pr_number"], c["head"], c["base"])], "PR run linkage differs")
    entries = {job["name"]: job for job in jobs["jobs"]}
    need(len(entries) == len(jobs["jobs"]) == 2 and set(entries) == set(REQUIRED), "job inventory differs")
    for name, key in (("build-and-behavior", "build_job_id"), ("browser-e2e", "browser_job_id")):
        job = entries[name]
        steps = {step["name"]: step for step in job["steps"]}
        need((job["id"], job["run_id"], job["run_attempt"], job["head_sha"], job["status"], job["conclusion"]) == (c[key], c["run_id"], c["run_attempt"], c["head"], "completed", "success"), f"{name} job differs")
        need(all(name in steps and steps[name]["status"] == "completed" and steps[name]["conclusion"] == "success" for name in REQUIRED[name]), f"{name} required step differs")
    need(artifact["name"] == "surface-e2e-artifacts" and not artifact["expired"] and artifact["workflow_run"]["id"] == c["run_id"] and artifact["workflow_run"]["head_sha"] == c["head"] and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact["digest"]) and artifact["size_in_bytes"] > 0, "artifact receipt differs")
    created = datetime.fromisoformat(artifact["created_at"])
    browser_job = entries["browser-e2e"]
    need(datetime.fromisoformat(browser_job["started_at"]) <= created <= datetime.fromisoformat(browser_job["completed_at"]), "artifact time differs")


def check_logs(c, build_log, browser_log):
    for log in (build_log, browser_log):
        need(re.findall(r"git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})", log) == [c["checkout"]], "checkout log differs")
    tests = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", build_log)
    need("provenance:" in build_log and tests and all(status == "ok" and failed == "0" for status, _, failed, _ in tests), "Rust results differ")
    starts = re.findall(r"^.*?Z case ([\w-]+) \.\.\.\s*$", browser_log, re.M)
    passed = re.findall(r"^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,", browser_log, re.M)
    need(starts == [row[0] for row in passed] == list(SUITES), "suite order differs")
    cases = {name: [int(steps), int(checks)] for name, steps, checks in passed}
    checks = sum(row[1] for row in cases.values())
    seen_steps = [int(value) for value in re.findall(r"\[M(\d+)\]", browser_log)]
    need(cases["material"][0] == len(MATERIAL_STEPS) and seen_steps == MATERIAL_STEPS, "M1–M386 step inventory/order differs")
    need([int(value) for value in re.findall(r"\[I(\d+)\]", browser_log)] == list(range(1, 21)), "ordered IME evidence differs")
    totals = re.findall(r"e2e result: (\d+) passed; (\d+) failed; (\d+) checks", browser_log)
    need(totals == [("8", "0", str(checks))] and "xvfb-run -a" in browser_log and "--use-webgpu-adapter=swiftshader" in browser_log, "Browser summary or headless/WebGPU mode differs")
    versions = set(re.findall(r"\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b", browser_log))
    need(len(versions) == 1, "Chrome identity differs")
    return {"rust_passed": sum(int(passed_count) for _, passed_count, _, _ in tests), "rust_ignored": sum(int(ignored) for _, _, _, ignored in tests), "cases": cases, "checks": checks, "browser": next(iter(versions))}


def verify_choice_images(folder, logs):
    from PIL import Image
    choice = read_json(folder / "browser-material-choice-menu.json")
    command = read_json(folder / "browser-material-command-menu.json")
    vertical = read_json(folder / "browser-material-vertical-menu.json")
    submenus = read_json(folder / "browser-material-command-menu-submenus.json")
    for report in (choice, command, vertical):
        need(report["browser"] == logs["browser"] and report["errors"] == [] and "failure" not in report, "typed report or page errors differ")
        need(report["adapter"] == {"isFallbackAdapter": True, "vendor": "google", "architecture": "swiftshader"}, "CI WebGPU adapter differs")
    need(submenus["browser"] == logs["browser"] and submenus["errors"] == [] and "failure" not in submenus, "submenu report or page errors differ")
    expected_initial = {
        "open": True,
        "sort": "menu-demo-choice-recent",
        "density": "menu-demo-choice-comfortable",
        "checked": ["menu-demo-choice-kind", "menu-demo-choice-locked"],
        "changes": 0,
        "focus": "menu-demo-choice-owner",
    }
    need(choice["standard"]["disabled_mouse"] == choice["standard"]["disabled"] == expected_initial, "M373 disabled pointer must preserve menu, focus, and choices")
    need(choice["vibrant"]["keyboard"]["changes"] == 3 and choice["vibrant"]["keyboard"]["checked"] == ["menu-demo-choice-kind", "menu-demo-choice-locked", "menu-demo-choice-size"], "M374 keyboard selection differs")
    need(choice["vibrant"]["mouse"]["changes"] == 4 and choice["vibrant"]["cancelled"]["changes"] == 4 and choice["vibrant"]["tapped"]["changes"] == 5 and choice["vibrant"]["tabbed"]["focus"] == "menu-demo-list", "M374 pointer, cancel, or Tab behavior differs")
    compact = choice["compact"]
    rtl = compact["paint"]
    expected_after = {
        "sort": "menu-demo-choice-name",
        "density": "menu-demo-choice-compact",
        "checked": ["menu-demo-choice-kind", "menu-demo-choice-locked"],
        "changes": 6,
    }
    need(compact["toggled"] == {**expected_after, "open": True, "focus": "menu-demo-choice-size"} and compact["dismissed"] == {**expected_after, "open": False, "focus": "menu-demo-opener"}, "M375 same-ID toggle or Escape focus differs")
    need(compact["scroll"][1] > compact["scroll"][0] and compact["full_name"] == "檔案大小與可用空間的詳細資料", "M375 overflow or full localized name differs")
    tokens = rtl["tokens"]
    need(rtl["id"] == "menu-demo-choice-size" and tokens["group"] == rtl["group_rgb"] == rtl["corner_rgb"] and tokens["selected_face"] == rtl["fill"] == rtl["inner_rgb"] and rtl["corners"] == [12, 12, 12, 12] and rtl["face_contrast"] >= 3 and rtl["mark_pixels"] > 8, "M375 selected leading-corner proof differs")
    probes = [
        ("material-choice-menu-standard.png", choice["standard"]["paint"]),
        ("material-choice-menu-vibrant.png", choice["vibrant"]["paint"]),
        ("material-choice-menu-compact-dark-rtl.png", rtl),
    ]
    records = {}
    for name, paint in probes:
        x, y, width, _ = paint["face"]
        with Image.open(folder / name) as image:
            need(image.format == "PNG" and image.width > 0 and image.height > 0, "invalid original PNG")
            need(image.size == ((640, 1048) if name.endswith("rtl.png") else (1920, 2328)), "choice screenshot dimensions differ")
            rgb = image.convert("RGB")
            # The q76 browser verifier reads these points from the
            # screenshot, including the Canvas's 44 dp vertical origin.
            pixel_points = [
                ((x + width - 1, y + 1, paint["corner_rgb"]), "leading corner"),
                ((x + width - 6, y + 3, paint["inner_rgb"]), "inside corner"),
                ((x + width / 2, y + 4, paint["fill"]), "selected face"),
            ] if name.endswith("rtl.png") else [((x + width / 2, y + 4, paint["fill"]), "selected face")]
            checked = []
            for (sx, sy, expected), label in pixel_points:
                point = (int((sx) * 2), int((sy + 44) * 2))
                pixel = list(rgb.getpixel(point))
                need(pixel == expected, f"{name} {label} PNG pixel {pixel} differs from typed report {expected}")
                checked.append({"label": label, "canvas_point": [sx, sy], "rgb": pixel})
            size = [image.width, image.height]
        records[name] = {"sha256": sha(folder / name), "size": size, "samples": checked}
    submenu_proof = verify_submenus(folder, logs)
    return {
        "m373_disabled_mouse": choice["standard"]["disabled_mouse"],
        "m374_scroll": choice["compact"]["scroll"],
        "m375_rtl_leading_corner": {"id": rtl["id"], "group_rgb": rtl["group_rgb"], "corner_rgb": rtl["corner_rgb"], "inner_rgb": rtl["inner_rgb"], "selected_face_rgb": rtl["tokens"]["selected_face"], "focus_after_escape": compact["dismissed"]["focus"], "checked_after_escape": compact["dismissed"]["checked"]},
        "reports": {name: sha(folder / name) for name in REPORTS[:4]},
        "images": records,
        "submenus": submenu_proof,
    }


def verify_submenus(folder, logs):
    from PIL import Image
    path = folder / "browser-material-command-menu-submenus.json"
    report = read_json(path)
    need(report["browser"] == logs["browser"] and report["errors"] == [] and report["steps"] == ["M376", "M377", "M378", "M379"], "M376–M379 report differs")
    keyboard = report["keyboard"]
    parent = keyboard["parent"]
    properties = {item["name"]: item["value"]["value"] for item in parent["properties"] if "value" in item.get("value", {})}
    need(keyboard["child_items"] == 2 and keyboard["keyboard"] == "ArrowRight" and parent["role"]["value"] == "menuitem" and parent["name"]["value"] == "匯出選項" and properties.get("hasPopup") == "menu" and properties.get("expanded") is True, "M376 submenu semantics or keyboard state differs")
    pointer = dict(report["pointer"])
    dismissal = dict(report["dismissal"])
    pointer_focus = pointer.pop("pointer_focus")
    outside_focus = dismissal.pop("outside_focus")
    need(pointer == {"disabled_actions": 0, "export_actions": 1} and dismissal == {"escape_layers": 2, "tab_target": "menu-demo-list", "outside_action": 0}, "M377–M378 action or dismissal behavior differs")
    need(set(pointer_focus) == {"open", "disabled", "return", "reopen", "dismiss"} and all(value in ("canvas", "projected") for value in (*pointer_focus.values(), outside_focus)), "submenu pointer focus left Surface")
    compact = report["compact"]
    need(compact["viewport"] == [320, 480] and compact["dark"] is True and compact["rtl"] is True, "M379 profile differs")
    def bounds(rect, viewport):
        need(isinstance(rect, list) and len(rect) == 4 and all(type(value) in (int, float) for value in rect), "invalid submenu geometry")
        x, y, width, height = rect
        need(width > 0 and height > 0 and 8 <= x < x + width <= viewport[0] - 8 and 8 <= y < y + height <= viewport[1] - 8, "submenu escapes safe viewport")
        return rect
    parent_rect = bounds(compact["menu"], (320, 480))
    child_rect = bounds(compact["submenu"], (320, 480))
    bounds(keyboard["menu"], (960, 800))
    bounds(keyboard["submenu"], (960, 800))
    screenshots = {}
    scenes = (
        ("material-command-menu-submenu.png", (1920, 1688), keyboard),
        ("material-command-menu-submenu-dark-rtl.png", (640, 1048), compact),
    )
    for name, expected_size, scene in scenes:
        screenshot = folder / name
        with Image.open(screenshot) as source:
            need(source.format == "PNG" and source.size == expected_size, f"{name} dimensions differ")
            image = source.convert("RGB")
        canvas = scene["canvas"]
        dpr = scene["device_pixel_ratio"]
        surface = scene["surface"]
        viewport = [320, 480] if "dark-rtl" in name else [960, 800]
        need(isinstance(canvas, list) and len(canvas) == 4 and canvas[2:] == viewport and dpr == 2 and len(surface) == 4 and all(type(value) is int and 0 <= value <= 255 for value in surface) and surface[3] == 255, "canvas or surface witness differs")
        menu, child, first = scene["menu"], scene["submenu"], scene["first"]
        need(len(first) == 4 and first[2] > 0 and first[3] > 0 and child[0] <= first[0] and child[1] <= first[1] and first[0] + first[2] <= child[0] + child[2] and first[1] + first[3] <= child[1] + child[3], "first child row is outside the child menu")
        if "dark-rtl" not in name:
            need(child[0] + child[2] <= menu[0] or child[0] >= menu[0] + menu[2] or child[1] + child[3] <= menu[1] or child[1] >= menu[1] + menu[3], "wide child does not escape its parent bounds")
        x, y, width, height = child
        regions = ((x + 8, y + 2, x + width - 8, y + 7), (x + 3, y + 10, x + 7, y + height - 3), (x + width - 7, y + 10, x + width - 3, y + height - 3))
        matches = []
        for left, top, right, bottom in regions:
            count = 0
            for py in range(math.ceil((canvas[1] + top) * dpr), math.floor((canvas[1] + bottom) * dpr)):
                for px in range(math.ceil((canvas[0] + left) * dpr), math.floor((canvas[0] + right) * dpr)):
                    need(0 <= px < image.width and 0 <= py < image.height, "submenu paint probe escapes PNG")
                    rgb = image.getpixel((px, py))
                    if all(abs(actual - expected) <= 1 for actual, expected in zip(rgb, surface[:3])):
                        count += 1
            matches.append(count)
        need(max(matches) >= 16, "original submenu screenshot has no child surface pixels")
        screenshots[name] = {"sha256": sha(screenshot), "size": list(expected_size), "canvas": canvas, "child_bounds": child, "child_surface_rgb": surface[:3], "edge_probe_matches": matches}
    return {"sha256": sha(path), "browser": report["browser"], "compact_parent": parent_rect, "compact_child": child_rect, "screenshots": screenshots}


def verify_forced_menu(folder):
    root = str(Path(__file__).resolve().parent)
    sys.path.insert(0, root)
    try:
        verifier = runpy.run_path(str(Path(root) / "browser-q78.py"))["verify_forced_menu"]
        return verifier(folder)
    finally:
        sys.path.remove(root)


def verify_divider(folder, logs):
    root = str(Path(__file__).resolve().parent)
    sys.path.insert(0, root)
    try:
        verifier = runpy.run_path(str(Path(root) / "browser-q79.py"))["verify_divider_compositions"]
        result = verifier(folder, hosted=True)
        need(result["browser"] == logs["browser"], "M381–M382 Chrome identity differs")
        return result
    finally:
        sys.path.remove(root)


def verify_typography(folder, logs):
    root = str(Path(__file__).resolve().parent)
    sys.path.insert(0, root)
    try:
        module = runpy.run_path(str(Path(root) / "browser-q80.py"))
        report = read_json(folder / "browser-material.json")
        need(report.get("errors") == [] and "failure" not in report
             and re.fullmatch(r"Chrome/[0-9]+(?:\.[0-9]+){3}", report.get("browser", ""))
             and report["browser"] == logs["browser"], "M383–M384 Browser report differs or has page errors")
        result = module["verify_typography"](folder)
        return {"browser": report["browser"], "browser_material_sha256": sha(folder / "browser-material.json"), **result}
    finally:
        sys.path.remove(root)


def verify_badges(folder, logs):
    root = str(Path(__file__).resolve().parent)
    sys.path.insert(0, root)
    try:
        report = read_json(folder / BADGE_REPORT)
        need(report.get("browser") == logs["browser"] and report.get("errors") == [],
             "M385–M386 badge report Chrome or page errors differ")
        verifier = runpy.run_path(str(Path(root) / "browser-q81.py"))["verify_badges"]
        return verifier(folder)
    finally:
        sys.path.remove(root)


def collect(c, output, config_path):
    output = output.resolve()
    need(output.is_relative_to(Path("/tmp").resolve()) and not output.exists(), "use a new output folder under /tmp")
    pr = gh(f"pulls/{c['pr_number']}")
    commit = gh(f"git/commits/{c['checkout']}")
    run = gh(f"actions/runs/{c['run_id']}/attempts/{c['run_attempt']}")
    jobs = gh(f"actions/runs/{c['run_id']}/attempts/{c['run_attempt']}/jobs?per_page=100")
    listing = gh(f"actions/runs/{c['run_id']}/artifacts?per_page=100")
    matches = [artifact for artifact in listing["artifacts"] if artifact["name"] == "surface-e2e-artifacts"]
    need(len(matches) == 1, "expected exactly one Surface E2E artifact")
    artifact = matches[0]
    check_metadata(c, pr, commit, run, jobs, artifact)
    output.mkdir(mode=0o700)
    shutil.copyfile(config_path, output / "config.json")
    for name, value in (("pr", pr), ("checkout", commit), ("run", run), ("jobs", jobs), ("artifact", artifact)):
        write_json(output / f"{name}.json", value)
    for name, key in (("build", "build_job_id"), ("browser", "browser_job_id")):
        get(f"actions/jobs/{c[key]}/logs", output / f"{name}.log")
    logs = check_logs(c, (output / "build.log").read_text(), (output / "browser.log").read_text())
    selected = output / "selected"
    selected.mkdir()
    with tempfile.TemporaryDirectory(prefix="surface-q80-original-zip-", dir="/tmp") as temporary:
        archive = Path(temporary) / "original.zip"
        get(f"actions/artifacts/{artifact['id']}/zip", archive)
        need(sha(archive) == artifact["digest"][7:] and archive.stat().st_size == artifact["size_in_bytes"], "original artifact ZIP digest or size differs")
        with ZipFile(archive) as bundle:
            members = {}
            for entry in bundle.infolist():
                path = PurePosixPath(entry.filename)
                if path.name in SELECTED:
                    need(not path.is_absolute() and ".." not in path.parts and path.name not in members and not entry.is_dir() and 0 < entry.file_size < 20_000_000, "unsafe or duplicate selected artifact")
                    members[path.name] = entry
            need(set(members) == set(SELECTED), "original artifact selected-file inventory differs")
            for name, entry in members.items():
                (selected / name).write_bytes(bundle.read(entry))
    choice = verify_choice_images(selected, logs)
    forced = verify_forced_menu(selected)
    divider = verify_divider(selected, logs)
    typography = verify_typography(selected, logs)
    badges = verify_badges(selected, logs)
    need(forced["browser"] == logs["browser"], "M380 forced report uses a different Chrome build")
    config_sha = sha(config_path)
    write_json(output / "verified.json", {"scope": "original GitHub artifact ZIP verified during collection; ZIP omitted from portable copy", "artifact_digest": artifact["digest"], "config_sha256": config_sha, "logs": logs, "choice_menu": choice, "forced_choice": forced, "divider_composition": divider, "typography": typography, "navigation_badges": badges})
    readme = """# Surface v0.1.81 hosted CI evidence\n\nThis read-only package records the exact GitHub PR or original push, synthetic checkout, CI run and original artifact receipt. It keeps the original build and browser logs, inherited menu and Divider checks, M383–M384 typography evidence, and M385–M386 navigation Badge evidence with three original screenshots. The ZIP itself is omitted after its GitHub digest and size were checked.\n\nRun `python3 -B hosted.py --verify PACKAGE --config-sha CONFIG_SHA --manifest-sha MANIFEST_SHA` to repeat the offline checks. The config pins the PR head/base, synthetic checkout, source tree, source manifest, run attempt and job IDs.\n"""
    (output / "README.md").write_text(readme)
    shutil.copyfile(Path(__file__), output / "hosted.py")
    shutil.copyfile(ROOT / "browser-q78.py", output / "browser-q78.py")
    shutil.copyfile(ROOT / "browser-q79.py", output / "browser-q79.py")
    shutil.copyfile(ROOT / "browser-q80.py", output / "browser-q80.py")
    shutil.copyfile(ROOT / "browser-q81.py", output / "browser-q81.py")
    shutil.copyfile(ROOT / "evidence_common.py", output / "evidence_common.py")
    manifest = output / "SHA256SUMS"
    manifest.write_text("".join(f"{sha(path)}  {path.relative_to(output).as_posix()}\n" for path in sorted(output.rglob("*")) if path.is_file() and path != manifest))
    return {"package": str(output), "manifest_sha256": sha(manifest), "artifact_digest": artifact["digest"]}


def verify(package, manifest_sha, config_sha):
    need(sha(package / "SHA256SUMS") == manifest_sha, "package manifest pin differs")
    entries = {}
    for line in (package / "SHA256SUMS").read_text().splitlines():
        digest, name = line.split("  ", 1)
        path = PurePosixPath(name)
        need(re.fullmatch(r"[0-9a-f]{64}", digest) and not path.is_absolute() and ".." not in path.parts and name not in entries, "invalid package manifest entry")
        entries[name] = digest
    actual = {path.relative_to(package).as_posix() for path in package.rglob("*") if path.is_file() and path != package / "SHA256SUMS"}
    need(actual == set(entries) and all(not (package / name).is_symlink() and sha(package / name) == digest for name, digest in entries.items()), "package files or hashes differ")
    c = load_config(package / "config.json", config_sha)
    check_metadata(c, *(read_json(package / f"{name}.json") for name in ("pr", "checkout", "run", "jobs", "artifact")))
    logs = check_logs(c, (package / "build.log").read_text(), (package / "browser.log").read_text())
    need({path.name for path in (package / "selected").iterdir()} == set(SELECTED), "selected package inventory differs")
    choice = verify_choice_images(package / "selected", logs)
    forced = verify_forced_menu(package / "selected")
    divider = verify_divider(package / "selected", logs)
    typography = verify_typography(package / "selected", logs)
    badges = verify_badges(package / "selected", logs)
    need(forced["browser"] == logs["browser"], "M380 forced report uses a different Chrome build")
    receipt = read_json(package / "verified.json")
    need(receipt == {"scope": "original GitHub artifact ZIP verified during collection; ZIP omitted from portable copy", "artifact_digest": read_json(package / "artifact.json")["digest"], "config_sha256": config_sha, "logs": logs, "choice_menu": choice, "forced_choice": forced, "divider_composition": divider, "typography": typography, "navigation_badges": badges}, "saved receipt differs")
    return receipt


def main():
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--collect", type=Path)
    group.add_argument("--verify", type=Path)
    parser.add_argument("--config", type=Path)
    parser.add_argument("--config-sha", required=True)
    parser.add_argument("--manifest-sha")
    args = parser.parse_args()
    if args.collect:
        need(args.config is not None, "collection requires the reviewed config")
        result = collect(load_config(args.config, args.config_sha), args.collect, args.config)
    else:
        need(args.manifest_sha is not None, "offline verification requires the package manifest SHA")
        result = verify(args.verify.resolve(), args.manifest_sha, args.config_sha)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

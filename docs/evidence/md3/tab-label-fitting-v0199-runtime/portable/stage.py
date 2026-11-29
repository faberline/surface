#!/usr/bin/env python3
"""Stage q99 Tab label evidence. This command never builds or launches."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import runpy
import shutil
import subprocess
import sys

HEX = re.compile(r"[0-9a-f]{64}")
GIT = re.compile(r"[0-9a-f]{40}")


def need(ok, message):
    if not ok:
        raise RuntimeError(message)


def sha(path):
    h = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(block)
    return h.hexdigest()


def copy(source, target):
    target = Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def rows(path, *, sorted_rows=True):
    result, names = {}, []
    for line in Path(path).read_text().splitlines():
        digest, name = line.split("  ", 1)
        rel = PurePosixPath(name)
        need(HEX.fullmatch(digest) and not rel.is_absolute() and ".." not in rel.parts
             and rel.as_posix() == name and name not in result, f"bad manifest row: {name}")
        result[name] = digest
        names.append(name)
    need(names and (not sorted_rows or names == sorted(names)), f"empty or unsorted manifest: {path}")
    return result


def source_tree(source, manifest):
    source = Path(source).resolve(strict=True)
    need(source.is_relative_to(Path("/tmp").resolve()), "source must stay under /tmp")
    rev = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
                                  text=True).splitlines()
    status = subprocess.check_output(["git", "-C", str(source), "--no-optional-locks",
                                      "status", "--porcelain", "--untracked-files=all"],
                                     text=True)
    need(not status, "source checkout must be clean")
    manifest = Path(manifest).resolve(strict=True)
    entries = rows(manifest)
    actual = {p.relative_to(source).as_posix() for p in source.rglob("*")
              if (p.is_file() or p.is_symlink()) and ".git" not in p.relative_to(source).parts}
    need(actual == set(entries), "source manifest inventory differs")
    for name, digest in entries.items():
        path = source / name
        need(path.is_file() and not path.is_symlink() and sha(path) == digest,
             f"source file differs: {name}")
    return source, manifest, entries, rev[0], rev[1]


def verify_bundle(bundle, patch, commit, tree, base_commit, base_tree):
    with __import__("tempfile").TemporaryDirectory(prefix="surface-q98-evidence-source-",
                                                   dir="/tmp") as temp:
        checkout = Path(temp) / "source"
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", str(bundle), str(checkout)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "bundle", "verify", str(bundle)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach", commit],
                       check=True, capture_output=True, text=True)
        pins = subprocess.check_output(["git", "-C", str(checkout), "rev-parse", "HEAD", "HEAD^{tree}"],
                                       text=True).splitlines()
        need(pins == [commit, tree], "bundle commit or tree differs")
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach", base_commit],
                       check=True, capture_output=True, text=True)
        found_tree = subprocess.check_output(["git", "-C", str(checkout), "rev-parse", "HEAD^{tree}"],
                                             text=True).strip()
        need(found_tree == base_tree, "configured base tree differs")
        subprocess.run(["git", "-C", str(checkout), "apply", "--index", str(patch)],
                       check=True, capture_output=True, text=True)
        need(subprocess.check_output(["git", "-C", str(checkout), "write-tree"],
                                     text=True).strip() == tree,
             "forward patch does not recreate the exact source tree")


def sanitize_log(text, replacements):
    for original, label in replacements:
        if original:
            text = text.replace(str(original), label)
    safe = []
    for line in text.splitlines():
        if any(word in line.lower() for word in
               ("authorization", "password", "credential", "api_key", "bearer ", "token:")):
            safe.append("[REDACTED SENSITIVE LOG LINE]")
        else:
            for prefix in ("/Users/", "/Applications/", "/System/"):
                if prefix in line:
                    line = line.split(prefix, 1)[0] + "[LOCAL_PATH]"
            line = re.sub(r"/(?:Users|Applications|System|private/tmp|tmp|var/folders)/[^ ]+",
                          "[LOCAL_PATH]", line)
            safe.append(line)
    return "\n".join(safe) + "\n"


def test_totals(path):
    text = Path(path).read_text(errors="replace")
    found = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
                       text, re.M)
    need(found and all(state == "ok" and failed == "0" for state, _, failed, _ in found),
         f"test log has a failure or no test result: {path}")
    return {"passed": sum(int(passed) for _, passed, _, _ in found),
            "ignored": sum(int(ignored) for _, _, _, ignored in found)}


def metal_results(path):
    text = Path(path).read_text(errors="replace")
    names = re.findall(r"^test (.+) \.\.\. ok$", text, re.M)
    failed = re.findall(r"^test (.+) \.\.\. FAILED$", text, re.M)
    summary = re.findall(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;",
                         text, re.M)
    need(len(summary) == 1 and not failed, f"Metal log failed or has no single result summary: {path.name}")
    passed, failed_count, ignored, measured, filtered = map(int, summary[0])
    need(passed == len(names) and failed_count == 0 and ignored == 0
         and measured == 0 and "backend: Metal" in text,
         f"Metal test names or result counts differ: {path.name}")
    return {"passed": names, "failed": failed, "ignored": ignored,
            "measured": measured, "filtered_out": filtered}


def build_inventory(root, index):
    root, index = Path(root).resolve(strict=True), Path(index).resolve(strict=True)
    entries = rows(index)
    for name, expected in entries.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == expected, f"build input differs: {name}")
    return entries


def check_native(kit, config, run):
    config = Path(config).resolve(strict=True)
    run = Path(run).resolve(strict=True)
    cfg = json.loads(config.read_text())
    need(set(cfg) == {"source", "source_commit", "source_tree", "source_files",
                      "binary_manifest", "binary_sha256"}, "native config schema differs")
    manifest = Path(cfg["binary_manifest"]).resolve(strict=True)
    binary_rows = rows(manifest)
    need(set(binary_rows) == {"surface-devtools", "surface-material-gallery"}
         and sha(manifest) == cfg["binary_sha256"], "native binary manifest differs")
    tool_index = Path(kit) / "TEMPLATES.sha256"
    tool_rows = rows(tool_index, sorted_rows=False)
    for name, expected in tool_rows.items():
        need(sha(Path(kit) / name) == expected, f"native tool changed: {name}")
    sys.path.insert(0, str(kit))
    module = runpy.run_path(str(Path(kit) / "tab_label_fitting_native.py"))
    index = run / "SHA256SUMS"
    result = module["verify"](run, config, sha(config), sha(index), archive=True)
    report = json.loads((run / "report.json").read_text())
    need((report["source_commit"], report["source_tree"], report["source_files"],
          report["binary_sha256"]) == (cfg["source_commit"], cfg["source_tree"],
                                       cfg["source_files"], cfg["binary_sha256"]),
         "native report source or binary pins differ")
    return cfg, manifest, tool_index, tool_rows, result, report


def browser_support_path(kit, run, name):
    if name in {"source-inputs.log", "stock-inputs.log"}:
        return Path(kit) / name
    return run / name


def check_browser(kit, config, run, source_pins):
    config, run, kit = Path(config).resolve(strict=True), Path(run).resolve(strict=True), Path(kit)
    cfg = json.loads(config.read_text())
    pins = json.loads((run / "pins.json").read_text())
    need(pins["source_commit"] == source_pins["commit"]
         and pins["source_tree"] == source_pins["tree"]
         and pins["source_sha256"] == source_pins["manifest_sha256"],
         "Browser run source pins differ")
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"], cfg["source_sha256"])
         == (pins["source_commit"], pins["source_tree"], source_pins["files"], pins["source_sha256"]),
         "Browser config differs from the recorded run")
    need(pins["stock_manifest_sha256"] == cfg["build_sha256"]
         and pins["web_root"] == cfg["web_root"],
         "focused Browser receipt does not bind the configured stock build")
    invocation = json.loads((run / "invocation.json").read_text())
    receipt = json.loads((run / "pilot-receipt.json").read_text())
    need(invocation["inputs"] == pins and receipt["source"] == pins
         and receipt["steps"] == ["M415", "M416"] and receipt["status"] == "PASS",
         "focused Browser receipt differs")
    log = (run / "runner.log").read_text(errors="replace")
    steps = re.findall(r"^  \[M(\d+)\]", log, re.M)
    need(steps == ["415", "416"]
         and re.search(r"^case material \.\.\. ok \(2 steps, (\d+) checks,", log, re.M),
         "focused Browser log does not show both passing steps")
    need(len(re.findall(r"^browser: Chrome/\d+\.\d+\.\d+\.\d+ \(", log, re.M)) == 1,
         "focused Browser log did not pin one Chrome version")
    support_files = ("source.sha256", "source-inputs.log", "source-after-build.log",
                     "source-after-browser.log", "stock.sha256", "stock-inputs.log",
                     "stock-after.log", "pilot-runner.diff", "pilot-build.log",
                     "pilot-verification.log")
    for name in support_files:
        need(browser_support_path(kit, run, name).is_file(),
             f"Browser support receipt is missing: {name}")
    need((run / "source.sha256").read_bytes() == Path(cfg["source_manifest"]).read_bytes()
         and browser_support_path(kit, run, "source-inputs.log").read_bytes()
         == (run / "source-after-build.log").read_bytes()
         and (run / "stock.sha256").read_bytes()
         == Path(cfg["build_manifest"]).read_bytes()
         and browser_support_path(kit, run, "stock-inputs.log").read_bytes()
         == (run / "stock-after.log").read_bytes(),
         "Browser source or stock inputs changed during the focused run")
    need(sha(run / "pilot-runner.diff") == receipt["pilot_patch_sha256"],
         "focused Browser harness patch differs from its receipt")
    need(receipt["pilot_runner_sha256"] == sha(run / "pilot_runner.py")
         == sha(kit / "pilot_runner.py")
         and receipt["e2e_binary_sha256"] == pins["runner_sha256"] == sha(run / "surface-e2e"),
         "focused Browser runner or E2E binary pin differs")
    for name, expected in pins["verifier_files"].items():
        need(sha(run / name) == sha(kit / name) == expected,
             f"focused Browser verifier differs from its receipt: {name}")
    observation = json.loads((run / "headless-window-observation.json").read_text())
    guards = observation["guard_events"]
    ledger_rows = [json.loads(path.read_text()) for path in
                   sorted((run / "guard-ledger").glob("*.json"))]
    need(observation["stock_exit"] == 0 and observation["problems"] == []
         and observation["visible_owned_windows"] == []
         and observation["remaining_observed_processes"] == []
         and len(guards) == 1 and guards[0]["role"] == "chrome-primary"
         and guards[0]["allowed"] is True and guards[0]["argv"].count("--headless=new") == 1,
         "Browser headless or process cleanup receipt differs")
    launch = observation["launch_observations"]["chrome-primary"]
    need(sorted(ledger_rows, key=lambda row: row["pid"])
         == sorted(guards, key=lambda row: row["pid"])
         and launch["samples"] > 0 and len(launch["pids"]) == 1,
         "headless process samples or guard ledger differ")
    report = run / "artifacts/browser-material-tab-label-fitting.json"
    sys.path.insert(0, str(kit))
    require_tool = runpy.run_path(str(kit / "verify_tab_label_fitting.py"))
    result = require_tool["verify_tab_label_fitting"](run / "artifacts", receipt["browser"])
    need(result == receipt["tab_label_fitting"] and sha(report) == receipt["report_sha256"],
         "Tab label Browser originals or receipt differ")
    return cfg, pins, invocation, receipt, observation, result


def check_full_stock_browser(kit, config, run):
    config, run, kit = Path(config).resolve(strict=True), Path(run).resolve(strict=True), Path(kit)
    sys.path.insert(0, str(kit))
    module = runpy.run_path(str(kit / "browser.py"))
    pins = module["inputs"](argparse.Namespace(config=config, config_sha256=sha(config)))
    invocation = json.loads((run / "invocation.json").read_text())
    inputs_after = json.loads((run / "inputs-after.json").read_text())
    observation = json.loads((run / "headless-window-observation.json").read_text())
    need(invocation["inputs"] == pins and inputs_after == pins
         and invocation["argv"][0] == json.loads(config.read_text())["runner"]
         and invocation["argv"][-1] == "material",
         "stock Browser invocation or final inputs differ")
    guards = observation["guard_events"]
    ledgers = [json.loads(path.read_text()) for path in sorted((run / "guard-ledger").glob("*.json"))]
    need(len(guards) == 1 and guards[0]["role"] == "chrome-primary"
         and guards[0]["allowed"] is True
         and sorted(ledgers, key=lambda row: row["pid"]) == sorted(guards, key=lambda row: row["pid"]),
         "stock Browser guard ledger differs")
    result = module["verify_run"](run, observation, pins, run)
    receipt_path = run / "verified-tab-label-fitting-stock.json"
    receipt = json.loads(receipt_path.read_text())
    need(receipt == result and receipt["material_steps"] == 415
         and receipt["pins"] == pins,
         "full stock Browser receipt differs or does not cover 415 steps")
    artifacts = run / "artifacts"
    report = json.loads((artifacts / "browser-material-tab-label-fitting.json").read_text())
    need(report["steps"] == ["M415", "M416"], "M415/M416 typed report is missing")
    names = sorted({report["wide_picture"]["file"], report["compact_picture"]["file"]})
    need(names == ["material-tabs-fitting-compact-dark-rtl-200.png",
                   "material-tabs-fitting-wide-light-200.png"]
         and all((artifacts / name).is_file() for name in names),
         "the two original M415/M416 PNGs are missing")
    reader = runpy.run_path(str(kit / "verify_tab_label_fitting.py"))
    label_result = reader["verify_tab_label_fitting"](artifacts, result["browser"])
    need(label_result == result["tab_label_fitting"], "full stock Tab label image readback differs")
    return pins, invocation, inputs_after, observation, result, receipt, names


def package(args):
    out = args.out.resolve()
    need(out.is_relative_to(Path("/tmp").resolve()) and not out.exists(),
         "choose a new package path under /tmp")
    source, manifest, source_rows, commit, tree = source_tree(args.source, args.source_manifest)
    need(GIT.fullmatch(args.base_commit) and GIT.fullmatch(args.base_tree),
         "base commit and tree must be exact Git hashes")
    need(args.base_commit != commit, "source base must differ from the candidate commit")
    bundle, patch = args.source_bundle.resolve(strict=True), args.forward_patch.resolve(strict=True)
    verify_bundle(bundle, patch, commit, tree, args.base_commit, args.base_tree)
    need(sha(bundle) and sha(patch), "source bundle or patch is empty")
    source_pins = {"commit": commit, "tree": tree, "files": len(source_rows),
                   "source_path": str(source), "manifest_path": str(manifest),
                   "manifest_sha256": sha(manifest), "bundle_sha256": sha(bundle),
                   "patch_sha256": sha(patch), "base_commit": args.base_commit,
                   "base_tree": args.base_tree}
    ncfg, nmanifest, nindex, ntools, nresult, nreport = check_native(
        args.native_kit.resolve(strict=True), args.native_config, args.native_run)
    need((ncfg["source_commit"], ncfg["source_tree"], ncfg["source_files"])
         == (commit, tree, len(source_rows)), "native config source identity differs")
    bcfg, bpins, binvocation, breceipt, bobservation, bresult = check_browser(
        args.browser_kit.resolve(strict=True), args.browser_config, args.browser_run, source_pins)
    brun = args.browser_run.resolve(strict=True)
    fullrun = args.browser_stock_run.resolve(strict=True)
    build_root = Path(bcfg["build_root"]).resolve(strict=True)
    build_manifest = Path(bcfg["build_manifest"]).resolve(strict=True)
    build_marker = build_root / "BUILD-COMPLETE"
    need((ncfg["source_commit"], ncfg["source_tree"])
         == (bcfg["source_commit"], bcfg["source_tree"]), "native and Browser sources differ")
    need(Path(bcfg["source_manifest"]).resolve() == manifest
         and bcfg["source_sha256"] == source_pins["manifest_sha256"],
         "Browser config does not bind supplied source manifest")
    full_inputs, full_invocation, full_after, full_observation, full_result, full_receipt, full_pngs = \
        check_full_stock_browser(args.browser_kit, args.browser_config, fullrun)
    need((full_inputs["source_commit"], full_inputs["source_tree"], full_inputs["source_sha256"],
          full_inputs["build_sha256"], full_inputs["web_root"])
         == (bpins["source_commit"], bpins["source_tree"], bpins["source_sha256"],
             bpins["stock_manifest_sha256"], bpins["web_root"]),
         "full and focused Browser runs do not share exact source and stock inputs")
    need(build_manifest == build_root / "stock.sha256"
         and sha(build_manifest) == bcfg["build_sha256"]
         and build_marker.is_file()
         and build_marker.read_text().splitlines() == [tree, source_pins["manifest_sha256"]]
         and (brun / "stock.sha256").read_bytes() == build_manifest.read_bytes(),
         "Browser stock build identity differs")
    need(Path(ncfg["source"]).resolve() == source, "native config does not bind supplied source")
    nrun = args.native_run.resolve(strict=True)
    build_script = args.build_script.resolve(strict=True)
    need(build_script.is_file() and sha(build_script) == args.build_script_sha256,
         "build script hash differs")
    build_script_text = build_script.read_text(errors="replace")
    need(all(marker in build_script_text for marker in
             ("scripts/check.sh", "cargo build", "cargo xtask web build", "scripts/check-gpu.sh")),
         "build script does not record workspace, stock Browser and GPU build paths")
    need((build_root / "source-before.log").is_file()
         and (build_root / "source-after.log").is_file()
         and (build_root / "source-before.log").read_bytes()
         == (build_root / "source-after.log").read_bytes(),
         "source inputs changed during stock build")
    stock_rows = build_inventory(build_root, build_manifest)
    need(len(stock_rows) == bcfg["build_files"] and "stock/debug/surface-e2e" in stock_rows,
         "stock build manifest differs from Browser config")
    native_manifest = build_root / "native/SHA256SUMS"
    native_rows = build_inventory(native_manifest.parent, native_manifest)
    native_actual = {path.name for path in native_manifest.parent.iterdir() if path.is_file()
                     and path != native_manifest}
    need(set(native_rows) == {"surface-devtools", "surface-material-gallery"}
         and native_actual == set(native_rows)
         and sha(native_manifest) == ncfg["binary_sha256"]
         and native_manifest.resolve() == nmanifest.resolve(),
         "stock and native binary manifests differ")
    gpu_manifest = build_root / "gpu.sha256"
    gpu_rows = build_inventory(build_root / "gpu", gpu_manifest)
    gpu_actual = {path.relative_to(build_root / "gpu").as_posix()
                  for path in (build_root / "gpu").rglob("*") if path.is_file()}
    need(gpu_actual == set(gpu_rows), "GPU output has unmanifested or missing files")
    need(len(gpu_rows) > 0, "GPU result manifest is empty")
    need(len(args.metal_log) == 2, "provide the two original Metal result logs")
    metal_logs, metal_names = [], []
    for path_arg in args.metal_log:
        path = path_arg.resolve(strict=True)
        need(path.is_relative_to((build_root / "gpu").resolve()),
             f"Metal result is outside build GPU path: {path.name}")
        rel = path.relative_to(build_root / "gpu").as_posix()
        need(rel in gpu_rows and sha(path) == gpu_rows[rel], f"Metal result is not in GPU manifest: {rel}")
        need(path.name in {"offscreen.log", "text-selection.log"},
             f"unexpected Metal result log name: {path.name}")
        results = metal_results(path)
        expected_count, expected_filtered = (16, 8) if path.name == "offscreen.log" else (2, 0)
        need(len(results["passed"]) == expected_count
             and results["filtered_out"] == expected_filtered,
             f"Metal result count differs for {path.name}")
        metal_names.extend(results["passed"])
        metal_logs.append({"name": rel, "sha256": sha(path), "results": results})
    need({Path(item["name"]).name for item in metal_logs} == {"offscreen.log", "text-selection.log"}
         and len(metal_names) == 18 and len(set(metal_names)) == 18,
         "the two Metal logs must contain 18 unique passing test names")
    workspace_logs = []
    for name in ("check.log", "native.log", "web.log"):
        path = build_root / name
        need(path.is_file(), f"missing workspace build log: {name}")
        totals = test_totals(path) if name == "check.log" else None
        if name == "check.log":
            check_script = (source / "scripts/check.sh").read_text()
            check_tail = path.read_text(errors="replace").rsplit("test result:", 1)[-1]
            wasm_commands = re.findall(r"^cap cargo check --locked --target wasm32-unknown-unknown ",
                                       check_script, re.M)
            finished = re.findall(r"^\s*Finished `dev` profile", check_tail, re.M)
            need(totals["passed"] > 0 and len(wasm_commands) == len(finished) == 3,
                 "workspace tests or Wasm checks are missing")
        workspace_logs.append({"name": name, "sha256": sha(path), "tests": totals})
    for item in (source, manifest, bundle, patch, build_root, build_script, args.native_kit.resolve(),
                 Path(args.native_config).resolve(), nrun, args.browser_kit.resolve(),
                 Path(args.browser_config).resolve(), brun, fullrun):
        need(item.is_relative_to(Path("/tmp").resolve()), "all source and evidence inputs must stay under /tmp")
    failure_path = args.failure_record.resolve(strict=True) if args.failure_record else None
    prior_path = args.prior_evidence.resolve(strict=True) if args.prior_evidence else None
    for item, label in ((failure_path, "failure record"), (prior_path, "prior q98 evidence")):
        if item is not None:
            need(item.is_file() and item.is_relative_to(Path("/tmp").resolve()),
                 f"{label} must be an existing file under /tmp")

    out.mkdir(mode=0o700)
    for name in ("source", "build/logs", "build/gpu", "build/native", "native/tools", "native/run",
                 "browser/tools", "browser/build", "browser/run/artifacts", "browser/run/guard-ledger",
                 "browser/stock-run/artifacts", "browser/stock-run/guard-ledger"):
        (out / name).mkdir(parents=True, mode=0o700)
    copy(manifest, out / "source/source.sha256")
    copy(bundle, out / "source/source.bundle")
    copy(patch, out / "source/forward.patch")
    copy(build_marker, out / "build/BUILD-COMPLETE")
    copy(build_root / "source-before.log", out / "build/source-before.log")
    copy(build_root / "source-after.log", out / "build/source-after.log")
    copy(build_manifest, out / "build/stock.sha256")
    copy(gpu_manifest, out / "build/gpu.sha256")
    copy(native_manifest, out / "build/native/SHA256SUMS")
    copy(build_script, out / "build/build-script.sh")
    copy(source / "scripts/check.sh", out / "build/workspace-check.sh")
    for name in ("check.log", "native.log", "web.log"):
        copy(build_root / name, out / "build/logs" / name)
    for name in gpu_rows:
        copy(build_root / "gpu" / name, out / "build/gpu" / name)
    copy(Path(args.native_config), out / "native/config.json")
    copy(nmanifest, out / "native/binaries/SHA256SUMS")
    copy(nindex, out / "native/tools/TEMPLATES.sha256")
    for name in ntools:
        copy(Path(args.native_kit) / name, out / "native/tools" / name)
    nindex_run = nrun / "SHA256SUMS"
    copy(nindex_run, out / "native/run/SHA256SUMS")
    for name in rows(nindex_run):
        copy(nrun / name, out / "native/run" / name)

    copy(Path(args.browser_config), out / "browser/config.json")
    copy(build_marker, out / "browser/build/BUILD-COMPLETE")
    copy(build_manifest, out / "browser/build/stock.sha256")
    browser_tools = ("browser.py", "evidence_common.py", "observe-focused-original.py",
                     "verify_snackbar_motion.py", "verify_radio_contrast.py",
                     "verify_checkbox_contrast.py", "verify_switch_contrast.py",
                     "verify_switch_drag.py", "verify_tooltip_motion.py",
                     "verify_tab_badges.py", "verify_badge_motion.py",
                     "verify_tab_page_swipe.py", "verify_badge_label.py",
                     "verify_tab_system_colors.py", "verify_hero_carousel.py",
                     "verify_icon_only_tabs.py", "verify_app_bar_badges.py",
                     "verify_tab_label_fitting.py", "pilot_runner.py",
                     "run-tab-label-fitting-pilot.sh")
    for name in browser_tools:
        copy(Path(args.browser_kit) / name, out / "browser/tools" / name)
    browser_tool_index = out / "browser/tools/TEMPLATES.sha256"
    browser_tool_index.write_text("".join(
        f"{sha(Path(args.browser_kit) / name)}  {name}\n" for name in sorted(browser_tools)
    ))
    for name in ("pins.json", "invocation.json", "pilot-receipt.json",
                 "headless-window-observation.json", "stock.sha256"):
        copy(brun / name, out / "browser/run" / name)
    copy(brun / "source.sha256", out / "browser/run/source.sha256")
    copy(brun / "pilot-runner.diff", out / "browser/run/pilot-runner.diff")
    (out / "browser/run/logs").mkdir()
    support_logs = ("source-inputs.log", "source-after-build.log", "source-after-browser.log",
                    "stock-inputs.log", "stock-after.log", "pilot-build.log",
                    "pilot-verification.log", "runner.log")
    log_receipts = {}
    for name in support_logs:
        original = browser_support_path(args.browser_kit, brun, name)
        sanitized = sanitize_log(original.read_text(errors="replace"),
                                 ((str(source), "[SOURCE]"), (str(brun), "[BROWSER_RUN]"),
                                  (str(Path.home()), "[HOME]")))
        target_name = "runner.sanitized.log" if name == "runner.log" else name.replace(".log", ".sanitized.log")
        target = out / "browser/run/logs" / target_name
        target.write_text(sanitized)
        log_receipts[name] = {"package_path": f"browser/run/logs/{target_name}",
                              "original_sha256": sha(original),
                              "package_sha256": sha(target)}
    for path in (brun / "guard-ledger").glob("*.json"):
        copy(path, out / "browser/run/guard-ledger" / path.name)
    report = json.loads((brun / "artifacts/browser-material-tab-label-fitting.json").read_text())
    names = sorted({report["wide_picture"]["file"], report["compact_picture"]["file"]}
                   | {"browser-material-tab-label-fitting.json"})
    for name in names:
        copy(brun / "artifacts" / name, out / "browser/run/artifacts" / name)

    for name in ("invocation.json", "inputs-after.json", "verified-tab-label-fitting-stock.json",
                 "headless-window-observation.json", "runner.log"):
        copy(fullrun / name, out / "browser/stock-run" / name)
    for path in (fullrun / "guard-ledger").glob("*.json"):
        copy(path, out / "browser/stock-run/guard-ledger" / path.name)
    for path in sorted((fullrun / "artifacts").rglob("*")):
        if path.is_file():
            copy(path, out / "browser/stock-run/artifacts" / path.relative_to(fullrun / "artifacts"))

    failure = None
    if failure_path:
        copy(failure_path, out / "browser/failure/original-failure-record")
        failure = {"package_path": "browser/failure/original-failure-record",
                   "sha256": sha(failure_path), "source_path": str(failure_path)}
    prior = None
    if prior_path:
        copy(prior_path, out / "source/prior-q98-evidence-reference")
        prior = {"package_path": "source/prior-q98-evidence-reference",
                 "path": str(prior_path), "sha256": sha(prior_path)}
    review = {
        "status": "PENDING_INDEPENDENT_REVIEW",
        "candidate_source": {"commit": commit, "tree": tree},
        "q98_base": {"commit": args.base_commit, "tree": args.base_tree},
        "prior_evidence_reference": prior,
        "original_failure_record": failure,
        "evidence_scope": "q99 Tab label fitting with full M1-M416 stock Browser suite",
        "coverage_decision": "NOT_MADE",
        "completion_claim": False,
        "ledger_update_included": False,
        "review_note": ("No failure record was supplied. Its absence is not established."
                        if failure is None else "A supplied original failure record is preserved."),
    }
    (out / "coverage-review.json").write_text(json.dumps(review, indent=2) + "\n")
    browser_result = {"steps": ["M415", "M416"], "tab_label_fitting": bresult,
                      "chrome_samples": bobservation["launch_observations"]["chrome-primary"]["samples"],
                      "visible_windows": 0, "remaining_processes": 0}
    pins = {
        "source": source_pins,
        "build": {"script_sha256": args.build_script_sha256,
                  "original_build_root": str(build_root),
                  "original_stock_manifest": str(build_manifest),
                  "original_native_manifest": str(native_manifest),
                  "workspace_check_sha256": sha(source / "scripts/check.sh"),
                  "stock_manifest_sha256": sha(build_manifest),
                  "stock_files": len(stock_rows),
                  "gpu_manifest_sha256": sha(gpu_manifest),
                  "gpu_files": len(gpu_rows),
                  "native_manifest_sha256": sha(native_manifest),
                  "workspace_logs": workspace_logs,
                  "metal_logs": metal_logs, "metal_test_names": sorted(metal_names)},
        "native": {"config_sha256": sha(args.native_config),
                   "archive_sha256": sha(nindex_run),
                   "binary_manifest_sha256": sha(nmanifest),
                   "result": nresult, "report_source_commit": nreport["source_commit"]},
        "browser": {"config_sha256": sha(args.browser_config),
                    "tool_manifest_sha256": sha(browser_tool_index),
                    "build_marker_sha256": sha(build_marker),
                    "build_manifest_sha256": sha(build_manifest),
                    "raw_runner_log_sha256": sha(brun / "runner.log"),
                    "support_logs": log_receipts,
                    "pilot_patch_sha256": sha(brun / "pilot-runner.diff"),
                    "pilot_runner_sha256": breceipt["pilot_runner_sha256"],
                    "pilot_binary_sha256": breceipt["e2e_binary_sha256"],
                    "inputs": bpins, "invocation_sha256": sha(brun / "invocation.json"),
                    "receipt_sha256": sha(brun / "pilot-receipt.json"),
                    "window_sha256": sha(brun / "headless-window-observation.json"),
                    "tab_label_fitting": bresult, "result": browser_result},
        "browser_stock": {"result": full_result,
                           "inputs": full_inputs,
                           "original_run_path": str(fullrun),
                           "invocation_sha256": sha(fullrun / "invocation.json"),
                           "inputs_after_sha256": sha(fullrun / "inputs-after.json"),
                           "receipt_sha256": sha(fullrun / "verified-tab-label-fitting-stock.json"),
                           "window_sha256": sha(fullrun / "headless-window-observation.json"),
                           "runner_log_sha256": sha(fullrun / "runner.log"),
                           "original_pngs": {name: sha(fullrun / "artifacts" / name) for name in full_pngs},
                           "original_report_sha256": sha(fullrun / "artifacts/browser-material-tab-label-fitting.json")},
        "coverage_review": {"status": review["status"], "coverage_decision": "NOT_MADE"},
        "tools": {"native_manifest_sha256": sha(nindex),
                  "browser_manifest_sha256": sha(browser_tool_index)},
    }
    (out / "pins.json").write_text(json.dumps(pins, indent=2, sort_keys=True) + "\n")
    failure_note = ("The supplied original failure record is preserved."
                    if failure is not None else
                    "No original failure record was supplied, so its absence is not established.")
    (out / "README.md").write_text(
        "# q99 Tab label fitting evidence package\n\n"
        f"This package binds exact clean source `{commit}` and tree `{tree}` to one full stock Browser run, one focused M415/M416 Browser run, and native receipts.\n\n"
        "The full Browser log has 415 ordered steps from M1 through M416, except M23. "
        "It keeps the original typed M415/M416 report and two PNGs, invocation and guard receipts, and the full run log.\n\n"
        "The focused Browser evidence checks the 960 dp light and 320 dp dark RTL views at 200% text. "
        "It checks label bounds, selected text pixels, and headless process cleanup. "
        "The Native evidence checks fixed and compact scrollable fitting, 48 dp targets, 81 dp label bounds, "
        "Tab and End plus Enter selection, linked panel and retained focus, two exact replays, zero visible windows, "
        "and Page.screenshot, CLI and MCP PNG parity.\n\n"
        "The build archive keeps the workspace check, native and Web build logs, three Wasm check commands, and both original Metal logs with 18 unique passing test names. "
        "It keeps manifests and source markers, but does not copy compiled build binaries.\n\n"
        "`coverage-review.json` is separate from the runtime evidence. It leaves coverage pending and makes no completeness claim. "
        f"{failure_note}\n\n"
        "Reconstruct source with the archived Git bundle and patch. The readback checks both runtime receipts "
        "without opening the original source or binary paths.\n\n"
        "```sh\npython3 -B readback.py --root . --seal <package-seal>\n```\n")
    copy(Path(__file__), out / "stage.py")
    copy(Path(__file__).with_name("readback.py"), out / "readback.py")
    index = out / "SHA256SUMS"
    index.write_text("".join(f"{sha(path)}  {path.relative_to(out).as_posix()}\n"
                             for path in sorted(out.rglob("*"), key=lambda p:p.relative_to(out).as_posix())
                             if path.is_file() and path != index))
    seal = sha(index)
    reader = runpy.run_path(str(out / "readback.py"))
    result = reader["verify_package"](out, seal)
    print(json.dumps({"package": str(out), "seal": seal, "result": result},
                     indent=2, ensure_ascii=False))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("source", "source-manifest", "source-bundle", "forward-patch",
                 "native-kit", "native-config", "native-run", "browser-kit",
                 "browser-config", "browser-run", "browser-stock-run", "build-script",
                 "base-commit", "base-tree", "out"):
        parser.add_argument("--" + name, type=Path if name not in {"base-commit", "base-tree"} else str,
                            required=True)
    parser.add_argument("--failure-record", type=Path)
    parser.add_argument("--prior-evidence", type=Path)
    parser.add_argument("--build-script-sha256", required=True)
    parser.add_argument("--metal-log", type=Path, action="append", required=True)
    package(parser.parse_args())


if __name__ == "__main__":
    main()

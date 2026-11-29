#!/usr/bin/env python3
"""Offline integrity and receipt readback for q99 Tab label evidence."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import runpy
import subprocess
import sys
import tempfile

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


def data(path):
    return json.loads(Path(path).read_text())


def rows(path):
    found, names = {}, []
    for line in Path(path).read_text().splitlines():
        digest, name = line.split("  ", 1)
        rel = PurePosixPath(name)
        need(HEX.fullmatch(digest) and not rel.is_absolute() and ".." not in rel.parts
             and rel.as_posix() == name and name not in found, f"bad manifest row: {name}")
        found[name] = digest
        names.append(name)
    need(names and names == sorted(names), f"empty or unsorted manifest: {path}")
    return found


def inventory(root, index, seal):
    root, index = Path(root).resolve(strict=True), Path(index).resolve(strict=True)
    need(sha(index) == seal, f"manifest digest differs: {index}")
    members = rows(index)
    for name, expected in members.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == expected, f"manifest file differs: {name}")
    actual = {path.relative_to(root).as_posix() for path in root.rglob("*")
              if path.is_file() and path != index}
    need(actual == set(members), "package file inventory differs")
    return members


def verify_source(root, pins):
    source = root / "source"
    manifest, bundle, patch = (source / "source.sha256", source / "source.bundle",
                               source / "forward.patch")
    src = pins["source"]
    need((sha(manifest), sha(bundle), sha(patch))
         == (src["manifest_sha256"], src["bundle_sha256"], src["patch_sha256"]),
         "source evidence hashes differ")
    manifest_rows = rows(manifest)
    need(len(manifest_rows) == src["files"], "source file count differs")
    with tempfile.TemporaryDirectory(prefix="surface-q98-appbar-readback-", dir="/tmp") as temp:
        checkout = Path(temp) / "source"
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", str(bundle), str(checkout)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "bundle", "verify", str(bundle)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach", src["commit"]],
                       check=True, capture_output=True, text=True)
        revision = subprocess.check_output(["git", "-C", str(checkout), "rev-parse",
                                            "HEAD", "HEAD^{tree}"], text=True).splitlines()
        need(revision == [src["commit"], src["tree"]], "bundled source identity differs")
        for name, expected in manifest_rows.items():
            path = checkout / name
            need(path.is_file() and sha(path) == expected, f"source file hash differs: {name}")
        actual = {p.relative_to(checkout).as_posix() for p in checkout.rglob("*")
                  if p.is_file() and ".git" not in p.relative_to(checkout).parts}
        need(actual == set(manifest_rows), "bundled source inventory differs")
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach",
                        src["base_commit"]], check=True, capture_output=True, text=True)
        base_tree = subprocess.check_output(["git", "-C", str(checkout), "rev-parse",
                                             "HEAD^{tree}"], text=True).strip()
        need(base_tree == src["base_tree"], "configured q98 base tree differs")
        subprocess.run(["git", "-C", str(checkout), "apply", "--index", str(patch)],
                       check=True, capture_output=True, text=True)
        need(subprocess.check_output(["git", "-C", str(checkout), "write-tree"],
                                     text=True).strip() == src["tree"],
             "source patch does not recreate the exact candidate tree")
    return len(manifest_rows)


def verify_native(root, pins):
    native = root / "native"
    config, run = native / "config.json", native / "run"
    need(sha(config) == pins["native"]["config_sha256"], "native config hash differs")
    cfg = data(config)
    src = pins["source"]
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"])
         == (src["commit"], src["tree"], src["files"]), "native config source differs")
    binary_manifest = native / "binaries/SHA256SUMS"
    need(sha(binary_manifest) == pins["native"]["binary_manifest_sha256"]
         == cfg["binary_sha256"], "native binary manifest hash differs")
    binary_rows = rows(binary_manifest)
    need(set(binary_rows) == {"surface-devtools", "surface-material-gallery"},
         "native binary manifest inventory differs")
    tools = native / "tools"
    tool_index = tools / "TEMPLATES.sha256"
    need(sha(tool_index) == pins["tools"]["native_manifest_sha256"],
         "native replay tool manifest differs")
    for name, expected in rows(tool_index).items():
        need(sha(tools / name) == expected, f"native replay tool changed: {name}")
    run_index = run / "SHA256SUMS"
    need(sha(run_index) == pins["native"]["archive_sha256"], "native run seal differs")
    inventory(run, run_index, pins["native"]["archive_sha256"])
    sys.path.insert(0, str(tools))
    module = runpy.run_path(str(tools / "tab_label_fitting_native.py"))
    result = module["verify"](run, config, sha(config), sha(run_index), archive=True)
    report = data(run / "report.json")
    need((report["source_commit"], report["source_tree"], report["source_files"],
          report["binary_sha256"]) == (src["commit"], src["tree"], src["files"],
                                       pins["native"]["binary_manifest_sha256"]),
         "native report source or binary pin differs")
    need(result == pins["native"]["result"], "native offline readback differs")
    return result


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
    need(len(summary) == 1 and not failed, f"Metal log failed or has no single summary: {path.name}")
    passed, failed_count, ignored, measured, filtered = map(int, summary[0])
    need(passed == len(names) and failed_count == 0 and ignored == 0
         and measured == 0 and "backend: Metal" in text,
         f"Metal names or result counts differ: {path.name}")
    return {"passed": names, "failed": failed, "ignored": ignored,
            "measured": measured, "filtered_out": filtered}


def verify_build(root, pins):
    build, source = root / "build", pins["source"]
    need((build / "BUILD-COMPLETE").read_text().splitlines()
         == [source["tree"], source["manifest_sha256"]], "build marker differs from exact source")
    need((build / "source-before.log").read_bytes() == (build / "source-after.log").read_bytes(),
         "source changed during stock build")
    stock_index = build / "stock.sha256"
    browser_config = data(root / "browser/config.json")
    native_config = data(root / "native/config.json")
    need(Path(browser_config["build_root"]).resolve() == Path(pins["build"]["original_build_root"]).resolve()
         and Path(browser_config["build_manifest"]).resolve() == Path(pins["build"]["original_stock_manifest"]).resolve()
         and Path(native_config["binary_manifest"]).resolve() == Path(pins["build"]["original_native_manifest"]).resolve()
         and Path(browser_config["source"]).resolve() == Path(pins["source"]["source_path"]).resolve()
         and Path(native_config["source"]).resolve() == Path(pins["source"]["source_path"]).resolve()
         and Path(browser_config["source_manifest"]).resolve() == Path(pins["source"]["manifest_path"]).resolve(),
         "Browser and native configs do not point to the pinned build outputs")
    need(sha(stock_index) == pins["build"]["stock_manifest_sha256"]
         == data(root / "browser/config.json")["build_sha256"], "Browser stock build manifest differs")
    stock = rows(stock_index)
    need(len(stock) == pins["build"]["stock_files"] and "stock/debug/surface-e2e" in stock,
         "stock build inventory differs")
    binary_index = build / "native/SHA256SUMS"
    need(sha(binary_index) == pins["build"]["native_manifest_sha256"]
         == pins["native"]["binary_manifest_sha256"]
         == data(root / "native/config.json")["binary_sha256"], "native binary manifest differs")
    binaries = rows(binary_index)
    need(set(binaries) == {"surface-devtools", "surface-material-gallery"},
         "native binary inventory differs")
    need(set((build / "native").iterdir()) == {binary_index},
         "archived native build should contain only the verified binary manifest")
    gpu_index = build / "gpu.sha256"
    need(sha(gpu_index) == pins["build"]["gpu_manifest_sha256"], "Metal manifest differs")
    gpu = inventory(build / "gpu", gpu_index, pins["build"]["gpu_manifest_sha256"])
    metal = pins["build"]["metal_logs"]
    need({Path(item["name"]).name for item in metal} == {"offscreen.log", "text-selection.log"},
         "the two original Metal log names differ")
    observed, observed_names = {}, []
    for item in metal:
        path = build / "gpu" / item["name"]
        need(sha(path) == item["sha256"] == gpu[item["name"]], f"Metal log differs: {item['name']}")
        results = metal_results(path)
        expected_count, expected_filtered = (16, 8) if path.name == "offscreen.log" else (2, 0)
        need(results == item["results"] and len(results["passed"]) == expected_count
             and results["filtered_out"] == expected_filtered,
             f"Metal results differ: {item['name']}")
        observed_names.extend(results["passed"])
        observed[item["name"]] = results
    need(len(observed_names) == 18 and len(set(observed_names)) == 18
         and sorted(observed_names) == pins["build"]["metal_test_names"],
         "Metal logs do not contain 18 unique named passing tests")
    check_script = build / "workspace-check.sh"
    wasm_commands = re.findall(r"^cap cargo check --locked --target wasm32-unknown-unknown ",
                               check_script.read_text(), re.M)
    need(sha(check_script) == pins["build"]["workspace_check_sha256"]
         and len(wasm_commands) == 3,
         "three workspace Wasm checks are not preserved")
    log_receipts = pins["build"]["workspace_logs"]
    need({item["name"] for item in log_receipts} == {"check.log", "native.log", "web.log"},
         "workspace build log set differs")
    for item in log_receipts:
        path = build / "logs" / item["name"]
        need(sha(path) == item["sha256"], f"workspace log differs: {item['name']}")
        if item["name"] == "check.log":
            totals = test_totals(path)
            check_tail = path.read_text(errors="replace").rsplit("test result:", 1)[-1]
            finished = re.findall(r"^\s*Finished `dev` profile", check_tail, re.M)
            need(totals == item["tests"] and totals["passed"] > 0
                 and len(finished) == len(wasm_commands),
                 "workspace test or Wasm check log differs")
    build_script = build / "build-script.sh"
    script_text = build_script.read_text(errors="replace")
    need(sha(build_script) == pins["build"]["script_sha256"]
         and all(marker in script_text for marker in
                 ("scripts/check.sh", "cargo build", "cargo xtask web build", "scripts/check-gpu.sh")),
         "build script differs or omits required build lanes")
    return {"stock_files": len(stock), "gpu_files": len(gpu), "metal_logs": observed,
            "metal_test_names": sorted(observed_names),
            "workspace_logs": log_receipts, "wasm_checks": 3}


def verify_browser(root, pins):
    browser = root / "browser"
    config, run = browser / "config.json", browser / "run"
    need(sha(config) == pins["browser"]["config_sha256"], "Browser config hash differs")
    tool_index = browser / "tools/TEMPLATES.sha256"
    need(sha(tool_index) == pins["tools"]["browser_manifest_sha256"],
         "Browser tool manifest differs")
    for name, expected in rows(tool_index).items():
        need(sha(browser / "tools" / name) == expected, f"Browser tool changed: {name}")
    cfg, recorded = data(config), pins["browser"]["inputs"]
    source = pins["source"]
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"], cfg["source_sha256"])
         == (source["commit"], source["tree"], source["files"], source["manifest_sha256"]),
         "Browser config source pins differ")
    build_marker = browser / "build/BUILD-COMPLETE"
    build_manifest = browser / "build/stock.sha256"
    need(sha(build_marker) == pins["browser"]["build_marker_sha256"]
         and sha(build_manifest) == pins["browser"]["build_manifest_sha256"]
         and sha(build_manifest) == cfg["build_sha256"]
         and build_marker.read_text().splitlines() == [source["tree"], source["manifest_sha256"]],
         "archived Browser build source marker or manifest differs")
    run_pins = data(run / "pins.json")
    need(run_pins == recorded and run_pins["source_commit"] == source["commit"]
         and run_pins["source_tree"] == source["tree"]
         and run_pins["source_sha256"] == source["manifest_sha256"],
         "Browser run source/build identity differs")
    need((run / "source.sha256").read_bytes() == (root / "source/source.sha256").read_bytes()
         and (run / "stock.sha256").read_bytes() == build_manifest.read_bytes(),
         "Browser source or stock manifest copy differs")
    invocation = data(run / "invocation.json")
    receipt = data(run / "pilot-receipt.json")
    need(sha(run / "invocation.json") == pins["browser"]["invocation_sha256"]
         and sha(run / "pilot-receipt.json") == pins["browser"]["receipt_sha256"]
         and invocation["inputs"] == run_pins and receipt["source"] == run_pins
         and receipt["steps"] == ["M415", "M416"] and receipt["status"] == "PASS",
         "focused Browser receipts differ")
    need(sha(run / "pilot-runner.diff") == receipt["pilot_patch_sha256"]
         == pins["browser"]["pilot_patch_sha256"],
         "focused Browser harness patch differs")
    need(receipt["pilot_runner_sha256"] == pins["browser"]["pilot_runner_sha256"]
         == sha(browser / "tools/pilot_runner.py")
         and receipt["e2e_binary_sha256"] == pins["browser"]["pilot_binary_sha256"]
         == pins["browser"]["inputs"]["runner_sha256"],
         "focused Browser runner or E2E binary pin differs")
    for name, expected in run_pins["verifier_files"].items():
        need(sha(browser / "tools" / name) == expected, f"focused Browser verifier differs: {name}")
    observation = data(run / "headless-window-observation.json")
    need(sha(run / "headless-window-observation.json") == pins["browser"]["window_sha256"]
         and observation["stock_exit"] == 0 and observation["problems"] == []
         and observation["visible_owned_windows"] == []
         and observation["remaining_observed_processes"] == [],
         "Browser window or cleanup evidence differs")
    events = observation["guard_events"]
    ledger_files = sorted((run / "guard-ledger").glob("*.json"))
    ledger = [data(path) for path in ledger_files]
    need(len(events) == 1 and events[0]["role"] == "chrome-primary"
         and events[0]["allowed"] is True and events[0]["argv"].count("--headless=new") == 1
         and sorted(ledger, key=lambda row: row["pid"])
         == sorted(events, key=lambda row: row["pid"]), "headless Chrome guard ledger differs")
    launch = observation["launch_observations"]["chrome-primary"]
    need(launch["samples"] > 0 and len(launch["pids"]) == 1,
         "headless Chrome process samples are missing")
    log = (run / "logs/runner.sanitized.log").read_text(errors="replace")
    steps = re.findall(r"^  \[M(\d+)\]", log, re.M)
    need(steps == ["415", "416"]
         and not re.search(r"/(?:Users|Applications|System|private/tmp|tmp|var/folders)/[^ ]+", log),
         "sanitized Browser log is missing the focused steps or contains local paths")
    need(len(re.findall(r"^browser: Chrome/\d+\.\d+\.\d+\.\d+ \(", log, re.M)) == 1,
         "sanitized Browser log lost its Chrome version")
    support = pins["browser"]["support_logs"]
    expected_logs = {"source-inputs.log", "source-after-build.log", "source-after-browser.log",
                     "stock-inputs.log", "stock-after.log", "pilot-build.log",
                     "pilot-verification.log", "runner.log"}
    need(set(support) == expected_logs, "Browser support log inventory differs")
    for name, item in support.items():
        path = root / item["package_path"]
        content = path.read_text(errors="replace")
        need(path.is_file() and sha(path) == item["package_sha256"]
             and not re.search(r"/(?:Users|Applications|System|private/tmp|tmp|var/folders)/[^ ]+",
                               content),
             f"sanitized Browser support log differs: {name}")
    artifacts = run / "artifacts"
    sys.path.insert(0, str(browser / "tools"))
    reader = runpy.run_path(str(browser / "tools/verify_tab_label_fitting.py"))
    result = reader["verify_tab_label_fitting"](artifacts, receipt["browser"])
    need(result == receipt["tab_label_fitting"]
         and result == pins["browser"]["tab_label_fitting"]
         and result["report_sha256"] == pins["browser"]["tab_label_fitting"]["report_sha256"],
         "independent Tab label Browser pixel readback differs")
    summary = {"steps": [f"M{step}" for step in steps], "tab_label_fitting": result, "chrome_samples":
            observation["launch_observations"]["chrome-primary"]["samples"],
            "visible_windows": 0, "remaining_processes": 0}
    need(summary == pins["browser"]["result"], "Browser summary differs from the sealed pins")
    return summary


def verify_browser_stock(root, pins):
    browser = root / "browser"
    config = browser / "config.json"
    run = browser / "stock-run"
    cfg, record = data(config), pins["browser_stock"]
    inputs = record["inputs"]
    focused = pins["browser"]["inputs"]
    need((cfg["source_commit"], cfg["source_tree"], cfg["source_files"], cfg["source_sha256"],
          cfg["build_sha256"], cfg["runner_sha256"])
         == (pins["source"]["commit"], pins["source"]["tree"], pins["source"]["files"],
             pins["source"]["manifest_sha256"], pins["build"]["stock_manifest_sha256"],
             inputs["runner_sha256"]), "stock Browser config source or build differs")
    need(inputs["source_commit"] == pins["source"]["commit"]
         and inputs["source_tree"] == pins["source"]["tree"]
         and inputs["source_files"] == pins["source"]["files"]
         and inputs["source_sha256"] == pins["source"]["manifest_sha256"]
         and inputs["build_sha256"] == pins["build"]["stock_manifest_sha256"]
         and inputs["config_sha256"] == pins["browser"]["config_sha256"]
         and inputs["web_root"] == focused["web_root"]
         and inputs["source_commit"] == focused["source_commit"]
         and inputs["source_tree"] == focused["source_tree"]
         and inputs["source_sha256"] == focused["source_sha256"],
         "stock Browser input pins differ from the package")
    invocation = data(run / "invocation.json")
    after = data(run / "inputs-after.json")
    receipt = data(run / "verified-tab-label-fitting-stock.json")
    observation = data(run / "headless-window-observation.json")
    need(sha(run / "invocation.json") == record["invocation_sha256"]
         and sha(run / "inputs-after.json") == record["inputs_after_sha256"]
         and sha(run / "verified-tab-label-fitting-stock.json") == record["receipt_sha256"]
         and sha(run / "headless-window-observation.json") == record["window_sha256"]
         and sha(run / "runner.log") == record["runner_log_sha256"],
         "stock Browser original receipt hashes differ")
    need(invocation["inputs"] == inputs and after == inputs,
         "stock Browser invocation or after-build pins changed")
    need(invocation["argv"][0] == cfg["runner"] and invocation["argv"][-1] == "material",
         "stock Browser invocation did not run the pinned Material suite")
    guards = observation["guard_events"]
    ledgers = [data(path) for path in sorted((run / "guard-ledger").glob("*.json"))]
    need(len(guards) == 1 and guards[0]["role"] == "chrome-primary"
         and guards[0]["allowed"] is True
         and sorted(ledgers, key=lambda row: row["pid"]) == sorted(guards, key=lambda row: row["pid"]),
         "stock Browser guard ledger differs")
    for name, expected in record["original_pngs"].items():
        need(sha(run / "artifacts" / name) == expected, f"original M415/M416 PNG differs: {name}")
    report_path = run / "artifacts/browser-material-tab-label-fitting.json"
    need(sha(report_path) == record["original_report_sha256"], "original M415/M416 typed JSON differs")
    tools = browser / "tools"
    sys.path.insert(0, str(tools))
    module = runpy.run_path(str(tools / "browser.py"))
    result = module["verify_run"](run, observation, inputs, Path(record["original_run_path"]))
    need(result == receipt == record["result"] and result["material_steps"] == 415,
         "independent full stock Browser readback differs")
    expected_steps = [str(i) for i in range(1, 417) if i != 23]
    log = (run / "runner.log").read_text(errors="replace")
    steps = re.findall(r"^  \[M(\d+)\]", log, re.M)
    need(steps == expected_steps, "raw suite log is not ordered M1-M416 except M23")
    return {"material_steps": len(steps), "checks": result["checks"],
            "original_report_sha256": sha(report_path),
            "original_pngs": record["original_pngs"],
            "headless_cleanup": "passed"}


def verify_package(root, seal):
    root = Path(root).resolve(strict=True)
    need(HEX.fullmatch(seal or "") and sha(root / "SHA256SUMS") == seal,
         "package seal differs")
    files = inventory(root, root / "SHA256SUMS", seal)
    pins = data(root / "pins.json")
    need(pins["coverage_review"]["status"] == "PENDING_INDEPENDENT_REVIEW"
         and pins["coverage_review"]["coverage_decision"] == "NOT_MADE",
         "coverage status must remain pending and separate")
    review = data(root / "coverage-review.json")
    need(review["coverage_decision"] == "NOT_MADE" and review["completion_claim"] is False
         and review["ledger_update_included"] is False,
         "package includes a coverage or completion claim")
    need(review["candidate_source"] == {"commit": pins["source"]["commit"],
                                        "tree": pins["source"]["tree"]}
         and review["q98_base"] == {"commit": pins["source"]["base_commit"],
                                    "tree": pins["source"]["base_tree"]},
         "coverage review source pins differ")
    failure = review.get("original_failure_record")
    if failure is not None:
        failure_path = root / failure["package_path"]
        need(failure_path.is_file() and sha(failure_path) == failure["sha256"],
             "preserved original failure record differs")
    prior = review.get("prior_evidence_reference")
    if prior is not None:
        prior_path = root / prior["package_path"]
        need(prior_path.is_file() and sha(prior_path) == prior["sha256"],
             "q98 evidence reference differs")
    source_files = verify_source(root, pins)
    build = verify_build(root, pins)
    native = verify_native(root, pins)
    browser = verify_browser(root, pins)
    stock_browser = verify_browser_stock(root, pins)
    return {"files": len(files), "source_files": source_files, "build": build,
            "native": native, "browser": browser, "stock_browser": stock_browser,
            "coverage_decision": "pending independent review",
            "completion_claim": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent)
    parser.add_argument("--seal", required=True)
    args = parser.parse_args()
    print(json.dumps(verify_package(args.root, args.seal), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

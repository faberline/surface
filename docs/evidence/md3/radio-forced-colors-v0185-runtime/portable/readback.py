#!/usr/bin/env python3
"""Offline integrity and visual readback for a portable q85 runtime package."""
import argparse
import gzip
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


def jread(path):
    return json.loads(Path(path).read_text())


def manifest(path, allow_dot_prefix=False):
    found, names = {}, []
    for row in Path(path).read_text().splitlines():
        value, name = row.split("  ", 1)
        if allow_dot_prefix:
            name = name.removeprefix("./")
        rel = PurePosixPath(name)
        need(HEX.fullmatch(value) and rel.as_posix() == name and not rel.is_absolute()
             and ".." not in rel.parts and name not in found, f"bad manifest row: {name}")
        found[name] = value
        names.append(name)
    need(names == sorted(names) and names, f"empty or unsorted manifest: {path}")
    return found


def inventory(root, index, expected):
    root = Path(root).resolve()
    index = Path(index).resolve()
    need(sha(index) == expected, f"manifest seal differs: {index}")
    rows = manifest(index)
    for name, digest in rows.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == digest, f"manifest member differs: {path}")
    actual = {p.relative_to(root).as_posix() for p in root.rglob("*")
              if p.is_file() and p != index}
    need(actual == set(rows), f"manifest inventory differs: {root}")
    return rows


def verify_source(root, pins):
    bundle = root / "source/q85-source.bundle"
    need(sha(bundle) == pins["source"]["bundle_sha256"], "source bundle digest differs")
    with tempfile.TemporaryDirectory(prefix="surface-q85-readback-", dir="/tmp") as tmp:
        checkout = Path(tmp) / "source"
        subprocess.run(["git", "clone", "--quiet", "--no-checkout", str(bundle), str(checkout)],
                       check=True, capture_output=True, text=True)
        subprocess.run(["git", "-C", str(checkout), "switch", "--quiet", "--detach",
                        pins["source"]["commit"]], check=True, capture_output=True, text=True)
        commit, tree = subprocess.check_output(
            ["git", "-C", str(checkout), "rev-parse", "HEAD", "HEAD^{tree}"], text=True).splitlines()
        need((commit, tree) == (pins["source"]["commit"], pins["source"]["tree"]),
             "bundled source commit/tree differs")
        rows = manifest(root / "source/source.sha256")
        need(sha(root / "source/source.sha256") == pins["source"]["manifest_sha256"],
             "source manifest digest differs")
        for name, expected in rows.items():
            path = checkout / name
            need(path.is_file() and sha(path) == expected, f"bundled source file differs: {name}")
        actual = {p.relative_to(checkout).as_posix() for p in checkout.rglob("*")
                  if p.is_file() and ".git" not in p.relative_to(checkout).parts}
        need(actual == set(rows) and len(rows) == pins["source"]["files"],
             "bundled source inventory differs")
    need(sha(root / "source/forward.patch") == pins["source"]["patch_sha256"],
         "forward patch digest differs")
    return len(rows)


def test_totals(path):
    raw = gzip.decompress(Path(path).read_bytes()) if str(path).endswith(".gz") else Path(path).read_bytes()
    text = raw.decode(errors="replace")
    rows = re.findall(r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", text, re.M)
    need(rows and all(state == "ok" and failed == "0" for state, _, failed, _ in rows),
         f"Rust test log failed or has no result: {path}")
    return {"passed": sum(int(passed) for _, passed, _, _ in rows),
            "ignored": sum(int(ignored) for _, _, _, ignored in rows), "sha256": sha(path)}


def verify_build(root, pins):
    build = root / "build"
    need((build / "BUILD-COMPLETE").read_text().splitlines() ==
         [pins["source"]["tree"], pins["source"]["manifest_sha256"]], "build marker differs")
    need((build / "source-before.log").read_bytes() ==
         (build / "source-after.log").read_bytes(), "source changed during build")
    need(sha(build / "stock.sha256") == pins["build"]["stock_manifest_sha256"],
         "stock manifest digest differs")
    stock = manifest(build / "stock.sha256")
    need(sha(build / "native/SHA256SUMS") == pins["build"]["native_manifest_sha256"],
         "native executable manifest differs")
    native = manifest(build / "native/SHA256SUMS")
    need(sha(build / "gpu.sha256") == pins["build"]["gpu_manifest_sha256"],
         "GPU manifest digest differs")
    gpu_rows = manifest(build / "gpu.sha256")
    gpu_logs = []
    for item in pins["build"]["gpu_logs"]:
        path = root / "build/gpu" / item["name"]
        need(sha(path) == item["sha256"] == gpu_rows.get(item["name"]),
             f"Metal log receipt differs: {item['name']}")
        gpu_logs.append(path)
    actual_gpu_logs = {p.relative_to(root / "build/gpu").as_posix()
                       for p in (root / "build/gpu").rglob("*") if p.is_file()}
    need(actual_gpu_logs == {item["name"] for item in pins["build"]["gpu_logs"]},
         "portable GPU payload has an unexpected file")
    need(len(stock) == pins["build"]["stock_files"]
         and len(native) == pins["build"]["native_binary_count"]
         and len(gpu_rows) == pins["build"]["gpu_files"], "build manifest counts differ")
    need(not (root / "build/stock").exists(),
         "portable archive must not include compiled stock binaries")
    check = test_totals(root / "build/logs/check.log")
    metal_logs = [p for p in gpu_logs if p.suffix == ".log"]
    need(metal_logs, "Metal test logs are missing")
    metal = {path.name: test_totals(path) for path in metal_logs}
    need(all(row["passed"] > 0 and row["ignored"] == 0 for row in metal.values()),
         "Metal tests did not run or contain ignored tests")
    need(all("Metal" in path.read_text(errors="replace") for path in metal_logs),
         "Metal backend is not named in the preserved GPU logs")
    build_logs = pins["build"]["build_logs"]
    for item in build_logs:
        need(sha(root / "build/logs" / item["name"]) == item["sha256"],
             f"build log hash differs: {item['name']}")
    return {"check": check, "metal": metal, "stock_manifest_entries": len(stock),
            "native_manifest_entries": len(native), "gpu_manifest_entries": len(gpu_rows),
            "preserved_gpu_logs": len(gpu_logs)}


def verify_native(root, pins):
    config = root / "native/config.json"
    need(sha(config) == pins["native"]["config_sha256"], "native config digest differs")
    nconfig = jread(config)
    need((nconfig["source_commit"], nconfig["source_tree"], nconfig["source_sha256"],
          nconfig["binary_sha256"]) == (pins["source"]["commit"], pins["source"]["tree"],
                                        pins["source"]["manifest_sha256"],
                                        pins["native"]["binary_sha256"]),
         "native config is not tied to packaged source/build")
    tool_dir = root / "native/tools"
    sys.path.insert(0, str(tool_dir))
    native = runpy.run_path(str(tool_dir / "radio_native.py"))
    result = native["verify"](root / "native/run", sha(config), pins["native"]["archive_sha256"])
    need(result == pins["native"]["result"], "native archive readback differs")
    report = jread(root / "native/run/report.json")
    need(report["source_sha256"] == pins["source"]["manifest_sha256"]
         and report["binary_sha256"] == nconfig["binary_sha256"],
         "native receipt source/build pin differs")
    return result


def verify_browser(root, pins):
    config_path = root / "browser/config.json"
    need(sha(config_path) == pins["browser"]["config_sha256"], "Browser config SHA differs")
    config = jread(config_path)
    need((config["source_commit"], config["source_tree"], config["source_sha256"],
          config["source_files"], config["build_sha256"]) == (
             pins["source"]["commit"], pins["source"]["tree"], pins["source"]["manifest_sha256"],
             pins["source"]["files"], pins["build"]["stock_manifest_sha256"]),
         "Browser config source/build pins differ")
    stock = manifest(root / "build/stock.sha256")
    require_runner = config["runner_sha256"]
    need(stock.get("stock/debug/surface-e2e") == require_runner,
         "runner hash is absent from stock manifest")
    run = root / "browser/run"
    invocation = jread(run / "invocation.json")
    input_pins = invocation["inputs"]
    require_same = ((input_pins["source_commit"], input_pins["source_tree"],
                     input_pins["source_sha256"], input_pins["config_sha256"],
                     input_pins["build_sha256"], input_pins["runner_sha256"]),
                    (pins["source"]["commit"], pins["source"]["tree"],
                     pins["source"]["manifest_sha256"], pins["browser"]["config_sha256"],
                     pins["build"]["stock_manifest_sha256"], require_runner))
    need(require_same[0] == require_same[1] and jread(run / "inputs-after.json") == input_pins,
         "Browser invocation inputs changed")
    for name, key in (("browser.py", "verifier_sha256"),
                      ("verify_radio_contrast.py", "radio_reader_sha256"),
                      ("verify_snackbar_motion.py", "snackbar_reader_sha256"),
                      ("evidence_common.py", "common_helper_sha256"),
                      ("observe-focused-original.py", "guard_sha256")):
        need(sha(root / "browser/tools" / name) == input_pins[key],
             f"Browser verifier source differs: {name}")
    need(jread(run / "verified-radio-stock.json") == pins["browser"]["result"],
         "saved Browser receipt differs")
    ledgers = [jread(path) for path in sorted((run / "guard-ledger").glob("*.json"))]
    window = jread(run / "headless-window-observation.json")
    need(sorted(ledgers, key=lambda row: row["pid"]) ==
         sorted(window["guard_events"], key=lambda row: row["pid"]),
         "Chrome guard ledgers differ from window/process observation")
    sys.path.insert(0, str(root / "browser/tools"))
    browser = runpy.run_path(str(root / "browser/tools/browser.py"))
    result = browser["verify_run"](run, window, input_pins,
                                   Path(pins["browser"]["original_run_root"]))
    need(result == pins["browser"]["result"] and result["material_steps"] == 392,
         "full stock Browser readback differs")
    need(result["radio_contrast"]["selected_item"] == pins["browser"]["result"]["radio_contrast"]["selected_item"],
         "Radio selected-item result differs")
    return result


def verify_pilot(root, pins):
    pilot = root / "pilot/run"
    original_manifest_path = pilot / "original-SHA256SUMS"
    need(sha(original_manifest_path) == pins["pilot"]["archive_sha256"],
         "focused pilot original archive seal differs")
    original_rows = manifest(original_manifest_path, allow_dot_prefix=True)
    need(len(original_rows) == pins["pilot"]["archive_files"],
         "focused pilot original archive inventory differs")
    for path in pilot.rglob("*"):
        if not path.is_file() or path == original_manifest_path:
            continue
        relative = path.relative_to(pilot).as_posix()
        need(relative in original_rows and sha(path) == original_rows[relative],
             f"staged pilot input is not an original sealed member: {relative}")
    receipt_path = pilot / "pilot-receipt.json"
    need(sha(receipt_path) == pins["pilot"]["receipt_sha256"], "pilot receipt digest differs")
    receipt = jread(receipt_path)
    pilot_pins = jread(pilot / "pins.json")
    need(sha(pilot / "source.sha256") == pins["source"]["manifest_sha256"]
         and sha(pilot / "stock.sha256") == pins["build"]["stock_manifest_sha256"]
         and pilot_pins["source_sha256"] == pins["source"]["manifest_sha256"]
         and pilot_pins["stock_manifest_sha256"] == pins["build"]["stock_manifest_sha256"]
         and pilot_pins["runner_sha256"] == original_rows["surface-e2e"]
         and pilot_pins["runner_sha256"] == receipt["e2e_binary_sha256"],
         "focused pilot manifest pins differ")
    log = (pilot / "runner.log").read_text()
    steps = re.findall(r"^  \[(M\d+)\]", log, re.M)
    need(steps == ["M282", "M283", "M284", "M285", "M393"]
         and receipt["steps"] == steps and receipt["status"] == "PASS"
         and re.findall(r"^case material \.\.\. ok \(5 steps, (\d+) checks,", log, re.M)
         == [str(receipt["checks"])],
         "focused pilot step receipt differs")
    versions = re.findall(r"^browser: (Chrome/\d+\.\d+\.\d+\.\d+) \(", log, re.M)
    need(len(versions) == 1, "focused Chrome version is missing")
    tool_dir = root / "pilot/tools"
    for path in tool_dir.iterdir():
        need(sha(path) == original_rows[path.name], f"focused reader differs: {path.name}")
    sys.path.insert(0, str(tool_dir))
    sys.modules.pop("evidence_common", None)
    reader = runpy.run_path(str(tool_dir / "verify_radio_contrast.py"))
    paint = reader["verify_radio"](pilot / "artifacts", versions[0])
    need(paint == receipt["radio_contrast"] == pins["pilot"]["result"],
         "focused pilot PNG readback differs")
    observation = jread(pilot / "headless-window-observation.json")
    need(observation["stock_exit"] == 0 and observation["problems"] == []
         and observation["visible_owned_windows"] == []
         and observation["remaining_observed_processes"] == [],
         "focused pilot Chrome cleanup differs")
    need(receipt["source"]["source_commit"] == pins["source"]["commit"]
         and receipt["source"]["source_tree"] == pins["source"]["tree"]
         and receipt["source"]["source_sha256"] == pins["source"]["manifest_sha256"],
         "focused pilot source pins differ")
    need(receipt["pilot_runner_sha256"] == sha(tool_dir / "pilot_runner.py")
         and receipt["pilot_patch_sha256"] == sha(pilot / "pilot-runner.diff")
         and receipt["report_sha256"] == sha(pilot / "artifacts/browser-material-radio-forced.json"),
         "focused pilot code or report receipt differs")
    return paint


def verify_payload(root):
    root = Path(root).resolve()
    pins = jread(root / "pins.json")
    source_count = verify_source(root, pins)
    build = verify_build(root, pins)
    native = verify_native(root, pins)
    browser = verify_browser(root, pins)
    pilot = verify_pilot(root, pins)
    stock_radio = browser["radio_contrast"]
    need((stock_radio["selected_item"], stock_radio["disabled_text"], stock_radio["selection"],
          stock_radio["mode_after_reset"], stock_radio["paint"])
         == (pilot["selected_item"], pilot["disabled_text"], pilot["selection"],
             pilot["mode_after_reset"], pilot["paint"]),
         "stock and focused Radio receipts differ")
    focused = {}
    for item in pins["focused_logs"]:
        path = root / "focused" / item["name"]
        need(sha(path) == item["sha256"], f"focused log digest differs: {item['name']}")
        focused[item["name"]] = item["sha256"]
    return {"source_files": source_count, "build": build, "native": native,
            "browser": browser, "focused_radio_pilot": pilot, "focused_logs": focused,
            "compiled_binaries_included": False}


def verify_package(root, seal):
    root = Path(root).resolve(strict=True)
    need(HEX.fullmatch(seal or "") and sha(root / "SHA256SUMS") == seal,
         "package seal differs")
    count = len(inventory(root, root / "SHA256SUMS", seal))
    return {"files": count, "summary": verify_payload(root)}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--root", type=Path, default=Path(__file__).resolve().parent)
    p.add_argument("--seal", required=True)
    args = p.parse_args()
    print(json.dumps(verify_package(args.root, args.seal), indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()

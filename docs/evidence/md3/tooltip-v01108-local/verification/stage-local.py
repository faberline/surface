#!/usr/bin/env python3
"""Verify and stage exact Tooltip local evidence without launching apps."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
KIT = ROOT / "tooltip-audit"
RECEIPTS = ROOT / "receipts"
PRIVATE_STITCH = RECEIPTS / "stitch-tooltip-persistence-live-saved.json"
STEPS = ["M460", "M461"]


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read(path):
    return json.loads(Path(path).read_text())


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args], text=True
    ).strip()


def copy(source, dest):
    source, dest = Path(source), Path(dest)
    need(source.is_file() and not source.is_symlink(), "missing or unsafe file: " + str(source))
    dest.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, dest)


def verify_sums(root):
    root = Path(root).resolve(strict=True)
    rows = {}
    for line in (root / "SHA256SUMS").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        need(match is not None, "malformed evidence checksum row")
        name = match[2]
        rel = PurePosixPath(name)
        path = root.joinpath(*rel.parts)
        need(not rel.is_absolute() and ".." not in rel.parts and "\\" not in name
             and name not in rows and path.is_file() and not path.is_symlink()
             and path.resolve().is_relative_to(root) and sha(path) == match[1],
             "unsafe or changed evidence file: " + name)
        rows[name] = match[1]
    actual = {item.relative_to(root).as_posix() for item in root.rglob("*")
              if item.is_file() and item != root / "SHA256SUMS"}
    need(rows and set(rows) == actual, "evidence checksum inventory differs")


def replay(script, *args):
    value = json.loads(subprocess.check_output(
        [sys.executable, "-E", "-B", str(script), *map(str, args)]
    ))
    need(value.get("status") == "PASS", "reader failed: " + script.name)
    return value


def identity(obj):
    return tuple(obj[key] for key in ("candidate", "tree", "parent", "manifest_sha256"))


def manifest_rows(source, manifest, pin):
    need(sha(manifest) == pin["manifest_sha256"], "source manifest digest differs")
    rows = {}
    for line in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        need(match is not None, "malformed source manifest row")
        name = match[2]
        rel = PurePosixPath(name)
        path = source.joinpath(*rel.parts)
        need(not rel.is_absolute() and ".." not in rel.parts and "\\" not in name
             and name not in rows and path.is_file() and not path.is_symlink()
             and path.resolve().is_relative_to(source) and sha(path) == match[1],
             "source mismatch: " + name)
        rows[name] = match[1]
    tracked = sorted(filter(None, git(source, "ls-files", "-z").split("\0")))
    need(len(rows) == pin["source_files"] == 799 and sorted(rows) == tracked,
         "source manifest does not cover all 799 tracked files")
    return rows


def registry(source):
    text = source.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    return re.findall(r'"(M[0-9]+)"', text)


def private_design_values(receipt):
    """Return private design identifiers and content hashes for a byte scan."""
    values = set()
    key_words = ("project", "screen", "route", "title", "html_sha", "screenshot_sha",
                 "design_id", "file_id", "asset_id")

    def visit(value, key=""):
        if isinstance(value, dict):
            for child_key, child in value.items():
                visit(child, str(child_key).lower())
        elif isinstance(value, list):
            for child in value:
                visit(child, key)
        elif isinstance(value, str) and any(word in key for word in key_words):
            if len(value) >= 8:
                values.add(value.encode("utf-8"))

    visit(receipt)
    return values


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "pin", "manifest", "build", "browser", "browser-runner",
                "native", "motion", "motion-build", "gpu", "out"):
        parser.add_argument("--" + key, type=Path, required=True)
    args = parser.parse_args()
    for key in ("source", "pin", "manifest", "build", "browser", "browser_runner",
                "native", "motion", "motion_build", "gpu"):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    out = args.out.resolve()
    need(out.parent == RECEIPTS and out.name.startswith("tooltip-") and not out.exists(),
         "choose a fresh Tooltip receipt output")
    need(args.source.parent == ROOT and args.pin.parent == args.manifest.parent == RECEIPTS,
         "source or private preparation receipt path differs")

    pin = read(args.pin)
    ident = identity(pin)
    need(all(re.fullmatch(r"[0-9a-f]{40}", value) for value in ident[:3])
         and re.fullmatch(r"[0-9a-f]{64}", ident[3])
         and pin.get("runtime") == "NOT_RUN" and pin.get("source_files") == 799
         and pin.get("material_steps") == 455 and pin.get("changed_paths")
         and pin.get("branch") == f"codex/tooltip-v{pin['version'].replace('.', '')}",
         "Tooltip preparation identity differs")
    need(git(args.source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
         == [ident[0], ident[1], ident[2]]
         and git(args.source, "branch", "--show-current") == pin["branch"]
         and not git(args.source, "status", "--porcelain", "--untracked-files=all")
         and git(args.source, "diff", "--name-only", ident[2], ident[0]).splitlines()
         == sorted(pin["changed_paths"]), "exact clean Tooltip candidate differs")
    rows = manifest_rows(args.source, args.manifest, pin)
    prior = registry(git(args.source, "show", ident[2] + ":e2e/src/material.rs"))
    steps = registry((args.source / "e2e/src/material.rs").read_text())
    need(len(prior) == len(set(prior)) == 453 and steps == prior + STEPS
         and len(steps) == len(set(steps)) == pin["material_steps"],
         "Tooltip suite is not exact parent plus ordered M460/M461")

    build = read(args.build / "build.json")
    need(build["status"] == "PASS" and build["mode"] == "stock" and identity(build) == ident
         and build["branch"] == pin["branch"] and build["version"] == pin["version"]
         and build["source_files"] == 799 and build["material_steps"] == 455,
         "stock build identity differs")
    need((args.build / "source-before.sha256").read_bytes() == args.manifest.read_bytes()
         == (args.build / "source-after.sha256").read_bytes(), "stock build source seals differ")
    need((args.build / "build-pins/BUILD-COMPLETE").read_text().splitlines()
         == [ident[1], ident[3]], "stock build completion seal differs")
    log = (args.build / "check.log").read_text(errors="replace")
    suites = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored", log)
    need(suites and "provenance:" in log
         and all(status == "ok" and failed == "0" for status, _, failed, _ in suites),
         "stock Rust/provenance checks did not pass")

    runner = read(args.browser_runner / "pins.json")
    need(runner.get("mode") == "tooltip-exact"
         and (runner["candidate"], runner["tree"], runner["parent"],
              runner["source_manifest_sha256"]) == ident
         and runner["source_files"] == 799 and runner["material_steps"] == steps
         and runner.get("receipt_sha256") == sha(args.pin)
         and set(runner["files"]) == {"observer.py", "run_browser.py", "runtime_common.py", "source.sha256"}
         and all(sha(args.browser_runner / name) == digest
                 for name, digest in runner["files"].items())
         and sha(args.browser_runner / "source.sha256") == ident[3],
         "exact Browser runner pins differ")
    obs = read(args.browser / "headless-window-observation.json")
    inputs = obs["inputs"]
    need((inputs["source_commit"], inputs["source_tree"], inputs["source_parent"],
          inputs["source_manifest_sha256"], inputs["source_files"])
         == (*ident, 799) and read(args.browser / "inputs-after.json") == inputs,
         "Browser source identity differs")
    need(inputs["build_complete_sha256"] == sha(args.build / "build-pins/BUILD-COMPLETE")
         and inputs["native_manifest_sha256"] == sha(args.build / "build-pins/native.sha256")
         and inputs["stock_manifest_sha256"] == sha(args.build / "build-pins/stock.sha256"),
         "Browser build seals differ")
    need(obs.get("status") == "PASS" and obs.get("case_pass") is True
         and not obs.get("problems") and obs.get("actual_steps") == steps
         and obs.get("actual_step_count") == 455 and obs.get("checks", 0) > 0
         and obs.get("window_samples", 0) > 0 and obs.get("chrome_primary_samples", 0) > 0
         and not obs.get("visible_owned_windows") and not obs.get("remaining_observed_processes")
         and len(obs.get("guard_events", [])) == 1 and obs["guard_events"][0].get("allowed"),
         "Browser window/process guard differs")
    browser_reader = replay(KIT / "verify-browser-persistence.py", args.browser / "artifacts")

    # Check the complete saved Page/CLI/MCP checksum inventory and process guards.
    verify_sums(args.native)
    native = read(args.native / "report.json")
    npins = native["pins"]
    need((npins["commit"], npins["tree"], npins["parent"], npins["source_manifest_sha256"],
          npins["source_files"]) == (*ident, 799), "native source identity differs")
    binaries = dict(line.split() for line in (args.build / "build-pins/native.sha256").read_text().splitlines())
    need(binaries.get(npins["gallery_sha256"]) == "surface-material-gallery"
         and binaries.get(npins["cli_sha256"]) == "surface-devtools", "native binaries differ")
    expected_profiles = {"wide-light", "compact-dark-rtl-200"}
    cases = native.get("cases", [])
    need({case["profile"] for case in cases} == expected_profiles and len(cases) == 2,
         "native profile set differs")
    for case in cases:
        need(case.get("window_samples") and not any(case["window_samples"])
             and not case.get("window_errors") and case.get("process_exited") is True
             and set(case.get("captures", {}))
             == {"plain", "rich", "focus_outside", "escape", "action"},
             "native guard or capture set differs")
        for shot in case["captures"].values():
            saved = shot.get("shot", {})
            paths = saved.get("transport_pngs", {})
            need(set(paths) == {"Page.screenshot", "CLI", "MCP"}
                 and all(item["sha256"] == saved["sha256"]
                         and sha(args.native / case["profile"] / item["name"]) == item["sha256"]
                         for item in paths.values()), "native PNG transports differ")

    direct_pins = read(args.motion_build / "build.json")
    need(direct_pins["status"] == "PASS" and direct_pins["mode"] == "motion"
         and identity(direct_pins) == ident and direct_pins["branch"] == pin["branch"]
         and direct_pins["source_files"] == 799
         and (args.motion_build / "source-before.sha256").read_bytes() == args.manifest.read_bytes()
         == (args.motion_build / "source-after.sha256").read_bytes()
         and sha(args.motion_build / "src/main.rs") == direct_pins["fixture_source_sha256"],
         "direct-motion source or fixture pin differs")
    guard_path = args.motion.with_name(args.motion.name + "-guard.json")
    guard = read(guard_path)
    binary_sha = direct_pins["binary_sha256"]
    need(re.fullmatch(r"[0-9a-f]{64}", binary_sha) and guard["binary_sha256"] == binary_sha
         and guard["binary_sha256_after"] == binary_sha and guard["status"] == 0
         and guard.get("samples") and not any(guard["samples"]) and not guard.get("errors")
         and not guard.get("visible_owned_windows") and not guard.get("remaining_observed_processes")
         and guard.get("observer_sha256") == sha(ROOT / "trace-tools/extended-fab/browser/tools/observer.py"),
         "direct-motion zero-window guard differs")
    direct_reader = replay(KIT / "verify-direct-motion.py", "--out", args.motion,
                           "--guard", guard_path, "--binary-sha256", binary_sha)
    direct = read(args.motion / "report.json")
    binary = Path(direct_pins["binary"]).resolve(strict=True)
    fixture_paths = {"Cargo.toml", "Cargo.lock", "seed.Cargo.lock", "src/main.rs"}
    fixture_rows = {}
    for line in (args.motion_build / "fixture.sha256").read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        need(match is not None and match[2] not in fixture_rows, "bad direct fixture seal")
        fixture_rows[match[2]] = match[1]
        fixture_file = args.motion_build / match[2]
        need(fixture_file.is_file() and not fixture_file.is_symlink()
             and sha(fixture_file) == match[1], "direct fixture file differs: " + match[2])
    need(set(fixture_rows) == fixture_paths
         and (args.motion_build / "seed.Cargo.lock").read_bytes()
         == (args.source / "Cargo.lock").read_bytes(), "direct motion lock provenance differs")
    fixture_manifest = tomllib.loads((args.motion_build / "Cargo.toml").read_text())
    need(fixture_manifest["package"]["name"] == "surface-tooltip-motion-actual-probe"
         and set(fixture_manifest["dependencies"]) == {
             "surface-app", "surface-material-gallery", "surface-wgpu", "wgpu", "png", "pollster", "serde_json"}
         and direct_pins.get("workspace_dependencies_pinned", 0) > 0,
         "direct motion dependency lock differs")
    need(len(direct.get("frames", [])) == 32 and "backend: Metal" in direct.get("adapter", "")
         and direct_reader.get("status") == "PASS"
         and binary.is_relative_to(Path("/tmp/cargo-target").resolve()) and sha(binary) == binary_sha,
         "direct-motion Metal evidence differs")

    gpu_spec = importlib.util.spec_from_file_location("bottom_stage", ROOT / "bottom-sheet-audit/stage-local.py")
    gpu_helper = importlib.util.module_from_spec(gpu_spec)
    gpu_spec.loader.exec_module(gpu_helper)
    gpu_result = gpu_helper.verify_gpu(args.gpu, pin, args.pin, ident, args.source)

    # Keep private preparation/runner receipts out of the public archive.
    private_receipt = read(PRIVATE_STITCH)
    need(sha(PRIVATE_STITCH) == pin["stitch_receipt_sha256"], "private design receipt differs")
    forbidden = private_design_values(private_receipt)
    forbidden.add(pin["stitch_receipt_sha256"].encode())
    forbidden.add(sha(args.pin).encode())
    need(forbidden, "private design values were not found for leak scan")
    out.mkdir(mode=0o700)
    artifacts = args.browser / "artifacts"
    browser_files = [item for item in artifacts.iterdir() if item.is_file() and not item.is_symlink()
                     and ((item.name.startswith("browser-material-tooltip") and item.suffix == ".json")
                          or (item.name.startswith("material-tooltip-") and item.suffix == ".png"))]
    need({item.name for item in browser_files if item.suffix == ".json"}
         == {"browser-material-tooltip.json", "browser-material-tooltip-motion.json",
             "browser-material-tooltip-persistence.json"}
         and any(item.suffix == ".png" for item in browser_files), "Tooltip Browser originals missing")
    for item in browser_files:
        copy(item, out / "browser/artifacts" / item.name)
    for name in ("runner.log", "headless-window-observation.json", "inputs-after.json"):
        copy(args.browser / name, out / "browser" / name)
    (out / "browser/independent.json").write_text(
        json.dumps(browser_reader, indent=2, ensure_ascii=False) + "\n")
    # Archive runner code and source manifest. Deliberately omit pins.json and the private
    # candidate receipt; their hashes can encode the private design receipt.
    for name in ("observer.py", "run_browser.py", "runtime_common.py", "source.sha256"):
        copy(args.browser_runner / name, out / "verification/browser-runner" / name)
    public_runner = {key: runner[key] for key in (
        "mode", "candidate", "tree", "parent", "source_manifest_sha256", "source_files",
        "material_steps", "files", "template_pins_sha256") if key in runner}
    (out / "verification/browser-runner/pins-public.json").write_text(
        json.dumps(public_runner, indent=2) + "\n")
    for item in args.native.rglob("*"):
        if item.is_file() and not item.is_symlink():
            copy(item, out / "native" / item.relative_to(args.native))
    for name in ("build.json", "commands.jsonl", "check.log", "native-build.log", "web-build.log",
                 "source-before.sha256", "source-after.sha256", "build-pins/BUILD-COMPLETE",
                 "build-pins/native.sha256", "build-pins/stock.sha256"):
        copy(args.build / name, out / "build" / name)
    copy(args.manifest, out / "build/source.sha256")
    for item in args.motion.iterdir():
        if item.is_file() and (item.suffix == ".png" or item.name == "report.json"):
            copy(item, out / "direct-motion" / item.name)
    copy(guard_path, out / "direct-motion/guard.json")
    copy(args.motion.with_name(args.motion.name + "-guard.log"), out / "direct-motion/guard.log")
    copy(KIT / "guard-direct.py", out / "verification/guard-direct.py")
    (out / "direct-motion/independent.json").write_text(
        json.dumps(direct_reader, indent=2) + "\n")
    for name in ("build.json", "commands.jsonl", "build.log", "metadata.log", "fixture.sha256",
                 "Cargo.toml", "Cargo.lock", "seed.Cargo.lock", "src/main.rs",
                 "source-before.sha256", "source-after.sha256"):
        copy(args.motion_build / name, out / "direct-motion/build" / name)
    for item in args.gpu.rglob("*"):
        if item.is_file() and not item.is_symlink() and item.name not in {"source-pin.json", "SHA256SUMS"}:
            copy(item, out / "gpu" / item.relative_to(args.gpu))
    gpu_pin = read(args.gpu / "source-pin.json")
    public_gpu_pin = {key: gpu_pin[key] for key in (
        "identity", "source_manifest_sha256", "target", "command", "gpu_commands")}
    (out / "gpu/source-pin-public.json").write_text(json.dumps(public_gpu_pin, indent=2) + "\n")
    for path in (ROOT / "trace-tools/run-surface-gpu.py",
                 ROOT / "trace-tools/extended-fab/browser/tools/observer.py"):
        copy(path, out / "verification/gpu" / path.name)
    for name in ("build-exact.py", "run-native.py",
                 "verify-browser-persistence.py", "verify-direct-motion.py", "stage-local.py",
                 "direct-motion.rs"):
        copy(KIT / name, out / "verification" / name)
    safe = {key: pin[key] for key in (
        "candidate", "tree", "parent", "manifest_sha256", "source_files", "material_steps", "version")}
    (out / "build/preparation.json").write_text(json.dumps(safe, indent=2) + "\n")
    public_receipt = {
        "status": "PASS", "source": safe, "rust_suites": len(suites),
        "browser": {"steps": 455, "checks": obs["checks"], "persistence_reader": "PASS"},
        "native_profiles": sorted(expected_profiles), "native_transport_parity": True,
        "direct_motion_frames": 32, "direct_motion_reader": "PASS", "gpu": gpu_result,
        "limits": ["physical touch and spoken screen-reader output did not run",
                   "headless and saved-file readers do not replace user-device validation"],
    }
    (out / "receipts.json").write_text(json.dumps(public_receipt, indent=2, ensure_ascii=False) + "\n")
    files = sorted(item for item in out.rglob("*") if item.is_file())
    for item in files:
        data = item.read_bytes()
        relative = item.relative_to(out).as_posix()
        need(not any(value in data or value in relative.encode() for value in forbidden),
             "private design value found in staged archive")
    (out / "SHA256SUMS").write_text("".join(
        f"{sha(item)}  {item.relative_to(out).as_posix()}\n" for item in files))
    print(json.dumps({"status": "PASS", "out": str(out), "files": len(files),
                      "archive_sha256": sha(out / "SHA256SUMS")}))


if __name__ == "__main__":
    main()

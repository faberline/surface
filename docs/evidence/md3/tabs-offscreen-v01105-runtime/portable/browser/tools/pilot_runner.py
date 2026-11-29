#!/usr/bin/env python3
"""Run and independently check Tabs accessibility with M415 and M416 in headless Chrome."""
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import sys
from time import monotonic, sleep

root = Path(os.environ["SURFACE_PILOT_ROOT"]).resolve(strict=True)
sys.path.insert(0, str(root))
observer_code = runpy.run_path(str(root / "observe-focused-original.py"))
from evidence_common import digest as sha, require
from verify_tab_label_fitting import REPORT, verify_tab_label_fitting
from read_tabs_ax import read_proof as read_tabs_ax
chrome = observer_code["CHROME"].resolve(strict=True)
require(chrome == Path(os.environ["SURFACE_PILOT_CHROME"]).resolve(strict=True),
        "Chrome path differs from the supplied input pin")
timeout = int(os.environ.get("SURFACE_PILOT_TIMEOUT", "1800"))
require(sys.platform == "darwin" and os.access(chrome, os.X_OK), "requires pinned macOS Chrome")
require(timeout > 0, "timeout must be positive")
pins = json.loads((root / "pins.json").read_text())
require(pins["source_sha256"] == os.environ["SURFACE_PILOT_SOURCE_SHA"],
        "source manifest pin differs from the shell preflight")
require(pins["stock_manifest_sha256"] == os.environ["SURFACE_PILOT_STOCK_SHA"],
        "stock Web pin differs from the shell preflight")
require(pins["web_root"] == os.environ["SURFACE_PILOT_WEB_ROOT"],
        "stock Web root differs from the shell preflight")
require(pins["runner_sha256"] == sha(root / "surface-e2e"),
        "focused E2E binary differs from the shell preflight")
for name, expected in pins["verifier_files"].items():
    require(sha(root / name) == expected, f"verifier helper changed: {name}")

guard = root / "guards" / "chrome"
command_prefix = [sys.executable, "-B", str(root / "observe-focused-original.py"),
                  "__guard", "chrome", str(chrome)]
guard.write_text("#!/bin/sh\nexec " + shlex.join(command_prefix) + ' "$@"\n')
guard.chmod(0o700)
command = [str(root / "surface-e2e"), "--chrome", str(guard),
           "--chrome-arg", "--disable-updater-scheduler",
           "--web-root", os.environ["SURFACE_PILOT_WEB_ROOT"],
           "--artifacts", str(root / "artifacts"), "material"]

private_root = observer_code["PRIVATE_ROOT"]
jet_marker = observer_code["JET_MARKER"]
removed = {"DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "SURFACE_CHROME",
           "SURFACE_CHROME_ARGS", "CHROME_PATH", "SURFACE_BRIDGE_SESSION",
           "SURFACE_DEVTOOLS_SESSION", jet_marker, "SURFACE_TABS_AX_PILOT"}
removed.add("SURFACE_PILOT_CHROME")
env = {key: value for key, value in os.environ.items() if key not in removed}
env.update({"TMPDIR": str(root / "tmp"), private_root: str(root),
            "SURFACE_TABS_AX_PILOT": "1"})
invocation = {"argv": command, "suite_arguments": ["material"],
              "expected_steps": ["M415", "M416"], "inputs": pins,
             "pilot_runner_sha256": sha(root / "pilot_runner.py"),
             "e2e_binary_sha256": sha(root / "surface-e2e")}
(root / "invocation.json").write_text(json.dumps(invocation, indent=2) + "\n")

windows = observer_code["WindowOwners"]()
with (root / "runner.log").open("xb") as log:
    leader = subprocess.Popen(command, cwd=root, env=env, start_new_session=True,
                              stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
    observer = observer_code["Observer"](root, windows, Path("/usr/bin/false"), chrome, leader.pid)
    deadline = monotonic() + timeout
    problems, owned = [], {}
    try:
        while leader.poll() is None:
            owned = observer.sample()
            if observer.visible or any(not event["allowed"] for event in observer.guards.values()):
                problems.append("visible owned window or rejected pre-exec guard")
                break
            if monotonic() >= deadline:
                problems.append("Browser pilot timed out")
                break
            sleep(0.05)
        if problems:
            observer_code["terminate_owned"](leader, owned)
        owned = observer.sample()
        cleanup_deadline = monotonic() + 8
        while owned and monotonic() < cleanup_deadline:
            sleep(0.1)
            owned = observer.sample()
        if owned:
            problems.append("owned process survived cleanup grace")
    finally:
        if leader.poll() is None or owned:
            observer_code["terminate_owned"](leader, owned)
        try:
            exit_status = leader.wait(timeout=8)
        except subprocess.TimeoutExpired:
            leader.kill()
            exit_status = leader.wait(timeout=5)
            problems.append("runner needed forceful cleanup")
        observation = observer.report(exit_status, observer.sample(), problems)
        (root / "headless-window-observation.json").write_text(
            json.dumps(observation, indent=2) + "\n")

log_text = (root / "runner.log").read_text()
require(exit_status == 0 and not problems, "pilot run or cleanup failed; inspect runner and window receipts")
require(re.findall(r"^case (\S+) \.\.\.$", log_text, re.M) == ["material"],
        "expected exactly one Material suite")
steps = re.findall(r"^  \[M(\d+)\]", log_text, re.M)
require(steps == ["415", "416"], f"unexpected focused steps: {steps}")
summary = re.findall(r"^case material \.\.\. ok \((\d+) steps, (\d+) checks,", log_text, re.M)
require(len(summary) == 1 and summary[0][0] == "2", "both Tabs accessibility steps must pass")
checks = int(summary[0][1])
require(re.findall(r"^e2e result: 1 passed; 0 failed; (\d+) checks;", log_text, re.M)
        == [str(checks)], "E2E result does not match the two-step case")

versions = re.findall(r"^browser: (Chrome/\d+\.\d+\.\d+\.\d+) \(", log_text, re.M)
require(len(versions) == 1, "raw runner did not report exactly one Chrome version")

artifacts = root / "artifacts"
report_path = artifacts / REPORT
tab_label_fitting = verify_tab_label_fitting(artifacts, versions[0])
tabs_ax = read_tabs_ax(report_path)
require(tabs_ax["browser"] == versions[0], "Tabs accessibility Browser differs")

window = observation
require(window["stock_exit"] == 0 and not window["problems"]
        and not window["visible_owned_windows"] and not window["remaining_observed_processes"],
        "headless window or process cleanup check failed")
guards = window["guard_events"]
require(len(guards) == 1 and guards[0]["role"] == "chrome-primary" and guards[0]["allowed"]
        and guards[0]["argv"].count("--headless=new") == 1,
        "expected exactly one guarded headless Chrome process")
chrome_sample = window["launch_observations"]["chrome-primary"]
require(chrome_sample["samples"] > 0 and len(chrome_sample["pids"]) == 1,
        "Chrome process was not independently observed")

receipt = {
    "status": "PASS",
    "source": pins,
    "steps": ["M415", "M416"],
    "checks": checks,
    "browser": versions[0],
    "tab_label_fitting": tab_label_fitting, "tabs_ax": tabs_ax,
    "headless_window": {
        "chrome_samples": chrome_sample["samples"],
        "visible_owned_windows": window["visible_owned_windows"],
        "remaining_observed_processes": window["remaining_observed_processes"],
    },
    "pilot_runner_sha256": sha(root / "pilot_runner.py"),
    "e2e_binary_sha256": sha(root / "surface-e2e"),
    "pilot_patch_sha256": sha(root / "pilot-runner.diff"),
    "report_sha256": sha(report_path),
}
(root / "pilot-receipt.json").write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + "\n")
print(json.dumps({"status": "PASS", "receipt": str(root / "pilot-receipt.json"),
                  "steps": receipt["steps"], "checks": checks, "tab_label_fitting": tab_label_fitting, "tabs_ax": tabs_ax},
                 indent=2, ensure_ascii=False))


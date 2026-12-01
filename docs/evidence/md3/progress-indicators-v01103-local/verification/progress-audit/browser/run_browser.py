#!/usr/bin/env python3
"""Run all 437 Material steps in one guarded headless Chrome process."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import signal
import subprocess
import sys
from time import monotonic, sleep

from runtime_common import browser_inputs, common_binary_args, common_source_args
from runtime_common import digest, require, verify_browser_inputs, write_json

HERE = Path(__file__).resolve().parent
OBSERVER_FILE = HERE.parents[1] / "trace-tools/extended-fab/browser/tools/observer.py"
spec = importlib.util.spec_from_file_location("surface_evidence_observer", OBSERVER_FILE)
observer_module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(observer_module)


def process_rows():
    output = subprocess.check_output(
        ["/bin/ps", "-axww", "-o", "pid=,ppid=,pgid=,lstart=,command="], text=True,
    )
    rows = {}
    for line in output.splitlines():
        columns = line.split(None, 8)
        if len(columns) == 9:
            rows[int(columns[0])] = {
                "ppid": int(columns[1]), "pgid": int(columns[2]),
                "start": " ".join(columns[3:8]), "command": columns[8],
            }
    return rows


def descendants(rows, root):
    owned = {root}
    changed = True
    while changed:
        changed = False
        for pid, row in rows.items():
            if row["ppid"] in owned and pid not in owned:
                owned.add(pid)
                changed = True
    owned.update(pid for pid, row in rows.items() if row["pgid"] == root)
    return owned


def chrome_guard(chrome, out, argv):
    out = Path(out).resolve(strict=True)
    expected = chrome.resolve(strict=True)
    flags = [x for x in argv if x == "--headless" or x.startswith("--headless=")]
    profiles = [x.split("=", 1)[1] for x in argv if x.startswith("--user-data-dir=")]
    temp = (out / "tmp").resolve(strict=True)
    valid_profile = (len(profiles) == 1 and Path(profiles[0]).is_absolute()
                     and Path(profiles[0]).resolve().is_relative_to(temp)
                     and Path(profiles[0]).resolve() != temp)
    allowed = (Path(sys.argv[2]).resolve(strict=True) == expected
               and flags in (["--headless"], ["--headless=new"])
               and valid_profile
               and all(name not in os.environ for name in
                       ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET")))
    event = {"role": "chrome-primary", "allowed": allowed,
             "pid": os.getpid(), "argv": argv,
             "profile": str(Path(profiles[0]).resolve()) if valid_profile else None}
    target = out / "guard-ledger" / f"chrome-primary-{os.getpid()}.json"
    temporary = target.with_suffix(".writing")
    write_json(temporary, event)
    temporary.replace(target)
    if not allowed:
        print("Chrome arguments failed the headless pre-exec guard", file=sys.stderr)
        raise SystemExit(81)
    os.execve(str(expected), [str(expected), *argv], os.environ.copy())


def run(args):
    require(sys.platform == "darwin", "CoreGraphics window observation requires macOS")
    inputs = browser_inputs(args)
    out = args.out.resolve()
    require(not out.exists() and out != out.parent, "Browser output must be a fresh directory")
    out.mkdir(mode=0o700, parents=True)
    for name in ("guards", "guard-ledger", "tmp", "artifacts"):
        (out / name).mkdir(mode=0o700)
    wrapper = out / "guards/chrome"
    command = [sys.executable, "-B", str(Path(__file__).resolve()),
               "__guard", str(Path(args.chrome).resolve()), str(out)]
    wrapper.write_text("#!/bin/sh\nexec " + shlex.join(command) + ' "$@"\n')
    wrapper.chmod(0o700)
    e2e = Path(args.e2e).resolve()
    command = [str(e2e), "--chrome", str(wrapper), "--chrome-arg",
               "--disable-updater-scheduler", "--web-root", str(args.web_root.resolve()),
               "--artifacts", str(out / "artifacts"), "material"]
    environment = os.environ.copy()
    for name in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET", "SURFACE_CHROME",
                 "SURFACE_CHROME_ARGS", "CHROME_PATH", "SURFACE_BRIDGE_SESSION",
                 "SURFACE_DEVTOOLS_SESSION"):
        environment.pop(name, None)
    environment.update({"TMPDIR": str(out / "tmp")})
    write_json(out / "invocation.json", {"argv": command, "inputs": inputs,
                                          "suite": "material", "expected_steps": 437})
    windows = observer_module.WindowOwners()
    log_path = out / "runner.log"
    owned_records = {}
    visible = []
    problems = []
    started = monotonic()
    window_sample_count = 0
    chrome_primary_samples = 0
    with log_path.open("xb") as log:
        leader = subprocess.Popen(command, cwd=out, env=environment,
                                  start_new_session=True, stdin=subprocess.DEVNULL,
                                  stdout=log, stderr=subprocess.STDOUT)
        deadline = started + args.timeout
        status = None
        try:
            while leader.poll() is None:
                rows = process_rows()
                pids = descendants(rows, leader.pid)
                for pid in pids:
                    if pid in rows:
                        owned_records[pid] = rows[pid]["start"]
                window_sample_count += 1
                ledger = list((out / "guard-ledger").glob("*.json"))
                guard_rows = [json.loads(path.read_text()) for path in ledger]
                authorized_pids = {event["pid"] for event in guard_rows
                                   if event.get("role") == "chrome-primary"
                                   and event.get("allowed") is True}
                chrome_path = str(Path(args.chrome).resolve())
                chrome_primary_samples += sum(
                    pid in authorized_pids
                    and (rows[pid]["command"] == chrome_path
                         or rows[pid]["command"].startswith(chrome_path + " "))
                    for pid in pids if pid in rows
                )
                counts = windows.matching(set(owned_records))
                if counts:
                    visible.append({"at_seconds": round(monotonic() - started, 3),
                                    "owner_counts": counts})
                    problems.append("visible owned window")
                    break
                rejected = [event for event in guard_rows if not event.get("allowed")]
                if rejected:
                    problems.append("Chrome guard rejected a process")
                    break
                if monotonic() >= deadline:
                    problems.append("full Material run timed out")
                    break
                sleep(0.25)
        except Exception as error:
            problems.append(f"observer failed: {type(error).__name__}")
        finally:
            if leader.poll() is None:
                try:
                    os.killpg(leader.pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
            try:
                status = leader.wait(timeout=12)
            except subprocess.TimeoutExpired:
                try:
                    os.killpg(leader.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                status = leader.wait(timeout=5)
                problems.append("runner required forceful process-group cleanup")
            final_rows = process_rows()
            remaining = {pid: row for pid, row in final_rows.items()
                         if pid in owned_records and row["start"] == owned_records[pid]}
            if remaining:
                problems.append("owned process survived runner exit")
                for pid in remaining:
                    try:
                        os.kill(pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass
            log.flush()
    guard_events = [json.loads(path.read_text()) for path in
                    sorted((out / "guard-ledger").glob("*.json"))]
    text = log_path.read_text(errors="replace")
    actual_steps = re.findall(r"^\s+\[(M[0-9]+)\]", text, re.M)
    case = re.search(r"^case material \.\.\. ok \((\d+) steps, (\d+) checks,", text, re.M)
    report = {
        "exit_status": status, "guard_events": guard_events,
        "chrome_primary_samples": chrome_primary_samples,
        "window_samples": window_sample_count, "observed_processes": len(owned_records),
        "visible_owned_windows": visible,
        "remaining_observed_processes": sorted(remaining),
        "actual_step_count": len(actual_steps), "actual_steps": actual_steps,
        "case_pass": bool(case and int(case.group(1)) == 437 and int(case.group(2)) > 0),
        "checks": int(case.group(2)) if case else 0,
        "elapsed_seconds": round(monotonic() - started, 3), "problems": problems,
        "inputs": inputs,
    }
    write_json(out / "headless-window-observation.json", report)
    after = verify_browser_inputs(args, inputs)
    write_json(out / "inputs-after.json", after)
    require(status == 0 and not problems, "headless process or CoreGraphics guard failed")
    require(len(guard_events) == 1 and guard_events[0]["allowed"]
            and guard_events[0]["role"] == "chrome-primary",
            "expected exactly one allowed Chrome launch")
    require(chrome_primary_samples > 0, "authorized Chrome process was never observed")
    require(window_sample_count > 0, "CoreGraphics window observer did not sample the run")
    require(case is not None and int(case.group(1)) == 437 and int(case.group(2)) > 0,
            "surface-e2e did not pass all 437 Material steps")
    require(actual_steps == inputs["material_steps"],
            "Material output differs from the exact pinned 437-step registry")
    require(not visible and not remaining, "a visible window or owned process remained")
    report["status"] = "PASS"
    write_json(out / "headless-window-observation.json", report)
    write_json(out / "focused-result.json", {
        "status": "PASS", "passed": True, "source_commit": inputs["source_commit"],
        "steps": actual_steps, "checks": report["checks"],
        "chrome_guard_events": guard_events,
        "chrome_primary_samples": chrome_primary_samples,
        "window_samples": window_sample_count,
        "visible_owned_windows": visible,
        "remaining_observed_processes": sorted(remaining),
        "input_sha256": {
            "source_manifest": inputs["source_manifest_sha256"],
            "surface_e2e": inputs["surface_e2e"]["sha256"],
            "gallery": inputs["gallery"]["sha256"],
            "devtools": inputs["devtools"]["sha256"],
            "web_root": inputs["web_root_manifest_sha256"],
            "chrome": inputs["chrome_sha256"],
        },
    })
    print(json.dumps({"status": "PASS", "source_commit": inputs["source_commit"],
                      "material_steps": len(actual_steps), "checks": report["checks"],
                      "chrome_launches": len(guard_events), "window_samples": window_sample_count,
                      "output": str(out)}, indent=2))


def main():
    if len(sys.argv) >= 4 and sys.argv[1] == "__guard":
        chrome_guard(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4:])
        return
    parser = argparse.ArgumentParser(description=__doc__)
    common_source_args(parser)
    common_binary_args(parser)
    parser.add_argument("--web-root", type=Path, required=True)
    parser.add_argument("--chrome", type=Path,
                        default=Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"))
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--timeout", type=int, default=1800)
    args = parser.parse_args()
    require(args.timeout > 0, "timeout must be positive")
    run(args)


if __name__ == "__main__":
    main()


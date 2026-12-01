#!/usr/bin/env python3
"""Replay smoke, IME and Material on one guard-owned Chrome."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shlex
import subprocess
import sys
from time import monotonic, sleep

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
OBSERVER = HERE / "observer.py"
BUILD = HERE.parent / "build"
WEB = BUILD / "stock/web/release"


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n")


def git(root, *args):
    return subprocess.check_output(
        ["git", "-C", str(root), "--no-optional-locks", *args], text=True,
    ).strip()


def verify_inputs(pins):
    source = Path(pins["source"]).resolve(strict=True)
    runner = Path(pins["runner"]).resolve(strict=True)
    require(source.is_relative_to(ROOT) and runner == (BUILD / "stock/debug/surface-e2e").resolve(), "source or runner path")
    require(os.access(runner, os.X_OK) and sha(runner) == pins["runner_sha256"], "runner changed")
    require(sha(OBSERVER) == "ae8dab806e95653212495348ba78ea8e4bb0ac396047da3cd3c967b9f9e3eca7",
            "observer changed")
    require(sha(HERE / "verify_pixels.py") == pins["reader_sha256"], "PNG reader changed")
    require(git(source, "rev-parse", "HEAD") == pins["source_commit"], "source commit differs")
    require(not git(source, "status", "--porcelain"), "runner source is dirty")
    require(git(source, "rev-parse", "HEAD^{tree}") == pins["source_tree"], "source tree differs")
    stock = BUILD / "stock.sha256"
    source_manifest = BUILD.parent / "source.sha256"
    require(sha(stock) == pins["stock_manifest_sha256"], "stock package seal differs")
    require(sha(source_manifest) == pins["source_manifest_sha256"], "source package seal differs")
    require((BUILD / "BUILD-COMPLETE").read_text().splitlines() == [
        pins["source_tree"], pins["source_manifest_sha256"],
    ], "build source pin differs")
    for manifest, directory in ((stock, BUILD), (source_manifest, source)):
        for line in manifest.read_text().splitlines():
            digest, name = line.split("  ", 1)
            rel = Path(name)
            require(not rel.is_absolute() and ".." not in rel.parts and sha(directory / rel) == digest,
                    f"sealed file differs: {name}")
    material = (source / "e2e/src/material.rs").read_text()
    registry = material.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    require(steps == pins["steps"] and len(steps) == len(set(steps)), "Material step inventory differs")
    require({"M417", "M418", "M422", "M441", "M442"}.issubset(steps), "Tabs or typography steps missing")
    for suite, prefix in (("smoke", "S"), ("ime", "I")):
        rust = (source / f"e2e/src/{suite}.rs").read_text()
        registry = rust.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
        require(re.findall(rf'"({prefix}[0-9]+)"', registry) == pins[f"{suite}_steps"],
                f"{suite} step inventory differs")
    return pins

def run(out, timeout, pins, guard):
    steps_expected = pins["steps"]
    runner = Path(pins["runner"])
    chrome = guard['CHROME'].resolve(strict=True)
    require(sys.platform == 'darwin' and os.access(chrome, os.X_OK), 'requires macOS Chrome')
    tmp = Path('/tmp').resolve()
    require(out.is_relative_to(tmp) and out != tmp and not out.exists(), 'output must be a fresh directory under /tmp')
    out.mkdir(mode=0o700)
    for name in ('guards', 'guard-ledger', 'tmp', 'artifacts'): (out / name).mkdir(mode=0o700)
    wrapper = out / 'guards/chrome'
    prefix = [sys.executable, '-B', str(OBSERVER), '__guard', 'chrome', str(chrome)]
    wrapper.write_text('#!/bin/sh\nexec ' + shlex.join(prefix) + ' "$@"\n')
    wrapper.chmod(0o700)
    command = [str(runner), '--chrome', str(wrapper), '--chrome-arg', '--disable-updater-scheduler',
               '--web-root', str(WEB), '--artifacts', str(out / 'artifacts'), 'smoke', 'ime', 'material']
    excluded = {'DISPLAY', 'WAYLAND_DISPLAY', 'WAYLAND_SOCKET', 'SURFACE_CHROME', 'SURFACE_CHROME_ARGS', 'CHROME_PATH', 'SURFACE_BRIDGE_SESSION', 'SURFACE_DEVTOOLS_SESSION', guard['JET_MARKER']}
    environment = {k:v for k,v in os.environ.items() if k not in excluded and not (k.startswith('SURFACE_') and k.endswith('_FOCUSED'))}
    environment.update({'TMPDIR': str(out / 'tmp'), guard['PRIVATE_ROOT']: str(out)})
    write_json(out / 'invocation.json', {'argv': command, 'inputs': pins})
    windows = guard['WindowOwners']()
    with (out / 'runner.log').open('xb') as log:
        leader = subprocess.Popen(command, cwd=out, env=environment, start_new_session=True, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT)
        observer = guard['Observer'](out, windows, Path('/usr/bin/false'), chrome, leader.pid)
        deadline = monotonic() + timeout
        problems, owned = [], {}
        try:
            while leader.poll() is None:
                owned = observer.sample()
                if observer.visible or any(not event['allowed'] for event in observer.guards.values()):
                    problems.append('visible owned window or rejected Chrome guard'); break
                if monotonic() >= deadline:
                    problems.append('Browser replay timed out'); break
                sleep(0.05)
            if problems: guard['terminate_owned'](leader, owned)
            owned = observer.sample()
            cleanup = monotonic() + 8
            while owned and monotonic() < cleanup:
                sleep(0.1); owned = observer.sample()
            if owned: problems.append('owned process survived cleanup window')
        finally:
            if leader.poll() is None or owned: guard['terminate_owned'](leader, owned)
            try: code = leader.wait(timeout=8)
            except subprocess.TimeoutExpired:
                leader.kill(); code = leader.wait(timeout=5); problems.append('runner required forceful cleanup')
            receipt = observer.report(code, observer.sample(), problems)
            write_json(out / 'headless-window-observation.json', receipt)
    log_text = (out / 'runner.log').read_text(errors='replace')
    steps = re.findall(r'^  \[(M\d+)\]', log_text, re.M)
    match = re.search(r'^case material \.\.\. ok \((\d+) steps, (\d+) checks,', log_text, re.M)
    prefix_checks = {}
    for suite, prefix in (("smoke", "S"), ("ime", "I")):
        reached = re.findall(rf'^  \[({prefix}\d+)\]', log_text, re.M)
        passed = re.search(rf'^case {suite} \.\.\. ok \((\d+) steps, (\d+) checks,', log_text, re.M)
        prefix_checks[suite] = bool(passed and int(passed.group(1)) == len(reached)
                                    and int(passed.group(2)) > 0 and reached == pins[f"{suite}_steps"])
    guard_events = receipt['guard_events']
    checks = {'runner_exit_zero': code == 0, 'exact_steps': steps == steps_expected, **prefix_checks,
              'case_passed': bool(match and int(match.group(1)) == len(steps_expected) and int(match.group(2)) > 0),
              'one_guarded_chrome': len(guard_events) == 1 and guard_events[0]['allowed'] and guard_events[0]['role'] == 'chrome-primary',
              'chrome_observed': receipt['launch_observations']['chrome-primary']['samples'] > 0,
              'no_visible_owned_windows': not receipt['visible_owned_windows'],
              'no_owned_survivors': not receipt['remaining_observed_processes'], 'observer_ok': not receipt['problems']}
    readback = None
    if all(checks.values()):
        try:
            from verify_pixels import verify
            readback = verify(out / 'artifacts')
            reported = re.search(r'^browser: (Chrome/[^ ]+)', log_text, re.M)
            require(reported and readback.get('browser') == reported.group(1), 'independent reader browser differs')
            write_json(out / 'independent-readback.json', readback)
            checks['independent_readback'] = readback.get('status') == 'PASS'
        except Exception as error:
            checks['independent_readback'] = False
            write_json(out / 'independent-readback-error.json', {'error': str(error)})
    try:
        checks['inputs_unchanged'] = verify_inputs(pins) == pins
    except Exception as error:
        checks['inputs_unchanged'] = False
        write_json(out / 'input-recheck-error.json', {'error': str(error)})
    write_json(out / 'focused-result.json', {'checks': checks, 'steps': steps, 'runner_exit': code})
    print(json.dumps(checks, indent=2))
    return 0 if all(checks.values()) else 1

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--config", required=True, type=Path)
    parser.add_argument("--config-sha256", required=True)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--timeout", default=1200, type=int)
    args = parser.parse_args()
    require(sha(args.config) == args.config_sha256, "config changed")
    pins = verify_inputs(json.loads(args.config.read_text()))
    return run(args.out.resolve(), args.timeout, pins, runpy.run_path(str(OBSERVER)))


if __name__ == "__main__":
    sys.exit(main())

#!/usr/bin/env python3
"""Run Tabs M422 or the whole Material suite with the existing headless guard."""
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
ROOT = HERE.parent
OBSERVER = HERE / "observer.py"
BUILD = ROOT / "q101-on-q100-pr287-runtime/build"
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
    require(source.is_relative_to(ROOT) and runner.is_relative_to(HERE), "source or runner path")
    require(os.access(runner, os.X_OK) and sha(runner) == pins["runner_sha256"], "runner changed")
    require(sha(OBSERVER) == "ae8dab806e95653212495348ba78ea8e4bb0ac396047da3cd3c967b9f9e3eca7",
            "observer changed")
    require(sha(HERE / "verify_pixels.py") == pins["reader_sha256"], "PNG reader changed")
    require(git(source, "rev-parse", "HEAD") == pins["source_commit"], "source commit differs")
    require(not git(source, "status", "--porcelain"), "runner source is dirty")
    app = "77535721d3b1ab8cf5200e3876b1e2c794e2f790"
    require(git(source, "merge-base", app, "HEAD") == app, "app revision is not an ancestor")
    actual_paths = git(source, "diff", "--name-only", app, "HEAD").splitlines()
    require(actual_paths == pins["paths"] and all(name.startswith("e2e/src/") for name in actual_paths),
            "product files differ from the app build")
    manifest = BUILD / "stock.sha256"
    require(sha(manifest) == "7d0801acb6bace43339ce3e1bfd9f7a8395928a398b069b7a240dc70559fe2c1",
            "stock app seal differs")
    for line in manifest.read_text().splitlines():
        digest, name = line.split("  ", 1)
        require(sha(BUILD / name) == digest, f"stock file differs: {name}")
    require(pins["steps"] == ["M422"] or pins["steps"] == [f"M{i}" for i in range(1, 423) if i != 23],
            "invalid test scope")
    return pins

def run(out, timeout, pins, guard):
    steps_expected = pins["steps"]
    diagnostic = len(steps_expected) == 1
    runner = Path(pins["runner"])
    chrome = guard['CHROME'].resolve(strict=True)
    require(sys.platform == 'darwin' and os.access(chrome, os.X_OK), 'requires macOS Chrome')
    tmp = Path('/tmp').resolve()
    require(out.is_relative_to(tmp) and out != tmp and not out.exists(), 'output must be a fresh directory under /tmp')
    out.mkdir(mode=0o700)
    if diagnostic:
        (out / 'FOCUSED-DIAGNOSTIC').write_text('Only M422; not a full Material pass.\n')
    for name in ('guards', 'guard-ledger', 'tmp', 'artifacts'): (out / name).mkdir(mode=0o700)
    wrapper = out / 'guards/chrome'
    prefix = [sys.executable, '-B', str(OBSERVER), '__guard', 'chrome', str(chrome)]
    wrapper.write_text('#!/bin/sh\nexec ' + shlex.join(prefix) + ' "$@"\n')
    wrapper.chmod(0o700)
    command = [str(runner), '--chrome', str(wrapper), '--chrome-arg', '--disable-updater-scheduler', '--web-root', str(WEB), '--artifacts', str(out / 'artifacts'), 'material']
    excluded = {'DISPLAY', 'WAYLAND_DISPLAY', 'WAYLAND_SOCKET', 'SURFACE_CHROME', 'SURFACE_CHROME_ARGS', 'CHROME_PATH', 'SURFACE_BRIDGE_SESSION', 'SURFACE_DEVTOOLS_SESSION', guard['JET_MARKER']}
    environment = {k:v for k,v in os.environ.items() if k not in excluded and not (k.startswith('SURFACE_') and k.endswith('_FOCUSED'))}
    environment.update({'TMPDIR': str(out / 'tmp'), guard['PRIVATE_ROOT']: str(out)})
    write_json(out / 'invocation.json', {'argv': command, 'inputs': pins, 'diagnostic_only': diagnostic})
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
                    problems.append('focused Browser timed out'); break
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
    guard_events = receipt['guard_events']
    checks = {'runner_exit_zero': code == 0, 'exact_steps': steps == steps_expected,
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
    write_json(out / 'focused-result.json', {'checks': checks, 'steps': steps, 'runner_exit': code, 'diagnostic_only': diagnostic})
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

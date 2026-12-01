#!/usr/bin/env python3
"""Run only M454 and M455 on the exact Standard FAB diagnostic dispatcher."""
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
BUILD = ROOT / "standard-fab-v01105-prebuild/build"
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
    source = HERE / "diagnostic-source"
    runner = Path(pins["runner_binary"]).resolve(strict=True)
    manifest = ROOT / "standard-fab-v01105-r2-runtime/source.sha256"
    require(pins["scope"] == "focused-only diagnostic; not full acceptance", "wrong run scope")
    require(pins["source_commit"] == "07676fb031e9d535583abba1a24cc738ea6a0e86", "wrong source")
    require(git(source, "rev-parse", "HEAD") == pins["source_commit"], "wrong diagnostic source")
    require(git(source, "rev-parse", "HEAD^{tree}") == pins["source_tree"], "wrong diagnostic tree")
    require(git(source, "rev-parse", "HEAD^") == pins["source_parent"], "wrong parent")
    diff = git(source, "diff", "--name-only")
    require(diff.splitlines() == pins["diagnostic_paths"], "diagnostic scope changed")
    require(git(source, "ls-files", "--others", "--exclude-standard") == "", "extra diagnostic files")
    require(os.access(runner, os.X_OK) and sha(runner) == pins["runner_sha256"], "runner binary changed")
    require(sha(OBSERVER) == "ae8dab806e95653212495348ba78ea8e4bb0ac396047da3cd3c967b9f9e3eca7",
            "observer changed")
    require(sha(manifest) == pins["source_manifest_sha256"], "source manifest changed")
    entries = manifest.read_text().splitlines()
    require(len(entries) == 793, "tracked layer count changed")
    for entry in entries:
        original, name = entry.split("  ", 1)
        expected = pins["diagnostic_file_sha256"].get(name, original)
        require(sha(source / name) == expected, f"diagnostic file changed: {name}")
    require(sha(source / "e2e/src/material_fab_contrast.rs") == pins["unchanged_module_sha256"],
            "diagnostic changed the two-step test implementation")
    require(sha(BUILD / "stock.sha256") == pins["stock_manifest_sha256"], "stock seal changed")
    require(sha(BUILD / "BUILD-COMPLETE") == pins["build_complete_sha256"], "build marker changed")
    assets = {Path(item["path"]).resolve(): item["sha256"] for item in pins["web_assets"]}
    actual = {path.resolve() for path in (WEB / "material-gallery").rglob("*") if path.is_file()}
    require(len(assets) == 4 and actual == set(assets), "active Web asset inventory changed")
    for path, expected in assets.items():
        require(sha(path) == expected, f"Web asset changed: {path.name}")
    return pins


def run(out, timeout, pins, guard):
    steps_expected = ["M454", "M455"]
    diagnostic = True
    runner = Path(pins["runner_binary"])
    chrome = guard['CHROME'].resolve(strict=True)
    require(sys.platform == 'darwin' and os.access(chrome, os.X_OK), 'requires macOS Chrome')
    tmp = Path('/tmp').resolve()
    require(out.is_relative_to(tmp) and out != tmp and not out.exists(), 'output must be a fresh directory under /tmp')
    out.mkdir(mode=0o700)
    if diagnostic:
        (out / 'FOCUSED-DIAGNOSTIC').write_text('Only M454 and M455. This is a focused diagnostic.\n')
    for name in ('guards', 'guard-ledger', 'tmp', 'artifacts'): (out / name).mkdir(mode=0o700)
    wrapper = out / 'guards/chrome'
    prefix = [sys.executable, '-B', str(OBSERVER), '__guard', 'chrome', str(chrome)]
    wrapper.write_text('#!/bin/sh\nexec ' + shlex.join(prefix) + ' "$@"\n')
    wrapper.chmod(0o700)
    command = [str(runner), '--chrome', str(wrapper), '--chrome-arg', '--disable-updater-scheduler', '--web-root', str(WEB), '--artifacts', str(out / 'artifacts'), 'fab-contrast-focused']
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
    match = re.search(r'^case fab-contrast-focused \.\.\. ok \((\d+) steps, (\d+) checks,', log_text, re.M)
    guard_events = receipt['guard_events']
    checks = {'runner_exit_zero': code == 0, 'exact_steps': steps == steps_expected,
              'case_passed': bool(match and int(match.group(1)) == len(steps_expected) and int(match.group(2)) > 0),
              'one_guarded_chrome': len(guard_events) == 1 and guard_events[0]['allowed'] and guard_events[0]['role'] == 'chrome-primary',
              'chrome_observed': receipt['launch_observations']['chrome-primary']['samples'] > 0,
              'no_visible_owned_windows': not receipt['visible_owned_windows'],
              'no_owned_survivors': not receipt['remaining_observed_processes'], 'observer_ok': not receipt['problems']}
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

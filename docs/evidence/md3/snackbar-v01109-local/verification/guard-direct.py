#!/usr/bin/env python3
"""Guard one pinned Snackbar direct capture with the shared process observer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import signal
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
RECEIPTS = ROOT / 'receipts'
OBSERVER = ROOT / 'trace-tools/extended-fab/browser/tools/observer.py'
TARGET = Path('/tmp/cargo-target').resolve()

def need(ok, message):
    if not ok:
        raise ValueError(message)

def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--binary', required=True, type=Path)
    p.add_argument('--sha256', required=True)
    p.add_argument('--out', required=True, type=Path)
    p.add_argument('--deadline-seconds', type=int, default=120)
    a = p.parse_args()
    binary = a.binary.resolve(strict=True); out = a.out.resolve()
    need(sys.platform == 'darwin', 'CoreGraphics observation requires macOS')
    need(1 <= a.deadline_seconds <= 900, 'deadline must be 1 to 900 seconds')
    need(re.fullmatch('[0-9a-f]{64}', a.sha256), 'invalid binary hash')
    target_family = binary.relative_to(TARGET).parts[0] if binary.is_relative_to(TARGET) else ""
    reference_names = {"surface-snackbar-motion-reference-probe", "surface-snackbar-motion-reference-probe-02"}
    in_target = target_family.startswith("surface-snackbar-") or (
        target_family == "surface-bottom-sheet-v01106-r2-actual" and binary.name in reference_names)
    in_receipts = binary.is_relative_to(RECEIPTS) and binary.relative_to(RECEIPTS).parts[0].startswith("snackbar-")
    need((in_target or in_receipts) and binary.is_file() and os.access(binary, os.X_OK), 'binary must be inside an isolated Snackbar target or receipt')
    need(out.parent == RECEIPTS and out.name.startswith('snackbar-') and out != RECEIPTS, 'output must be a Snackbar child of durable receipts')
    result = out.parent / (out.name + '-guard.json'); log = out.parent / (out.name + '-guard.log')
    need(not out.exists() and not result.exists() and not log.exists(), 'capture or guard output already exists')
    need(sha(binary) == a.sha256, 'binary hash differs before capture')
    observer_api = runpy.run_path(str(OBSERVER))
    errors = []; samples = []; survivors = {}; status = None; child = None
    owned_samples = 0
    command = [str(binary), str(out)]
    environment = os.environ.copy()
    for key in ('DISPLAY', 'WAYLAND_DISPLAY', 'WAYLAND_SOCKET'):
        environment.pop(key, None)
    with tempfile.TemporaryDirectory(prefix='surface-badge-guard-', dir='/tmp') as temp:
        observer_root = Path(temp); (observer_root/'guard-ledger').mkdir()
        windows = observer_api['WindowOwners']()
        with log.open('x') as output:
            try:
                child = subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=output,
                                         stderr=subprocess.STDOUT, env=environment, start_new_session=True)
                observer = observer_api['Observer'](observer_root, windows, Path('/usr/bin/false'), Path('/usr/bin/false'), child.pid)
                deadline = time.monotonic() + a.deadline_seconds
                while child.poll() is None:
                    previous = len(observer.visible)
                    survivors = observer.sample()
                    owned_samples += bool(survivors)
                    samples.append(observer.visible[previous:])
                    if observer.visible:
                        errors.append('visible owned window observed'); break
                    if time.monotonic() >= deadline:
                        errors.append('deadline exceeded'); break
                    time.sleep(.05)
                if errors and child.poll() is None:
                    try: os.killpg(child.pid, signal.SIGTERM)
                    except ProcessLookupError: pass
                try:
                    status = child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    errors.append('owned group required SIGKILL')
                    try: os.killpg(child.pid, signal.SIGKILL)
                    except ProcessLookupError: pass
                    status = child.wait(timeout=5)
                deadline = time.monotonic() + 5
                while True:
                    previous = len(observer.visible)
                    survivors = observer.sample(); samples.append(observer.visible[previous:])
                    if not survivors or time.monotonic() >= deadline: break
                    time.sleep(.05)
                if survivors:
                    errors.append('observed processes survived')
                    # Signal only the originally created group. Detached observed
                    # processes are reported but are never signalled here.
                    rows = observer_api['processes']()
                    if any(rows.get(pid, {}).get('group') == child.pid for pid in survivors):
                        try: os.killpg(child.pid, signal.SIGTERM)
                        except ProcessLookupError: pass
                if observer.visible and 'visible owned window observed' not in errors:
                    errors.append('visible owned window observed during shutdown')
            except Exception as exc:
                errors.append(f'observer or capture failed: {type(exc).__name__}: {exc}')
                if child is not None and child.poll() is None:
                    try: os.killpg(child.pid, signal.SIGTERM)
                    except ProcessLookupError: pass
                    try: status = child.wait(timeout=5)
                    except subprocess.TimeoutExpired:
                        try: os.killpg(child.pid, signal.SIGKILL)
                        except ProcessLookupError: pass
                        status = child.wait(timeout=5)
    try:
        after = sha(binary)
        if after != a.sha256: errors.append('binary hash changed during capture')
    except OSError as exc:
        after = None; errors.append(f'binary unavailable after capture: {exc}')
    if not owned_samples: errors.append('no samples with an owned process')
    if status != 0: errors.append('fixture did not exit successfully')
    record = {'binary_sha256':a.sha256, 'binary_sha256_after':after, 'status':status,
              'samples':samples, 'owned_samples':owned_samples, 'errors':errors, 'command':command,
              'deadline_seconds':a.deadline_seconds, 'visible_owned_windows':[item for sample in samples for item in sample],
              'remaining_observed_processes':survivors,
              'observer':str(OBSERVER), 'observer_sha256':sha(OBSERVER),
              'cleanup_scope':'original process group only; detached survivors reported'}
    result.write_text(json.dumps(record, indent=2)+'\n')
    if errors or any(samples) or survivors:
        raise SystemExit(1)

if __name__ == '__main__':
    main()

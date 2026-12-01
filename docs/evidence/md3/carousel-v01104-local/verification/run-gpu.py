#!/usr/bin/env python3
"""Run the Surface offscreen GPU tests on exact Carousel source."""

import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from time import monotonic, sleep

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "carousel-v01104-r2-actual"
PIN = ROOT / "receipts/carousel-v01104-r2-actual-preparation.json"
MANIFEST = ROOT / "receipts/carousel-v01104-r2-actual-source.sha256"
OUT = ROOT / "receipts/carousel-v01104-r2-actual-gpu"
OBSERVER = ROOT / "trace-tools/extended-fab/browser/tools/observer.py"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", SOURCE, *args],
                                   text=True).strip()


def verify_source(pin):
    assert git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == [
        pin["candidate"], pin["tree"], pin["parent"],
    ]
    assert not git("status", "--porcelain", "--untracked-files=all")
    assert digest(MANIFEST) == pin["manifest_sha256"]
    entries = [line.split("  ", 1) for line in MANIFEST.read_text().splitlines()]
    names = [name for _, name in entries]
    assert len(names) == pin["source_files"] == len(set(names)) == 789
    assert sorted(names) == sorted(name for name in git("ls-files", "-z").split("\0") if name)
    for expected, name in entries:
        path = SOURCE / name
        assert path.resolve(strict=True).is_relative_to(SOURCE) and not path.is_symlink()
        assert digest(path) == expected, name


def main():
    pin = json.loads(PIN.read_text())
    verify_source(pin)
    out = OUT.resolve()
    out.mkdir(mode=0o700)
    (out / "guard-ledger").mkdir()
    guard = runpy.run_path(str(OBSERVER))
    target = "/tmp/cargo-target/surface-carousel-v01104-r2-actual"
    environment = os.environ | {
        "PATH": os.pathsep.join([str(Path.home() / ".cargo/bin"), str(Path.home() / ".local/bin"),
                                 "/opt/homebrew/bin", os.environ["PATH"]]),
        "CARGO_BUILD_JOBS": "2", "CARGO_HOME": "/tmp/cargo-home-surface-md3",
        "CARGO_TARGET_DIR": target, "CARGO_BUILD_BUILD_DIR": target + "/build",
        "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0", "CARGO_INCREMENTAL": "0",
        "DEVELOPER_DIR": "/Library/Developer/CommandLineTools",
        "SURFACE_GPU_EVIDENCE": str(out / "gpu-offscreen.png"),
    }
    for name in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"):
        environment.pop(name, None)
    environment["SDKROOT"] = subprocess.check_output(
        ["xcrun", "--sdk", "macosx", "--show-sdk-path"], env=environment, text=True,
    ).strip()
    windows = guard["WindowOwners"]()
    samples = 0
    problems = []
    owned = {}
    with (out / "gpu.log").open("xb") as log:
        child = subprocess.Popen(["/bin/sh", "scripts/check-gpu.sh"], cwd=SOURCE, env=environment,
                                 stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        observer = guard["Observer"](out, windows, Path("/usr/bin/false"),
                                     Path("/usr/bin/false"), child.pid)
        try:
            deadline = monotonic() + 900
            while child.poll() is None:
                owned = observer.sample()
                samples += 1
                if observer.visible or monotonic() >= deadline:
                    problems.append("visible window or offscreen test timeout")
                    guard["terminate_owned"](child, owned)
                    break
                sleep(.05)
        except BaseException:
            problems.append("window observation stopped")
            guard["terminate_owned"](child, owned)
            raise
        finally:
            code = child.wait(timeout=12)
            survivors = observer.sample()
            deadline = monotonic() + 5
            while survivors and monotonic() < deadline:
                sleep(.05)
                survivors = observer.sample()
            if survivors:
                problems.append("offscreen tests left owned processes")
                guard["terminate_owned"](child, survivors)

    verify_source(pin)
    log = (out / "gpu.log").read_text()
    tests = [
        {"passed": int(passed), "failed": int(failed), "ignored": int(ignored)}
        for passed, failed, ignored in re.findall(
            r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;", log,
        )
    ]
    adapters = sorted({line.strip() for line in log.splitlines() if "AdapterInfo" in line})
    required = ("gpu_offscreen_nested_rounded_scopes_clip_and_composite_once",
                "gpu_offscreen_rounded_scope_preserves_all_paint_lanes")
    passed = (code == 0 and samples > 0 and not problems and not observer.visible and not survivors
              and len(tests) == 2 and all(row["passed"] and not row["failed"] and not row["ignored"] for row in tests)
              and adapters and all("backend: Metal" in item for item in adapters)
              and all(f"{name} ... ok" in log for name in required))
    report = {
        "status": "PASS" if passed else "FAIL", "source_commit": pin["candidate"],
        "source_tree": pin["tree"], "source_manifest_sha256": pin["manifest_sha256"],
        "command": ["/bin/sh", "scripts/check-gpu.sh"], "tests": tests, "adapters": adapters,
        "window_samples": samples, "visible_owned_windows": observer.visible,
        "remaining_observed_processes": sorted(survivors), "problems": problems,
    }
    (out / "observation.json").write_text(json.dumps(report, indent=2) + "\n")
    (out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(out)}\n"
        for path in sorted(out.rglob("*")) if path.is_file() and path.name != "SHA256SUMS"
    ))
    print(json.dumps(report, indent=2))
    raise SystemExit(0 if passed else 1)


if __name__ == "__main__":
    main()

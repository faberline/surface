#!/usr/bin/env python3
"""Check exact Progress receipts and stage their public evidence without changing Git."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
TOOLKIT = ROOT / "progress-audit"
READERS = TOOLKIT / "browser/readers"
REPORTS = (
    "browser-material-progress.json",
    "browser-material-progress-custom-colors.json",
    "browser-material-progress-circular-colors.json",
    "browser-material-progress-thickness.json",
)
PASS = re.compile(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored")


def read(path):
    return json.loads(path.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verbatim(src, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    assert src.is_file() and not src.is_symlink() and not target.exists(), src
    shutil.copyfile(src, target)


def bundle(src, target, skip):
    for path in sorted(src.rglob("*")):
        assert not path.is_symlink(), path
        if path.is_file() and path.name not in skip:
            verbatim(path, target / path.relative_to(src))


def git(source, *parts):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", source, *parts], text=True,
    ).strip()


def verify_sumtree(directory):
    for line in (directory / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        path = directory / name
        assert path.resolve(strict=True).is_relative_to(directory.resolve()) and sha(path) == expected, path


def has_errors(values):
    return any(has_errors(value) for value in values) if isinstance(values, list) else bool(values)


def browser_evidence(directory, out, pin, steps):
    window = read(directory / "headless-window-observation.json")
    inputs = window["inputs"]
    assert [inputs["source_commit"], inputs["source_tree"], inputs["source_parent"],
            inputs["source_manifest_sha256"], inputs["source_files"]] == [
        pin["candidate"], pin["tree"], pin["parent"], pin["manifest_sha256"], 789,
    ]
    assert window["status"] == "PASS" and window["case_pass"] and not window["problems"]
    assert window["actual_step_count"] == 437 and window["actual_steps"] == steps
    assert not window["visible_owned_windows"] and not window["remaining_observed_processes"]
    assert len(window["guard_events"]) == 1 and window["guard_events"][0]["allowed"]
    assert window["chrome_primary_samples"] > 0 and window["window_samples"] > 0
    artifacts = directory / "artifacts"
    reports = {name: read(artifacts / name) for name in REPORTS}
    for name, report in reports.items():
        assert report["browser"].startswith("Chrome/"), name
        assert not has_errors(report.get("errors")), name
        verbatim(artifacts / name, out / "artifacts" / name)
    images = sorted(artifacts.glob("material-progress-*.png"))
    assert len(images) >= 25
    for image in images:
        verbatim(image, out / "artifacts" / image.name)
    for name in ("invocation.json", "runner.log", "headless-window-observation.json", "inputs-after.json"):
        verbatim(directory / name, out / name)
    for name in ("custom", "circular_colors", "thickness"):
        reader = READERS / f"verify_progress_{name}.py"
        replay = subprocess.check_output([sys.executable, "-E", "-B", reader, out / "artifacts"])
        (out / f"independent-{name}.json").write_bytes(replay)
    return {"material_steps": 437, "checks": window["checks"], "screenshots": len(images),
            "chrome": reports[REPORTS[0]]["browser"], "window_samples": window["window_samples"]}


def native_evidence(directory, thickness, out, pin):
    verify_sumtree(directory)
    report = read(directory / "report.json")
    actual = report["pins"]
    assert [actual["commit"], actual["tree"], actual["parent"], actual["source_manifest_sha256"],
            actual["source_files"]] == [
        pin["candidate"], pin["tree"], pin["parent"], pin["manifest_sha256"], 789,
    ]
    profiles = report["profiles"]
    assert len(profiles) == 6 and len({p["profile"] for p in profiles}) == 6
    for p in profiles:
        assert p["window_samples"] and not any(p["window_samples"])
        paths = p["image"]["transport_pngs"]
        assert set(paths) == {"Page.screenshot", "CLI", "MCP"}
        hashes = {sha(directory / p["profile"] / item["name"]) for item in paths.values()}
        assert hashes == {p["image"]["sha256"]} and len(p["specimens"]) == 15
    bundle(directory, out, set())
    summary = read(thickness / "summary.json")
    assert summary == {"measured": 108, "track_absent_as_expected": 9, "long_arc_probe_required": 3}
    bundle(thickness, out / "independent-thickness", set())
    return {"profiles": 6, "specimens": 90, "transport_parity": True,
            "window_samples": sum(len(p["window_samples"]) for p in profiles), **summary}


def direct_evidence(label, runtime, build, out, pin):
    pins = read(build / "pins.json")
    assert [pins["commit"], pins["tree"], pins["parent"], pins["source_manifest_sha256"]] == [
        pin["candidate"], pin["tree"], pin["parent"], pin["manifest_sha256"],
    ]
    guard = read(runtime.with_name(runtime.name + "-guard.json"))
    assert guard["binary_sha256"] == (build / "binary.sha256").read_text().split()[0]
    assert guard["status"] == 0 and guard["samples"] and not any(guard["samples"]) and not guard["errors"]
    report = read(runtime.with_name(runtime.name + "-independent.json"))
    assert report["status"] == "PASS" and "Metal" in report["adapter"]
    counts = {"motion": 12, "long-ring": 2, "unequal": 4, "short": 4}
    assert len(report["cases" if label == "short" else "results"]) == counts[label]
    bundle(runtime, out / "captures", set())
    bundle(build, out / "build", set())
    for suffix in ("-guard.json", "-guard.log", "-independent.json", "-source-after.log"):
        verbatim(runtime.with_name(runtime.name + suffix), out / ("run" + suffix))
    return {"cases": counts[label], "adapter": report["adapter"], "window_samples": len(guard["samples"])}


def write_reproduction(out, result):
    paths = ("run-actual.sh", "pin-browser.py", "read-matrix-thickness.py", "stage-local.py",
             "browser/run_browser.py", "browser/runtime_common.py", "matrix/matrix.py",
             "matrix/thickness.py")
    for relative in paths:
        verbatim(TOOLKIT / relative, out / "verification/progress-audit" / relative)
    for relative in ("browser/readers", "matrix/tools"):
        bundle(TOOLKIT / relative, out / "verification/progress-audit" / relative, {"README.md", ".DS_Store"})
    for fixture in ("direct-motion", "direct-thick-unknown", "direct-unequal", "direct-short"):
        for relative in ("Cargo.lock", "prepare.py", "guard.py", "verify.py", "window_check.py",
                         "gallery_transport.py", "src/main.rs"):
            verbatim(TOOLKIT / fixture / relative,
                     out / "verification/progress-audit" / fixture / relative)
    observer = "trace-tools/extended-fab/browser/tools/observer.py"
    verbatim(ROOT / observer, out / "verification" / observer)
    for relative in ("run_browser.py", "runtime_common.py"):
        verbatim(TOOLKIT / "browser-actual" / relative, out / "verification/progress-audit/browser-actual" / relative)
    (out / "README.md").write_text(f"""# Material 3 Progress Indicators local evidence

The tested source is `{result['source']}`. Its tree is `{result['tree']}`
and its parent is the published v0.1.102 commit `{result['parent']}`.
See `receipts.json`, the build logs, and `build/source.sha256`.

The stock Gallery ran without a window on macOS. Its six captures cover 90
specimens in light and dark, wide and compact RTL at 200% text. The saved
Page.screenshot, CLI and MCP images have the same bytes for each profile.
The Browser used Chrome WebGPU. Its 437 Material steps passed
{result['browser']['checks']:,} checks. The Browser also covers 320 × 480
scrolling, 260 dp reflow, accessibility ranges and Tab exclusion.

Separate direct Metal captures cover known wavy and all unknown motion
forms with normal and reduced motion. The long sweep measures the 8 dp
flat circular band away from its caps. The unequal-width fixture measures
the independent active and track widths in flat linear and circular forms.
The short Gallery fixture routes wheel input through the runtime. It measures
scroll offsets and visible PNG pixels at 320 × 480 and 260 × 480, dark RTL
at 200% text, in both known and unknown modes.
These fixtures use controlled elapsed times. They do not measure OS speech,
physical touch, or an operating system animation frame rate.

The raw logs retain the exact commands used. Build the tested commit with
`CARGO_BUILD_JOBS=2 cap sh scripts/check.sh`, the devtools Gallery and E2E
builds, then `cap cargo xtask web build material-gallery --no-compress`.
The native and browser input flags are in the recorded receipts and
`verification/progress-audit/run-actual.sh`. It records the controller's
local paths. Change those paths to your checkout, interpreter, SDK and
output before launching. Preserve the source and binary hashes for replay.

```sh
shasum -a 256 -c SHA256SUMS
for reader in verification/progress-audit/browser/readers/verify_progress_*.py
do
    python3 -B "$reader" browser/artifacts
done
python3 -B verification/progress-audit/read-matrix-thickness.py native /tmp/surface-progress-thickness-replay
python3 -B verification/progress-audit/direct-motion/verify.py --out metal/motion/captures --guard metal/motion/run-guard.json
python3 -B verification/progress-audit/direct-thick-unknown/verify.py --out metal/long-ring/captures --guard metal/long-ring/run-guard.json
python3 -B verification/progress-audit/direct-unequal/verify.py --out metal/unequal/captures --guard metal/unequal/run-guard.json
python3 -B verification/progress-audit/direct-short/verify.py --out metal/short/captures --guard metal/short/run-guard.json
```

The screenshot readers use Pillow. Check the raw reports for the limits
on each capture. The actual GitHub push, PR, and main runs have separate
evidence.
""")
    names = [path for path in sorted(out.rglob("*")) if path.is_file()]
    (out / "SHA256SUMS").write_text("".join(f"{sha(path)}  {path.relative_to(out)}\n" for path in names))
    verify_sumtree(out)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("pin", "browser", "native", "native-thickness", "motion", "motion-build",
                 "long-ring", "long-ring-build", "unequal", "unequal-build", "short", "short-build", "out"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    assert out.is_relative_to(ROOT / "receipts")
    pin = read(args.pin)
    source = ROOT / "progress-v01103-actual"
    assert git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == [
        pin["candidate"], pin["tree"], pin["parent"],
    ]
    assert not git(source, "status", "--porcelain", "--untracked-files=all")
    registry = (source / "e2e/src/material.rs").read_text().split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    assert len(steps) == len(set(steps)) == 437
    build = ROOT / "receipts/progress-v01103-actual-build-02"
    manifest = ROOT / "receipts/progress-v01103-actual-source.sha256"
    assert sha(manifest) == pin["manifest_sha256"]
    assert read(build / "preparation.json") == pin
    assert (build / "build-pins/BUILD-COMPLETE").read_text().splitlines() == [
        pin["tree"], pin["manifest_sha256"],
    ]
    check_log = (build / "check.log").read_text()
    tests = PASS.findall(check_log)
    assert len(tests) >= 200 and "test result: FAILED" not in check_log
    builds = [sum(map(int, column)) for column in zip(*tests, strict=True)]
    assert builds[0] >= 1720 and builds[1] == 24
    out.mkdir(mode=0o700)
    browser = browser_evidence(args.browser, out / "browser", pin, steps)
    native = native_evidence(args.native, args.native_thickness, out / "native", pin)
    direct = {}
    for label, path, build_path in (
        ("motion", args.motion, args.motion_build),
        ("long-ring", args.long_ring, args.long_ring_build),
        ("unequal", args.unequal, args.unequal_build),
        ("short", args.short, args.short_build),
    ):
        direct[label] = direct_evidence(label, path, build_path, out / "metal" / label, pin)
    for name in ("check.log", "native-build.log", "web-build.log", "source-before.log", "source-after.log",
                 "preparation.json", "build-pins/BUILD-COMPLETE", "build-pins/native.sha256", "build-pins/stock.sha256"):
        verbatim(build / name, out / "build" / name)
    verbatim(manifest, out / "build/source.sha256")
    result = {"source": pin["candidate"], "tree": pin["tree"], "parent": pin["parent"],
              "source_manifest_sha256": sha(manifest), "rust": {"passed": builds[0], "ignored": builds[1]},
              "browser": browser, "native": native, "direct_metal": direct}
    (out / "receipts.json").write_text(json.dumps(result, indent=2) + "\n")
    write_reproduction(out, result)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()

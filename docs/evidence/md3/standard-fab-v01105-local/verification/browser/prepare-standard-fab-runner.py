#!/usr/bin/env python3
"""Pin the exact 447-step Standard FAB headless Browser runner."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
DURABLE = HERE.parents[1]
SOURCE = DURABLE / "standard-fab-v01105-actual"
MANIFEST = DURABLE / "receipts/standard-fab-v01105-actual-source.sha256"
TEMPLATE = DURABLE / "carousel-audit/browser/runner-actual-01"
TEMPLATE_FILES = {
    "candidate-receipt.json",
    "observer.py",
    "run_browser.py",
    "runtime_common.py",
    "source.sha256",
}
FAB_STEPS = ["M433", "M434", "M454", "M455"]
CAROUSEL_STEPS = ["M431", "M432", "M435", "M436", "M437", "M438"]
EXPECTED_FILES = 793
EXPECTED_STEPS = 447


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args],
        text=True,
        stderr=subprocess.PIPE,
    ).strip()


def registry(text):
    block = text.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    return re.findall(r'"(M[0-9]+)"', block)


def replace_once(text, before, after, label):
    count = text.count(before)
    if count != 1:
        raise RuntimeError(f"expected one {label} template occurrence, found {count}")
    return text.replace(before, after, 1)


def replace_pin(text, name, old_value, new_value):
    before = f'{name} = "{old_value}"'
    after = f'{name} = "{new_value}"'
    return replace_once(text, before, after, name)


def verify_manifest(source, manifest, expected_hash):
    if digest(manifest) != expected_hash:
        raise RuntimeError("source manifest digest differs from preparation receipt")
    rows = {}
    for line in manifest.read_text().splitlines():
        parts = line.split("  ", 1)
        if len(parts) != 2:
            raise RuntimeError("source manifest row is malformed")
        checksum, name = parts
        relative = Path(name)
        if (
            not re.fullmatch(r"[0-9a-f]{64}", checksum)
            or relative.is_absolute()
            or ".." in relative.parts
            or name in rows
        ):
            raise RuntimeError("source manifest has an unsafe or duplicate path")
        rows[name] = checksum
    tracked = sorted(name for name in git(source, "ls-files", "-z").split("\0") if name)
    if sorted(rows) != tracked or len(rows) != EXPECTED_FILES:
        raise RuntimeError("source manifest does not cover exactly 793 tracked files")
    for name, expected in rows.items():
        path = source / name
        if path.is_symlink() or not path.is_file() or digest(path) != expected:
            raise RuntimeError(f"source manifest mismatch: {name}")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", required=True, type=Path)
    parser.add_argument("--receipt-sha256", required=True)
    parser.add_argument("--source", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()

    receipt_path = args.receipt.resolve(strict=True)
    source = args.source.resolve(strict=True)
    manifest = args.manifest.resolve(strict=True)
    out = args.out.resolve()
    if out != HERE / "runner-actual-01" or out.exists():
        raise RuntimeError("output must be a fresh runner-actual-01 child")
    if not receipt_path.is_relative_to(DURABLE / "receipts"):
        raise RuntimeError("preparation receipt must be inside durable receipts")
    if source != SOURCE or manifest != MANIFEST:
        raise RuntimeError("use the actual reanchored Standard FAB source and manifest")
    if digest(receipt_path) != args.receipt_sha256:
        raise RuntimeError("preparation receipt hash differs")

    receipt = json.loads(receipt_path.read_text())
    if (
        receipt["runtime"] != "NOT_RUN"
        or receipt["material_steps"] != EXPECTED_STEPS
        or receipt["source_files"] != EXPECTED_FILES
    ):
        raise RuntimeError("preparation receipt is not the exact 447-step, 793-file source")
    for key in ("candidate", "tree", "parent"):
        if not re.fullmatch(r"[0-9a-f]{40}", receipt[key]):
            raise RuntimeError(f"{key} must be a full commit SHA")
    if not re.fullmatch(r"[0-9a-f]{64}", receipt["manifest_sha256"]):
        raise RuntimeError("manifest SHA-256 is malformed")

    if git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() != [
        receipt["candidate"],
        receipt["tree"],
        receipt["parent"],
    ]:
        raise RuntimeError("source commit, tree, or parent differs from preparation receipt")
    if git(source, "branch", "--show-current") != "codex/standard-fab-v01105":
        raise RuntimeError("source branch differs from codex/standard-fab-v01105")
    if git(source, "status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("source checkout is dirty")
    rows = verify_manifest(source, manifest, receipt["manifest_sha256"])

    source_steps = registry((source / "e2e/src/material.rs").read_text())
    parent_text = git(source, "show", receipt["parent"] + ":e2e/src/material.rs")
    parent_steps = registry(parent_text)
    if len(parent_steps) != 443 or len(set(parent_steps)) != 443:
        raise RuntimeError("actual Carousel parent does not have 443 unique steps")
    if parent_steps[-6:] != CAROUSEL_STEPS:
        raise RuntimeError("actual parent does not end with the exact Carousel six-step tail")
    if len(source_steps) != EXPECTED_STEPS or len(set(source_steps)) != EXPECTED_STEPS:
        raise RuntimeError("Standard FAB source does not have 447 unique steps")
    if source_steps != parent_steps + FAB_STEPS:
        raise RuntimeError("Standard FAB registry is not the exact parent plus ordered four-step tail")

    template_pins_path = TEMPLATE / "pins.json"
    template_pins = json.loads(template_pins_path.read_text())
    if template_pins["mode"] != "actual" or template_pins["material_steps"] != parent_steps:
        raise RuntimeError("Carousel Browser template pins do not match the sealed 443-step parent")
    if set(template_pins["files"]) != TEMPLATE_FILES:
        raise RuntimeError("Carousel Browser template file inventory differs")
    for name, expected in template_pins["files"].items():
        path = TEMPLATE / name
        if not path.is_file() or path.is_symlink() or digest(path) != expected:
            raise RuntimeError(f"sealed Carousel runner template differs: {name}")
    template_receipt = json.loads((TEMPLATE / "candidate-receipt.json").read_text())
    if (
        template_receipt["candidate"] != template_pins["candidate"]
        or template_receipt["tree"] != template_pins["tree"]
        or template_receipt["parent"] != template_pins["parent"]
        or template_receipt["material_steps"] != 443
        or template_receipt["source_files"] != 789
        or template_receipt["manifest_sha256"] != template_pins["source_manifest_sha256"]
    ):
        raise RuntimeError("sealed Carousel template receipt does not match its 443-step registry")
    if digest(TEMPLATE / "source.sha256") != template_pins["source_manifest_sha256"]:
        raise RuntimeError("sealed Carousel template source manifest differs")

    runtime = (TEMPLATE / "runtime_common.py").read_text()
    runtime = replace_once(
        runtime,
        '"""Shared pin checks for the provisional Progress Indicators runtime."""',
        '"""Shared pin checks for the actual Standard FAB runtime."""',
        "runtime module description",
    )
    for name, pin_key in (
        ("EXPECTED_COMMIT", "candidate"),
        ("EXPECTED_TREE", "tree"),
        ("EXPECTED_PARENT", "parent"),
        ("EXPECTED_MANIFEST_SHA256", "source_manifest_sha256"),
    ):
        old_value = template_pins[pin_key]
        if f'{name} = "{old_value}"' not in runtime:
            raise RuntimeError(f"Carousel runner template pin differs: {name}")
        runtime = replace_pin(runtime, name, old_value, receipt[pin_key if pin_key != "source_manifest_sha256" else "manifest_sha256"])

    runtime = replace_once(
        runtime,
        "EXPECTED_STEPS = 443",
        f"EXPECTED_STEPS = {EXPECTED_STEPS}",
        "EXPECTED_STEPS",
    )
    runtime = replace_once(
        runtime,
        "Material registry is not the exact 443-step suite",
        "Material registry is not the exact 447-step suite",
        "runtime step-count message",
    )
    old_registry_guard = '''    prior = git(source, "show", parent + ":e2e/src/material.rs")
    block = prior.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    inherited = re.findall(r'"(M[0-9]+)"', block)
    require(len(inherited) == len(set(inherited)) == 437 and steps == inherited + ["M431", "M432", "M435", "M436", "M437", "M438"], "Carousel registry differs from exact parent plus six ordered steps")
    require({"M425", "M426", "M427", "M428", "M429", "M430"}.issubset(inherited), "inherited Progress steps are missing")'''
    new_registry_guard = '''    prior = git(source, "show", parent + ":e2e/src/material.rs")
    block = prior.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    inherited = re.findall(r'"(M[0-9]+)"', block)
    require(len(inherited) == 443 and len(set(inherited)) == 443
            and steps == inherited + ["M433", "M434", "M454", "M455"],
            "Standard FAB registry differs from exact parent plus four ordered steps")
    require(inherited[-6:] == ["M431", "M432", "M435", "M436", "M437", "M438"],
            "inherited Carousel tail differs from the exact six ordered steps")
    require({"M425", "M426", "M427", "M428", "M429", "M430"}.issubset(inherited),
            "inherited Progress steps are missing")'''
    runtime = replace_once(runtime, old_registry_guard, new_registry_guard, "registry ancestry guard")

    driver = (TEMPLATE / "run_browser.py").read_text()
    if driver.count("443") != 6:
        raise RuntimeError("Carousel runner step-count substitutions changed")
    driver = driver.replace("443", str(EXPECTED_STEPS))

    out.mkdir(mode=0o700)
    (out / "runtime_common.py").write_text(runtime)
    (out / "run_browser.py").write_text(driver)
    shutil.copy2(TEMPLATE / "observer.py", out / "observer.py")
    shutil.copy2(receipt_path, out / "candidate-receipt.json")
    shutil.copy2(manifest, out / "source.sha256")
    files = {
        path.name: digest(path)
        for path in sorted(out.iterdir())
        if path.is_file()
    }
    if set(files) != TEMPLATE_FILES:
        raise RuntimeError("generated runner file inventory differs")
    if hashlib.sha256((out / "source.sha256").read_bytes()).hexdigest() != receipt["manifest_sha256"]:
        raise RuntimeError("generated runner source manifest differs")
    evidence = {
        "mode": "standard-fab-actual",
        "receipt_sha256": args.receipt_sha256,
        "candidate": receipt["candidate"],
        "tree": receipt["tree"],
        "parent": receipt["parent"],
        "source_manifest_sha256": receipt["manifest_sha256"],
        "source_files": len(rows),
        "material_steps": source_steps,
        "files": files,
    }
    (out / "pins.json").write_text(json.dumps(evidence, indent=2) + "\n")
    print(json.dumps({"status": "PINNED", "candidate": receipt["candidate"],
                      "tree": receipt["tree"], "steps": len(source_steps), "out": str(out)}))


if __name__ == "__main__":
    main()

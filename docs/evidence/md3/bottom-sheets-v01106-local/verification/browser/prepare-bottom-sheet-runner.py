#!/usr/bin/env python3
"""Pin the exact 451-step Bottom Sheets headless Browser runner."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DURABLE = ROOT.parent
SOURCE = DURABLE / "bottom-sheet-v01106-actual"
MANIFEST = DURABLE / "receipts/bottom-sheet-v01106-actual-source.sha256"
RECEIPT = DURABLE / "receipts/bottom-sheet-v01106-actual-preparation.json"
TEMPLATE = HERE / "runner-preview-07"
TEMPLATE_SOURCE_MANIFEST = DURABLE / "receipts/bottom-sheets-provisional-07-source.sha256"
OUTPUT = HERE / "runner-actual-01"
EXPECTED_FILES = 798
EXPECTED_STEPS = 451
STANDARD_STEPS = ["M433", "M434", "M454", "M455"]
BOTTOM_SHEET_STEPS = ["M447", "M448", "M456", "M457"]
TEMPLATE_FILES = {
    "observer.py": "e3ad0e83d9c4f0527707ebd084346e60cdf39e8112c797fc421d8fe98ff2a69c",
    "run_browser.py": "c4024e91b27df8a14225494d2731ac88e56a2ba65e33818950bf650ed6d4ea78",
    "runtime_common.py": "e9b086ae2600b1b7dff53e4cc8381fea7301e6d7d568c1611699988d7673b54d",
}
TEMPLATE_COMMIT = "2ff2aad6243f5dad5c05b270a6484a2ad5072b4c"
TEMPLATE_TREE = "2da9e82216f1b255f2da16f50b9bf20dbbaee25e"
TEMPLATE_PARENT = "72aefe3cce25c15bf15301983a599e5f8d593d7a"
TEMPLATE_MANIFEST_SHA256 = "4309a8ce26a5143c26f577eed5d99bcd6fd296535bc02a3eca29940105c53e41"


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def git(repo, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(repo), *args],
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
    return replace_once(
        text,
        f'{name} = "{old_value}"',
        f'{name} = "{new_value}"',
        name,
    )


def verify_template():
    template_pins = json.loads((TEMPLATE / "pins.json").read_text())
    if (
        template_pins.get("scope") != "provisional only"
        or template_pins.get("commit") != TEMPLATE_COMMIT
        or template_pins.get("tree") != TEMPLATE_TREE
        or template_pins.get("parent") != TEMPLATE_PARENT
        or template_pins.get("source_manifest_sha256") != TEMPLATE_MANIFEST_SHA256
        or len(template_pins.get("steps", [])) != EXPECTED_STEPS
        or template_pins["steps"][-4:] != BOTTOM_SHEET_STEPS
        or template_pins.get("files") != TEMPLATE_FILES
    ):
        raise RuntimeError("sealed v7 Browser template pins differ")
    for name, expected in TEMPLATE_FILES.items():
        path = TEMPLATE / name
        if path.is_symlink() or not path.is_file() or digest(path) != expected:
            raise RuntimeError(f"sealed v7 Browser template differs: {name}")
    if (digest(TEMPLATE_SOURCE_MANIFEST) != TEMPLATE_MANIFEST_SHA256
            or len(TEMPLATE_SOURCE_MANIFEST.read_text().splitlines()) != EXPECTED_FILES):
        raise RuntimeError("sealed v7 Browser template manifest differs")
    return template_pins


def verify_manifest(source, manifest, expected_hash):
    if digest(manifest) != expected_hash:
        raise RuntimeError("source manifest digest differs from preparation receipt")
    rows = {}
    for line in manifest.read_text().splitlines():
        parts = line.split("  ", 1)
        if len(parts) != 2:
            raise RuntimeError("source manifest row is malformed")
        checksum, name = parts
        relative = PurePosixPath(name)
        if (
            not re.fullmatch(r"[0-9a-f]{64}", checksum)
            or relative.as_posix() != name
            or relative.is_absolute()
            or ".." in relative.parts
            or "\\" in name
            or name in rows
        ):
            raise RuntimeError("source manifest has an unsafe or duplicate path")
        rows[name] = checksum
    tracked = sorted(name for name in git(source, "ls-files", "-z").split("\0") if name)
    if sorted(rows) != tracked or len(rows) != EXPECTED_FILES:
        raise RuntimeError("source manifest does not cover exactly 798 tracked files")
    for name, expected in rows.items():
        path = source.joinpath(*PurePosixPath(name).parts)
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
    if receipt_path != RECEIPT or source != SOURCE or manifest != MANIFEST:
        raise RuntimeError("use the exact prepared Bottom Sheets source and receipts")
    if out != OUTPUT or out.exists():
        raise RuntimeError("output must be a fresh runner-actual-01 child")
    if digest(receipt_path) != args.receipt_sha256:
        raise RuntimeError("preparation receipt hash differs")

    receipt = json.loads(receipt_path.read_text())
    if (
        receipt.get("runtime") != "NOT_RUN"
        or receipt.get("material_steps") != EXPECTED_STEPS
        or receipt.get("source_files") != EXPECTED_FILES
        or receipt.get("standard_main_commit") != receipt.get("parent")
        or type(receipt.get("standard_pr")) is not int
        or receipt["standard_pr"] <= 0
    ):
        raise RuntimeError("preparation receipt is not the exact 451-step, 798-file source")
    for key in ("candidate", "tree", "parent"):
        if not re.fullmatch(r"[0-9a-f]{40}", receipt.get(key, "")):
            raise RuntimeError(f"{key} must be a full commit SHA")
    if not re.fullmatch(r"[0-9a-f]{64}", receipt.get("manifest_sha256", "")):
        raise RuntimeError("manifest SHA-256 is malformed")
    if git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() != [
        receipt["candidate"], receipt["tree"], receipt["parent"],
    ]:
        raise RuntimeError("source commit, tree, or parent differs from preparation receipt")
    if git(source, "branch", "--show-current") != "codex/bottom-sheets-v01106":
        raise RuntimeError("source branch differs from codex/bottom-sheets-v01106")
    if git(source, "status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("source checkout is dirty")
    rows = verify_manifest(source, manifest, receipt["manifest_sha256"])

    source_steps = registry((source / "e2e/src/material.rs").read_text())
    parent_text = git(source, "show", receipt["parent"] + ":e2e/src/material.rs")
    parent_steps = registry(parent_text)
    if len(parent_steps) != 447 or len(set(parent_steps)) != 447:
        raise RuntimeError("actual Standard FAB parent does not have 447 unique steps")
    if parent_steps[-4:] != STANDARD_STEPS:
        raise RuntimeError("actual parent does not end with the four ordered Standard FAB steps")
    if len(source_steps) != EXPECTED_STEPS or len(set(source_steps)) != EXPECTED_STEPS:
        raise RuntimeError("Bottom Sheets source does not have 451 unique steps")
    if source_steps != parent_steps + BOTTOM_SHEET_STEPS:
        raise RuntimeError("Bottom Sheets registry is not the exact parent plus four ordered steps")
    if not {f"M{i}" for i in range(425, 431)}.issubset(parent_steps):
        raise RuntimeError("inherited Progress steps are missing")
    if not {"M431", "M432", "M435", "M436", "M437", "M438"}.issubset(parent_steps):
        raise RuntimeError("inherited Carousel steps are missing")

    template_pins = verify_template()
    runtime = (TEMPLATE / "runtime_common.py").read_text()
    for name, key in (
        ("EXPECTED_COMMIT", "candidate"),
        ("EXPECTED_TREE", "tree"),
        ("EXPECTED_PARENT", "parent"),
        ("EXPECTED_MANIFEST_SHA256", "manifest_sha256"),
    ):
        runtime = replace_pin(runtime, name, template_pins[
            {"EXPECTED_COMMIT": "commit", "EXPECTED_TREE": "tree",
             "EXPECTED_PARENT": "parent", "EXPECTED_MANIFEST_SHA256": "source_manifest_sha256"}[name]
        ], receipt[key])
    runtime = replace_once(
        runtime,
        'prior = git(source, "show", "da6abeb89ef724717337eec1e3fd78317ab87933:e2e/src/material.rs")',
        'prior = git(source, "show", parent + ":e2e/src/material.rs")',
        "dynamic actual-parent registry lookup",
    )
    driver = (TEMPLATE / "run_browser.py").read_text()
    if driver.count("451") != 6:
        raise RuntimeError("sealed runner step-count substitutions changed")

    out.mkdir(mode=0o700)
    (out / "runtime_common.py").write_text(runtime)
    shutil.copy2(TEMPLATE / "run_browser.py", out / "run_browser.py")
    shutil.copy2(TEMPLATE / "observer.py", out / "observer.py")
    shutil.copy2(receipt_path, out / "candidate-receipt.json")
    shutil.copy2(manifest, out / "source.sha256")
    files = {path.name: digest(path) for path in sorted(out.iterdir()) if path.is_file()}
    evidence = {
        "mode": "bottom-sheets-actual",
        "receipt_sha256": args.receipt_sha256,
        "candidate": receipt["candidate"],
        "tree": receipt["tree"],
        "parent": receipt["parent"],
        "standard_pr": receipt["standard_pr"],
        "source_manifest_sha256": receipt["manifest_sha256"],
        "source_files": len(rows),
        "parent_material_steps": parent_steps,
        "material_steps": source_steps,
        "files": files,
    }
    (out / "pins.json").write_text(json.dumps(evidence, indent=2) + "\n")
    print(json.dumps({"status": "PINNED", "candidate": receipt["candidate"],
                      "tree": receipt["tree"], "steps": len(source_steps), "out": str(out)}))


if __name__ == "__main__":
    main()

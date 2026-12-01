#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Bind the completed v0.1.101 stock build to the Cards runtime readers."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

KIT = Path(__file__).resolve().parent
SOURCE = Path("/tmp/surface-md3-recovery/cards-v01101-after-tabs-pr288").resolve(strict=True)
BUILD = KIT / "build"
COMMIT = "122d8da4545443770125b8cca67f5ab4b32aa859"
TREE = "23b918ca54ecb9511c92ed440a943fae546be6f3"
PARENT = "e5fecb8d3ae6b0c4b67840d6fe1edf43314a6b32"
PYTHON = "/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3"
MARKERS = (
    "crates/surface-material/src/card.rs::clip_rounded_descendant_paint",
    "examples/material-gallery/src/card_demo.rs::card-artwork-fixture-toggle",
)
EXPECTED_TAIL = ["M441", "M442", "M423", "M439", "M440", "M453"]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(SOURCE), *args],
        text=True, env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).strip()


def check_manifest(path, root):
    rows = path.read_text().splitlines()
    seen = set()
    for row in rows:
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
        if match is None:
            raise RuntimeError(f"bad manifest row: {path}")
        expected, relative = match.groups()
        rel = Path(relative)
        if rel.is_absolute() or ".." in rel.parts or relative in seen:
            raise RuntimeError(f"unsafe or duplicate manifest path: {relative}")
        seen.add(relative)
        item = root / rel
        if item.is_symlink() or not item.is_file() or sha(item) != expected:
            raise RuntimeError(f"manifest file differs: {relative}")
    return rows


def main():
    if Path(sys.executable).resolve() != Path(PYTHON).resolve():
        raise RuntimeError(f"use the pinned Python: {PYTHON}")
    pins = git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
    if pins != [COMMIT, TREE, PARENT] or git("status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("Cards candidate source revision or clean tree differs")
    source_manifest = KIT / "source.sha256"
    marker = BUILD / "BUILD-COMPLETE"
    stock = BUILD / "stock.sha256"
    native_manifest = BUILD / "native" / "SHA256SUMS"
    required = (source_manifest, marker, stock, native_manifest)
    if not all(path.is_file() and not path.is_symlink() for path in required):
        raise RuntimeError("full build receipt is incomplete; bind only after BUILD-COMPLETE and both manifests exist")
    source_rows = check_manifest(source_manifest, SOURCE)
    tracked = git("ls-tree", "-r", "--name-only", "HEAD").splitlines()
    if sorted(line.split("  ", 1)[1] for line in source_rows) != sorted(tracked):
        raise RuntimeError("source manifest paths differ from candidate Git tree")
    source_manifest_sha = sha(source_manifest)
    if marker.read_text().splitlines() != [TREE, source_manifest_sha]:
        raise RuntimeError("BUILD-COMPLETE does not bind this Cards source and manifest")
    stock_rows = check_manifest(stock, BUILD)
    stock_names = {line.split("  ", 1)[1] for line in stock_rows}
    required_stock = {
        "stock/debug/surface-e2e",
        "stock/web/release/material-gallery/index.html",
    }
    if not required_stock <= stock_names:
        raise RuntimeError("stock manifest omits the E2E runner or Web Gallery entry")
    native_rows = check_manifest(native_manifest, native_manifest.parent)
    native_names = {line.split("  ", 1)[1] for line in native_rows}
    if native_names != {"surface-devtools", "surface-material-gallery"}:
        raise RuntimeError("native manifest must contain the two stock executables exactly")
    material = (SOURCE / "e2e/src/material.rs").read_text()
    registry = material.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    if len(steps) != 427 or len(steps) != len(set(steps)) or steps[-6:] != EXPECTED_TAIL:
        raise RuntimeError(f"Cards Material registry differs: count={len(steps)} tail={steps[-6:]}")
    for marker_text in MARKERS:
        relative, marker_value = marker_text.split("::", 1)
        if marker_value not in (SOURCE / relative).read_text():
            raise RuntimeError(f"required Card source marker missing: {relative}")

    native_reader = KIT / "native-reader"
    browser_reader = KIT / "browser-reader"
    native_config = native_reader / "config.json"
    browser_config = browser_reader / "full-config.json"
    if native_config.exists() or browser_config.exists():
        raise RuntimeError("runtime configs already exist; preserve existing pins and outputs")
    subprocess.run([
        PYTHON, "-E", "-B", str(native_reader / "create-config-q111.py"),
        "--source", str(SOURCE), "--source-commit", COMMIT, "--source-tree", TREE,
        "--source-parent", PARENT, "--source-files", str(len(tracked)),
        "--source-manifest", str(source_manifest), "--source-manifest-sha256", source_manifest_sha,
        "--build", str(BUILD), "--build-complete-sha256", sha(marker),
        "--stock-manifest-sha256", sha(stock), "--native-manifest-sha256", sha(native_manifest),
        "--require-source-marker", MARKERS[0], "--require-source-marker", MARKERS[1],
        "--out", str(native_config),
    ], check=True)
    runner = BUILD / "stock/debug/surface-e2e"
    browser_pins = {
        "source": str(SOURCE), "source_commit": COMMIT, "source_tree": TREE,
        "runner": str(runner), "runner_sha256": sha(runner),
        "reader_sha256": sha(browser_reader / "verify_pixels.py"),
        "source_manifest_sha256": source_manifest_sha,
        "stock_manifest_sha256": sha(stock), "steps": steps,
    }
    browser_config.write_text(json.dumps(browser_pins, indent=2) + "\n")
    reader_files = sorted(
        path for folder in (native_reader, browser_reader)
        for path in folder.iterdir() if path.is_file() and path.name not in {"reader-inputs.sha256"}
    )
    manifest = KIT / "reader-inputs.sha256"
    manifest.write_text("".join(f"{sha(path)}  {path.relative_to(KIT).as_posix()}\n" for path in reader_files))
    state = {
        "source_commit": COMMIT, "source_tree": TREE, "source_parent": PARENT,
        "source_manifest_sha256": source_manifest_sha,
        "build_complete_sha256": sha(marker), "stock_manifest_sha256": sha(stock),
        "native_manifest_sha256": sha(native_manifest),
        "native_config_sha256": sha(native_config),
        "browser_config_sha256": sha(browser_config),
        "reader_inputs_sha256": sha(manifest), "steps": steps,
        "native_output": str(native_reader / "run-01"),
        "browser_output": str(browser_reader / "run-01"),
    }
    state_path = KIT / "runtime-pins.json"
    if state_path.exists():
        raise RuntimeError("runtime-pins.json already exists")
    state_path.write_text(json.dumps(state, indent=2) + "\n")
    print(json.dumps({"status": "BOUND", "source_commit": COMMIT, "source_tree": TREE,
                      "steps": len(steps), "native_config_sha256": sha(native_config),
                      "browser_config_sha256": sha(browser_config),
                      "reader_inputs_sha256": sha(manifest)}, indent=2))


if __name__ == "__main__":
    main()

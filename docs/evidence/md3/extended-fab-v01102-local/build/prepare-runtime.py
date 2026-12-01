#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Bind exact Extended FAB Native and Browser readers after stock build completion."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

KIT = Path(__file__).resolve().parent
SOURCE = Path("/tmp/surface-md3-recovery/extended-fab-v01102-candidate").resolve(strict=True)
BUILD = KIT / "build"
COMMIT = "51c37ec81c77fa5f38135b95e8c2205cc1d18c4c"
TREE = "0b06859fc2b1c0e470c82bf33ad619e2e66934fc"
PARENT = "122d8da4545443770125b8cca67f5ab4b32aa859"
PYTHON = "/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3"
EXPECTED_TAIL = ["M423", "M439", "M440", "M453", "M424", "M451"]


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(SOURCE), *args], text=True,
        env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).strip()


def main():
    if Path(sys.executable).resolve() != Path(PYTHON).resolve():
        raise RuntimeError(f"use the pinned Python: {PYTHON}")
    if git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() != [COMMIT, TREE, PARENT]:
        raise RuntimeError("candidate source commit, tree, or parent differs")
    if git("status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("candidate source worktree is dirty")
    source_manifest = KIT / "source.sha256"
    native_source_manifest = KIT / "native-reader/source.sha256"
    marker = BUILD / "BUILD-COMPLETE"
    stock = BUILD / "stock.sha256"
    native_manifest = BUILD / "native/SHA256SUMS"
    if not all(path.is_file() and not path.is_symlink()
               for path in (source_manifest, native_source_manifest, marker, stock, native_manifest)):
        raise RuntimeError("build receipt is incomplete; wait for BUILD-COMPLETE and both manifests")
    if source_manifest.read_bytes() != native_source_manifest.read_bytes():
        raise RuntimeError("controller and Native source manifests differ")
    source_sha = sha(source_manifest)
    if marker.read_text().splitlines() != [TREE, source_sha]:
        raise RuntimeError("BUILD-COMPLETE does not bind this source and manifest")
    if sha(native_source_manifest) != json.loads((KIT / "native-reader/pins.json").read_text())["source_manifest_sha256"]:
        raise RuntimeError("Native toolkit source pin differs from the stock build")

    material = (SOURCE / "e2e/src/material.rs").read_text()
    registry = material.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    if len(steps) != 429 or len(steps) != len(set(steps)) or steps[-6:] != EXPECTED_TAIL:
        raise RuntimeError(f"Material registry differs: count={len(steps)} tail={steps[-6:]}")
    stock_names = set()
    for line in stock.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (stock/.+)", line)
        if match is None:
            raise RuntimeError("malformed stock manifest")
        checksum, relative = match.groups()
        path = BUILD / relative
        if path.is_symlink() or not path.is_file() or sha(path) != checksum:
            raise RuntimeError(f"stock artifact differs: {relative}")
        stock_names.add(relative)
    needed = {"stock/debug/surface-e2e", "stock/web/release/material-gallery/index.html"}
    if not needed <= stock_names:
        raise RuntimeError("stock manifest omits the E2E runner or Web Gallery entry")

    native_reader = KIT / "native-reader"
    browser_reader = KIT / "browser-reader"
    native_config = native_reader / "config.json"
    browser_config = browser_reader / "full-config.json"
    pins_path = KIT / "runtime-pins.json"
    if any(path.exists() for path in (native_config, browser_config, pins_path)):
        raise RuntimeError("runtime binding files already exist; preserve existing pins")
    subprocess.run([
        PYTHON, "-E", "-B", str(native_reader / "create-config.py"),
        "--bind-build", "--build", str(BUILD), "--out", str(native_config),
    ], check=True, stdout=subprocess.DEVNULL)
    native_pins = json.loads(native_config.read_text())
    runner = BUILD / "stock/debug/surface-e2e"
    browser_pins = {
        "source": str(SOURCE), "source_commit": COMMIT, "source_tree": TREE,
        "runner": str(runner), "runner_sha256": sha(runner),
        "reader_sha256": sha(browser_reader / "verify_pixels.py"),
        "source_manifest_sha256": source_sha, "stock_manifest_sha256": sha(stock),
        "steps": steps,
    }
    browser_config.write_text(json.dumps(browser_pins, indent=2) + "\n")
    reader_files = sorted(
        path for folder in (native_reader, browser_reader)
        for path in folder.iterdir() if path.is_file() and path.name != "reader-inputs.sha256"
    )
    reader_manifest = KIT / "reader-inputs.sha256"
    reader_manifest.write_text("".join(
        f"{sha(path)}  {path.relative_to(KIT).as_posix()}\n" for path in reader_files
    ))
    state = {
        "source_commit": COMMIT, "source_tree": TREE, "source_parent": PARENT,
        "source_manifest_sha256": source_sha, "build_complete_sha256": sha(marker),
        "stock_manifest_sha256": sha(stock), "native_manifest_sha256": sha(native_manifest),
        "native_config_sha256": sha(native_config), "browser_config_sha256": sha(browser_config),
        "reader_inputs_sha256": sha(reader_manifest), "steps": steps,
        "native_output": str(native_reader / "run-01"),
        "browser_output": str(browser_reader / "run-01"),
        "native_endpoint_limitation": "reduced-motion endpoints only; intermediate motion is not claimed",
    }
    pins_path.write_text(json.dumps(state, indent=2) + "\n")
    print(json.dumps({
        "status": "BOUND", "source_commit": COMMIT, "source_tree": TREE,
        "steps": len(steps), "native_config_sha256": sha(native_config),
        "browser_config_sha256": sha(browser_config),
        "reader_inputs_sha256": sha(reader_manifest),
        "native_source_manifest_sha256": native_pins["source_manifest_sha256"],
    }, indent=2))


if __name__ == "__main__":
    main()

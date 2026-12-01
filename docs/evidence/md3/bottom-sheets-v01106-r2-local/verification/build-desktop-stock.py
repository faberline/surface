#!/usr/bin/env python3
"""Build the stock native and Web binaries from the exact desktop Bottom Sheets source."""

import argparse
import importlib.util
import json
from pathlib import Path
import re
import shutil

KIT = Path(__file__).resolve().parent
ROOT = KIT.parent
SOURCE = ROOT / "bottom-sheet-v01106-r2-actual"
RECEIPTS = ROOT / "receipts"
PIN = RECEIPTS / "bottom-sheet-v01106-r2-actual-preparation.json"
MANIFEST = RECEIPTS / "bottom-sheet-v01106-r2-actual-source.sha256"
BRANCH = "codex/bottom-sheets-v01106-r2"
BASE = "1db887ccc747c57a1982aaf15f9886c44f71d144"
SUFFIX = ["M447", "M448", "M456", "M457", "M462", "M463"]

spec = importlib.util.spec_from_file_location("stock_build", ROOT / "badge-audit/build-exact.py")
stock = importlib.util.module_from_spec(spec)
spec.loader.exec_module(stock)


def registry(text):
    declarations = text.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    return re.findall(r'"(M[0-9]+)"', declarations)


def verify_source(pin):
    git = stock.git
    keys = ("candidate", "tree", "parent")
    expected = [pin[key] for key in keys]
    stock.need(expected[2] == BASE
               and git(SOURCE, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == expected
               and git(SOURCE, "branch", "--show-current").strip() == BRANCH
               and not git(SOURCE, "status", "--porcelain", "--untracked-files=all"),
               "desktop Bottom Sheets worktree differs")
    paths = sorted(path for path in git(SOURCE, "ls-files", "-z").split("\0") if path)
    stock.need(all((SOURCE / path).is_file() and not (SOURCE / path).is_symlink()
                   and (SOURCE / path).resolve().is_relative_to(SOURCE) for path in paths),
               "unsafe path in desktop Bottom Sheets source")
    rows = "".join(f"{stock.sha(SOURCE / path)}  {path}\n" for path in paths)
    stock.need(rows == MANIFEST.read_text() and stock.sha(MANIFEST) == pin["manifest_sha256"]
               and len(paths) == pin["source_files"] == 798,
               "desktop Bottom Sheets source manifest differs")
    steps = registry((SOURCE / "e2e/src/material.rs").read_text())
    base_steps = registry(git(SOURCE, "show", f"{BASE}:e2e/src/material.rs"))
    stock.need(steps == base_steps + SUFFIX and len(steps) == len(set(steps)) == pin["material_steps"] == 453,
               "desktop Bottom Sheets registry differs")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pin-sha256", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    out = args.out.resolve()
    stock.need(out.parent == RECEIPTS and out.name.startswith("bottom-sheet-v01106-r2-")
               and not out.exists(), "choose a new desktop Bottom Sheets build receipt")
    stock.need(stock.sha(PIN) == args.pin_sha256, "private preparation pin differs")
    pin = json.loads(PIN.read_text())
    stock.need(pin["runtime"] == "NOT_RUN" and pin["branch"] == BRANCH,
               "desktop Bottom Sheets preparation differs")
    target = Path("/tmp/cargo-target", f"surface-{SOURCE.name}").resolve()
    stock.need(not (target / out.name).exists(), "desktop Bottom Sheets build output already exists")
    rows = verify_source(pin)
    env = stock.build_env(target)
    out.mkdir(mode=0o700)
    (out / "source-before.sha256").write_text(rows)
    bundle = stock.build_stock(SOURCE, target, out, env, out / "commands.jsonl")
    (out / "source-after.sha256").write_text(verify_source(pin))
    (bundle / "BUILD-COMPLETE").write_text(f'{pin["tree"]}\n{pin["manifest_sha256"]}\n')
    pins = out / "build-pins"
    pins.mkdir()
    for name in ("BUILD-COMPLETE", "stock.sha256"):
        shutil.copy2(bundle / name, pins / name)
    shutil.copy2(bundle / "native/SHA256SUMS", pins / "native.sha256")
    identity = {key: pin[key] for key in ("candidate", "tree", "parent", "manifest_sha256",
                                         "source_files", "material_steps")}
    (out / "build.json").write_text(json.dumps({"status": "PASS", "mode": "stock", **identity}, indent=2) + "\n")
    print(f"Desktop Bottom Sheets stock build passed for {pin['candidate']}")


if __name__ == "__main__":
    main()

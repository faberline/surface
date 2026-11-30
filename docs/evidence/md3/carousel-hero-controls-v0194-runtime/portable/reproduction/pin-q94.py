#!/usr/bin/env python3
"""Bind exact q94 source and the later stock build to replay configs."""
import argparse
from hashlib import file_digest
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent
SOURCE = Path("/private/tmp/surface-md3-v0194-actual-main.20261130/surface").resolve()
MANIFEST = (ROOT / "source-q94-r2.sha256").resolve()
EXPECTED_COMMIT = "d8a1466cb2f06cef326a08dc2ba7a82aa71093dd"
EXPECTED_TREE = "4f6a626fc1aea35505bc7988defcc88e39835fbd"
EXPECTED_SOURCE_SHA = "18530a9a3a8a2d2ec09280f51288671112239042bac0bc8653a5bb63993bf178"
EXPECTED_FILES = 730


def sha(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def git(*args):
    return subprocess.check_output(["git", "-C", str(SOURCE), *args], text=True).strip()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--check-source-only", action="store_true")
parser.add_argument("--output", type=Path)
parser.add_argument("--native-output", type=Path)
args = parser.parse_args()
if not args.check_source_only:
    assert args.output and args.native_output, "provide both outputs after build-r2 completes"
commit, tree = git("rev-parse", "HEAD", "HEAD^{tree}").splitlines()
entries = MANIFEST.read_text().splitlines()
status = git("--no-optional-locks", "status", "--porcelain", "--untracked-files=all")
assert re.fullmatch(r"[0-9a-f]{64}", EXPECTED_SOURCE_SHA)
assert (commit, tree, sha(MANIFEST), len(entries), status) == (
    EXPECTED_COMMIT, EXPECTED_TREE, EXPECTED_SOURCE_SHA, EXPECTED_FILES, ""
), "q94 source pin, exact manifest SHA, inventory, or clean state differs"
for row in entries:
    digest, relative = row.split("  ", 1)
    assert re.fullmatch(r"[0-9a-f]{64}", digest)
    assert sha(SOURCE / relative) == digest, f"source hash differs: {relative}"
if args.check_source_only:
    print("PASS q94 source, 64-character manifest SHA, all file hashes, and clean revision")
    raise SystemExit(0)

build = (ROOT / "build-r2").resolve(strict=True)
runner = build / "stock/debug/surface-e2e"
stock = build / "stock.sha256"
binary_manifest = build / "native/SHA256SUMS"
assert (build / "BUILD-COMPLETE").read_text().splitlines() == [tree, EXPECTED_SOURCE_SHA]
assert runner.is_file() and stock.is_file() and binary_manifest.is_file()

common = {
    "source": str(SOURCE), "source_manifest": str(MANIFEST),
    "source_sha256": EXPECTED_SOURCE_SHA, "source_files": EXPECTED_FILES,
    "source_commit": commit, "source_tree": tree,
}
browser = {
    **common, "build_root": str(build), "build_manifest": str(stock),
    "build_sha256": sha(stock), "build_files": len(stock.read_text().splitlines()),
    "runner": str(runner), "runner_sha256": sha(runner),
    "web_root": str(build / "stock/web/release"),
}
native = {
    **{key: value for key, value in common.items()
       if key not in {"source_manifest", "source_sha256"}},
    "binary_manifest": str(binary_manifest), "binary_sha256": sha(binary_manifest),
}
for path, payload in ((args.output, browser), (args.native_output, native)):
    with path.open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
    print(f"{sha(path)}  {path}")

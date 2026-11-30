#!/usr/bin/env python3
"""Bind the exact q92 source and stock build to local replay configs."""
import argparse
from hashlib import file_digest
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent
SOURCE = Path("/private/tmp/surface-md3-v0192-verified-main.KMkLXPBQ/surface").resolve()
MANIFEST = Path("/private/tmp/surface-md3-v0192-verified-main.KMkLXPBQ/runtime-kit/source-q92-r2-final.sha256").resolve()
EXPECTED_COMMIT = "44defd0e44c6da6b0e5d28a44a9a5939d6edf0ff"
EXPECTED_TREE = "5de3ba361ef02f423905eefbeaa0320267490df6"
EXPECTED_SOURCE_SHA = "3ccefea132e5e46e7a760f69c805af1b310218275ec93e906f2af3473b117be8"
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
    assert args.output and args.native_output, "provide both output paths after build-r2 completes"
commit, tree, parent = git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
assert parent == 'b5a454c87ae9823584d4c24b03c0f6e3f75595c0'
entries = MANIFEST.read_text().splitlines()
status = git("--no-optional-locks", "status", "--porcelain", "--untracked-files=all")
assert re.fullmatch(r"[0-9a-f]{64}", EXPECTED_SOURCE_SHA)
assert (commit, tree, sha(MANIFEST), len(entries), status) == (
    EXPECTED_COMMIT, EXPECTED_TREE, EXPECTED_SOURCE_SHA, EXPECTED_FILES, ""
), "q92 R2 source pin, 64-character manifest SHA-256, inventory, or clean state differs"
for row in entries:
    digest, relative = row.split("  ", 1)
    assert re.fullmatch(r"[0-9a-f]{64}", digest)
    assert sha(SOURCE / relative) == digest, f"source file hash differs: {relative}"
if args.check_source_only:
    print("PASS q92 R2 source, exact manifest SHA, and clean source pin")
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
    **{key: value for key, value in common.items() if key != "source_manifest" and key != "source_sha256"},
    "binary_manifest": str(binary_manifest), "binary_sha256": sha(binary_manifest),
}
for path, payload in ((args.output, browser), (args.native_output, native)):
    with path.open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(payload, indent=2, sort_keys=True) + "\n")
    print(f"{sha(path)}  {path}")

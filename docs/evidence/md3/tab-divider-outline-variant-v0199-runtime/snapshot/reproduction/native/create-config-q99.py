#!/usr/bin/env python3
"""Bind the final q99 source and stock native build to a fresh config."""
import argparse
import hashlib
import json
import re
import subprocess
from pathlib import Path

COMMIT = "3361c50016bfb3ee5d520a0dd8f66280f9f3d66a"
TREE = "8e54430883cffefb856ba46cc4ff5d570f5abe83"
PARENT = "15f53bb689386eb4eba4a23007c0a9a41cb6fea6"
SOURCE_SHA = "dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad"
FILES = 735
SHA = re.compile(r"[0-9a-f]{64}\Z")


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--source-manifest", type=Path, required=True)
    parser.add_argument("--build", type=Path, required=True)
    parser.add_argument("--build-complete-sha256", required=True)
    parser.add_argument("--stock-manifest-sha256", required=True)
    parser.add_argument("--binary-manifest-sha256", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    source = args.source.resolve(strict=True)
    source_manifest = args.source_manifest.resolve(strict=True)
    build = args.build.resolve(strict=True)
    tracked = subprocess.check_output(
        ["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"],
        text=True,
    ).splitlines()
    rev = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^"],
        text=True,
    ).splitlines()
    if rev != [COMMIT, TREE, PARENT] or len(tracked) != FILES:
        parser.error("source commit, tree, parent, or file count differs")
    if digest(source_manifest) != SOURCE_SHA or len(source_manifest.read_text().splitlines()) != FILES:
        parser.error("source manifest differs")

    marker = build / "BUILD-COMPLETE"
    stock = build / "stock.sha256"
    binary = build / "native" / "SHA256SUMS"
    expected = {
        "build_complete_sha256": args.build_complete_sha256,
        "stock_manifest_sha256": args.stock_manifest_sha256,
        "binary_manifest_sha256": args.binary_manifest_sha256,
    }
    if any(not SHA.fullmatch(value) for value in expected.values()):
        parser.error("all supplied build hashes must be full lowercase SHA-256 values")
    if digest(marker) != expected["build_complete_sha256"]:
        parser.error("BUILD-COMPLETE digest differs")
    if marker.read_text().splitlines() != [TREE, SOURCE_SHA]:
        parser.error("BUILD-COMPLETE source pins differ")
    if digest(stock) != expected["stock_manifest_sha256"]:
        parser.error("stock manifest digest differs")
    if digest(binary) != expected["binary_manifest_sha256"]:
        parser.error("native manifest digest differs")

    config = {
        "source": str(source), "source_commit": COMMIT, "source_tree": TREE,
        "source_parent": PARENT, "source_files": FILES,
        "source_manifest": str(source_manifest),
        "source_manifest_sha256": SOURCE_SHA,
        "build": str(build), "build_complete_sha256": expected["build_complete_sha256"],
        "stock_manifest": str(stock),
        "stock_manifest_sha256": expected["stock_manifest_sha256"],
        "binary_manifest": str(binary),
        "binary_manifest_sha256": expected["binary_manifest_sha256"],
    }
    with args.out.open("x", encoding="utf-8") as output:
        output.write(json.dumps(config, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()

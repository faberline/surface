#!/usr/bin/env python3
"""Create a replay config from explicitly supplied source and binary pins."""
import argparse
import json
import re
from pathlib import Path


parser = argparse.ArgumentParser()
parser.add_argument("--source", required=True)
parser.add_argument("--source-commit", required=True)
parser.add_argument("--source-tree", required=True)
parser.add_argument("--source-files", required=True, type=int)
parser.add_argument("--binary-manifest", required=True)
parser.add_argument("--binary-sha256", required=True)
parser.add_argument("--out", required=True)
args = parser.parse_args()

for name in ("source_commit", "source_tree"):
    if not re.fullmatch(r"[0-9a-f]{40}", getattr(args, name)):
        parser.error(f"{name} must be a full lowercase Git SHA")
if not re.fullmatch(r"[0-9a-f]{64}", args.binary_sha256):
    parser.error("binary-sha256 must be a full lowercase SHA-256")
if args.source_files < 1:
    parser.error("source-files must be positive")
if not Path(args.source).is_absolute() or not Path(args.binary_manifest).is_absolute():
    parser.error("source and binary-manifest paths must be absolute")

config = {
    "source": args.source,
    "source_commit": args.source_commit,
    "source_tree": args.source_tree,
    "source_files": args.source_files,
    "binary_manifest": args.binary_manifest,
    "binary_sha256": args.binary_sha256,
}
with Path(args.out).open("x", encoding="utf-8") as output:
    json.dump(config, output, indent=2)
    output.write("\n")

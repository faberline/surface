#!/usr/bin/env python3
"""Pin a clean source tree and explicit native binary manifest."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

SHA1 = re.compile(r"[0-9a-f]{40}")
SHA256 = re.compile(r"[0-9a-f]{64}")


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(block)
    return value.hexdigest()


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--source", required=True)
parser.add_argument("--source-commit", required=True)
parser.add_argument("--source-tree", required=True)
parser.add_argument("--source-manifest-out", required=True)
parser.add_argument("--binary-manifest", required=True)
parser.add_argument("--binary-sha256", required=True)
parser.add_argument("--out", required=True)
args = parser.parse_args()
if not SHA1.fullmatch(args.source_commit) or not SHA1.fullmatch(args.source_tree):
    parser.error("source commit and tree must be full lowercase Git SHAs")
if not SHA256.fullmatch(args.binary_sha256):
    parser.error("binary-sha256 must be a full lowercase SHA-256")

if not Path(args.source).is_absolute():
    parser.error("source path must be absolute")
source = Path(args.source).resolve(strict=True)
manifest_out = Path(args.source_manifest_out)
output = Path(args.out)
binary_manifest = Path(args.binary_manifest).resolve(strict=True)
for name, path in (("source", source), ("source manifest", manifest_out),
                   ("binary manifest", binary_manifest), ("config output", output)):
    if not path.is_absolute():
        parser.error(f"{name} path must be absolute")
if manifest_out.resolve().is_relative_to(source) or output.resolve().is_relative_to(source):
    parser.error("manifest and config outputs must stay outside the source tree")
if digest(binary_manifest) != args.binary_sha256:
    parser.error("binary manifest SHA-256 differs from the supplied pin")

env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
revision = subprocess.check_output(
    ["git", "-C", str(source), "rev-parse", "HEAD", "HEAD^{tree}"],
    text=True, env=env).splitlines()
status = subprocess.check_output(
    ["git", "-C", str(source), "status", "--porcelain", "--untracked-files=all"],
    text=True, env=env)
if revision != [args.source_commit, args.source_tree] or status:
    parser.error("source commit, tree, or clean status differs from supplied pins")
names = subprocess.check_output(
    ["git", "-C", str(source), "ls-tree", "-r", "--name-only", "HEAD"],
    text=True, env=env).splitlines()
rows = []
for name in names:
    path = source / name
    if not path.is_file() or path.is_symlink():
        parser.error(f"unsupported tracked source file: {name}")
    rows.append(f"{digest(path)}  {name}\n")
manifest_out.open("x", encoding="utf-8").writelines(rows)
config = {
    "source": str(source),
    "source_manifest": str(manifest_out),
    "source_sha256": digest(manifest_out),
    "source_commit": args.source_commit,
    "source_tree": args.source_tree,
    "source_files": len(rows),
    "binary_manifest": str(binary_manifest),
    "binary_sha256": args.binary_sha256,
}
with output.open("x", encoding="utf-8") as stream:
    json.dump(config, stream, indent=2, sort_keys=True)
    stream.write("\n")

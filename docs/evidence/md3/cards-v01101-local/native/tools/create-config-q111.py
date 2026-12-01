#!/usr/bin/env python3
"""Bind the controller's exact q111 source and stock native build."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

SHA = re.compile(r"[0-9a-f]{64}\Z")
GIT_SHA = re.compile(r"[0-9a-f]{40}\Z")


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def fail(message):
    raise SystemExit(message)


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args],
        text=True, env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--source-commit", required=True)
    parser.add_argument("--source-tree", required=True)
    parser.add_argument("--source-parent", required=True)
    parser.add_argument("--source-files", type=int, required=True)
    parser.add_argument("--source-manifest", type=Path, required=True)
    parser.add_argument("--source-manifest-sha256", required=True)
    parser.add_argument("--build", type=Path, required=True)
    parser.add_argument("--build-complete-sha256", required=True)
    parser.add_argument("--stock-manifest-sha256", required=True)
    parser.add_argument("--native-manifest-sha256", required=True)
    parser.add_argument(
        "--require-source-marker", action="append", default=[], metavar="PATH::TEXT",
        help="require a literal feature marker in a tracked source file (repeatable)",
    )
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()

    for name in ("source_commit", "source_tree", "source_parent"):
        if not GIT_SHA.fullmatch(getattr(args, name)):
            parser.error(f"{name} must be a full lowercase Git SHA")
    for name in ("source_manifest_sha256", "build_complete_sha256",
                 "stock_manifest_sha256", "native_manifest_sha256"):
        if not SHA.fullmatch(getattr(args, name)):
            parser.error(f"{name} must be a full lowercase SHA-256")
    if args.source_files < 1:
        parser.error("source-files must be positive")

    source = args.source.resolve(strict=True)
    manifest = args.source_manifest.resolve(strict=True)
    build = args.build.resolve(strict=True)
    pins = git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
    expected = [args.source_commit, args.source_tree, args.source_parent]
    tracked = git(source, "ls-tree", "-r", "--name-only", "HEAD").splitlines()
    dirty = git(source, "status", "--porcelain", "--untracked-files=all")
    if pins != expected or len(tracked) != args.source_files or dirty:
        parser.error("source pins, file count, or clean status differ")
    manifest_rows = manifest.read_text(encoding="utf-8").splitlines()
    if digest(manifest) != args.source_manifest_sha256 or len(manifest_rows) != args.source_files:
        parser.error("source manifest hash or file count differs")
    manifest_paths = []
    for row in manifest_rows:
        match = re.fullmatch(r"[0-9a-f]{64}  (.+)", row)
        if match is None:
            parser.error("source manifest has a malformed row")
        manifest_paths.append(match.group(1))
    if sorted(manifest_paths) != sorted(tracked):
        parser.error("source manifest paths differ from tracked source paths")
    for entry in args.require_source_marker:
        relative, separator, marker_text = entry.partition("::")
        if not separator or not relative or not marker_text:
            parser.error("source markers must use PATH::TEXT")
        marker_path = source / relative
        if relative not in tracked or marker_text not in marker_path.read_text(encoding="utf-8"):
            parser.error(f"required source marker is missing: {relative}")

    marker = build / "BUILD-COMPLETE"
    stock = build / "stock.sha256"
    native = build / "native" / "SHA256SUMS"
    if digest(marker) != args.build_complete_sha256:
        parser.error("BUILD-COMPLETE digest differs")
    if marker.read_text(encoding="utf-8").splitlines() != [args.source_tree,
                                                            args.source_manifest_sha256]:
        parser.error("BUILD-COMPLETE source pins differ")
    if digest(stock) != args.stock_manifest_sha256:
        parser.error("stock manifest digest differs")
    if digest(native) != args.native_manifest_sha256:
        parser.error("native manifest digest differs")
    if not all(re.fullmatch(r"[0-9a-f]{64}  stock/.+", row)
               for row in stock.read_text(encoding="utf-8").splitlines()):
        parser.error("stock manifest has a malformed row")

    binaries = {}
    for row in native.read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (surface-material-gallery|surface-devtools)", row)
        if match is None:
            parser.error("native manifest has an unexpected executable")
        checksum, name = match.groups()
        path = native.parent / name
        if name in binaries or not path.is_file() or path.is_symlink() \
                or digest(path) != checksum or not os.access(path, os.X_OK):
            parser.error(f"native executable does not match its manifest: {name}")
        binaries[name] = checksum
    if set(binaries) != {"surface-material-gallery", "surface-devtools"}:
        parser.error("native manifest must list Gallery and DevTools exactly once")

    config = {
        "source": str(source), "source_commit": args.source_commit,
        "source_tree": args.source_tree, "source_parent": args.source_parent,
        "source_files": args.source_files, "source_manifest": str(manifest),
        "source_manifest_sha256": args.source_manifest_sha256,
        "build": str(build), "build_complete_sha256": args.build_complete_sha256,
        "stock_manifest": str(stock), "stock_manifest_sha256": args.stock_manifest_sha256,
        "binary_manifest": str(native), "binary_manifest_sha256": args.native_manifest_sha256,
        "binary_sha256": binaries,
        "required_source_markers": args.require_source_marker,
    }
    with args.out.open("x", encoding="utf-8") as out:
        out.write(json.dumps(config, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()

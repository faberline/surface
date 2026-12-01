#!/usr/bin/env python3
"""Bind native reader pins after the build kit writes BUILD-COMPLETE."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent
KIT = ROOT.parent
TEMPLATE = ROOT / "config.template.json"
CONFIG = ROOT / "config.json"
SHA = re.compile(r"[0-9a-f]{64}")


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def digest(path):
    value = hashlib.sha256()
    with Path(path).open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(block)
    return value.hexdigest()


def git(source, *args):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0")
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args],
        text=True,
        env=env,
    ).strip()


def verify_source(config):
    source = Path(config["source"]).resolve(strict=True)
    require(source.is_dir(), "source path is not a directory")
    require(git(source, "rev-parse", "HEAD") == config["source_commit"], "source commit differs")
    require(git(source, "rev-parse", "HEAD^{tree}") == config["source_tree"], "source tree differs")
    paths = git(source, "ls-tree", "-r", "--name-only", "HEAD").splitlines()
    require(len(paths) == config["source_files"] == 793, "source file count differs")
    require(not git(source, "status", "--porcelain", "--untracked-files=all"), "source worktree is dirty")
    manifest = Path(config["source_manifest"]).resolve(strict=True)
    require(digest(manifest) == config["source_manifest_sha256"], "source object seal differs")
    rows = []
    for line in manifest.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(match is not None, "source manifest row is malformed")
        rows.append(match.groups())
    require(len(rows) == 793 and [name for _, name in rows] == sorted(paths),
            "source manifest inventory differs")
    for expected, name in rows:
        path = source / name
        require(path.is_file() and not path.is_symlink() and digest(path) == expected,
                f"source file differs: {name}")
    for name in ("source-before.log", "source-after.log"):
        receipt = KIT / name
        if name == "source-before.log" and not receipt.is_file():
            raise RuntimeError("source-before.log is missing")
        if receipt.is_file():
            lines = receipt.read_text().splitlines()
            require(len(lines) == 793 and all(line.endswith(": OK") for line in lines),
                    f"{name} is incomplete")
    return source


def parse_manifest(path, expected_names):
    rows = {}
    for line in path.read_text().splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  ([^/]+)", line)
        require(match is not None, f"native binary manifest row is malformed: {line!r}")
        checksum, name = match.groups()
        require(name in expected_names and name not in rows, f"unexpected binary manifest row: {name}")
        binary = path.parent / name
        require(binary.is_file() and not binary.is_symlink() and os.access(binary, os.X_OK)
                and digest(binary) == checksum, f"native binary differs: {name}")
        rows[name] = checksum
    require(set(rows) == set(expected_names), "native binary manifest is incomplete")
    return rows


def collect():
    config = json.loads(TEMPLATE.read_text())
    source = verify_source(config)
    build = Path(config["build"]).resolve()
    marker = build / "BUILD-COMPLETE"
    if not marker.is_file():
        return None, "BUILD-COMPLETE is not present yet"
    marker_lines = marker.read_text().splitlines()
    require(marker_lines == [config["source_tree"], config["source_manifest_sha256"]],
            "BUILD-COMPLETE does not pin this source and object seal")
    before = KIT / "source-before.log"
    after = KIT / "source-after.log"
    require(before.is_file() and after.is_file(), "source hash readback is incomplete")
    require(all(line.endswith(": OK") for line in after.read_text().splitlines())
            and len(after.read_text().splitlines()) == config["source_files"],
            "source-after.log does not verify every source file")
    native = build / "native"
    manifest = native / "SHA256SUMS"
    require(manifest.is_file(), "native binary manifest is missing")
    binaries = parse_manifest(manifest, {config["gallery_binary"], config["devtools_binary"]})
    stock_manifest = build / "stock.sha256"
    require(stock_manifest.is_file(), "stock build manifest is missing")
    bound = dict(config)
    bound.update({
        "build_complete_sha256": digest(marker),
        "native_manifest": str(manifest.resolve()),
        "native_manifest_sha256": digest(manifest),
        "native_binaries": binaries,
        "stock_manifest": str(stock_manifest.resolve()),
        "stock_manifest_sha256": digest(stock_manifest),
    })
    return bound, None


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--print-only", action="store_true")
    mode.add_argument("--bind", action="store_true")
    args = parser.parse_args()
    bound, waiting = collect()
    if waiting:
        print(json.dumps({"status": "WAIT", "reason": waiting}, indent=2))
        return
    encoded = json.dumps(bound, indent=2, sort_keys=True) + "\n"
    config_sha = hashlib.sha256(encoded.encode()).hexdigest()
    if args.print_only:
        print(json.dumps({"status": "READY", "config": bound, "config_sha256": config_sha,
                          "run_command": f"python3 {ROOT / 'standard_fab_native.py'} run --config {CONFIG} --config-sha256 {config_sha} --out {ROOT / 'run-01'}"}, indent=2))
        return
    with CONFIG.open("x", encoding="utf-8") as stream:
        stream.write(encoded)
    print(json.dumps({"status": "BOUND", "config": str(CONFIG), "config_sha256": config_sha,
                      "run_command": f"python3 {ROOT / 'standard_fab_native.py'} run --config {CONFIG} --config-sha256 {config_sha} --out {ROOT / 'run-01'}"}, indent=2))


if __name__ == "__main__":
    main()

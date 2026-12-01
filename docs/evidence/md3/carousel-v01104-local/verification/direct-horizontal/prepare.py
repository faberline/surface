#!/usr/bin/env python3
"""Copy a pinned source-only Metal fixture. This script does not invoke Cargo."""
import argparse
import hashlib
import json
import re
import shutil
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(source, *args):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(source), *args], text=True).strip()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    for key in ("commit", "tree", "parent", "manifest-sha256"):
        parser.add_argument("--" + key, required=True)
    args = parser.parse_args()
    source = args.source.resolve(strict=True)
    manifest = args.manifest.resolve(strict=True)
    output = args.out.resolve()
    if output.parent != ROOT or output.exists():
        raise RuntimeError("output must be a new direct child of direct-horizontal")
    if any(not re.fullmatch(r"[0-9a-f]{40}", value) for value in (args.commit, args.tree, args.parent)):
        raise RuntimeError("full source pins are required")
    if git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() != [args.commit, args.tree, args.parent]:
        raise RuntimeError("source commit, tree, or parent differs")
    if git(source, "status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("source checkout is dirty")
    if digest(manifest) != args.manifest_sha256:
        raise RuntimeError("source manifest hash differs")
    rows = {}
    for line in manifest.read_text().splitlines():
        checksum, name = line.split("  ", 1)
        path = Path(name)
        if not re.fullmatch(r"[0-9a-f]{64}", checksum) or path.is_absolute() or ".." in path.parts or name in rows:
            raise RuntimeError("invalid manifest row")
        rows[name] = checksum
    tracked = [name for name in git(source, "ls-files", "-z").split("\0") if name]
    if sorted(rows) != sorted(tracked):
        raise RuntimeError("manifest does not cover the tracked source")
    for name, checksum in rows.items():
        path = source / name
        if path.is_symlink() or not path.is_file() or digest(path) != checksum:
            raise RuntimeError("source file differs: " + name)

    output.mkdir(mode=0o700)
    (output / "src").mkdir()
    shutil.copy2(ROOT / "src/main.rs", output / "src/main.rs")
    shutil.copy2(ROOT / "verify.py", output / "verify.py")
    shutil.copy2(ROOT / "guard.py", output / "guard.py")
    shutil.copy2(ROOT / "window_check.py", output / "window_check.py")
    shutil.copy2(ROOT / "gallery_transport.py", output / "gallery_transport.py")
    shutil.copy2(manifest, output / "source.sha256")
    template = (ROOT / "Cargo.toml.in").read_text()
    cargo_toml = template.replace("@SOURCE@", str(source))
    if "@SOURCE@" in cargo_toml:
        raise RuntimeError("Cargo manifest still has a source placeholder")
    (output / "Cargo.toml").write_text(cargo_toml)

    lock = (source / "Cargo.lock").read_text()
    lock_data = tomllib.loads(lock)
    if any(package["name"] == "surface-carousel-fullscreen-audit" for package in lock_data["package"]):
        raise RuntimeError("fixture package already exists in workspace lock")
    needed = ("png", "pollster", "serde_json", "surface", "surface-app", "surface-material", "surface-wgpu", "wgpu")
    packages = {name: [package for package in lock_data["package"] if package["name"] == name] for name in needed}
    if any(not packages[name] for name in needed):
        raise RuntimeError("workspace lock is missing a fixture dependency")
    pinned_versions = {"png": "0.17.", "wgpu": "24.0.5"}
    direct = []
    for name in needed:
        candidates = packages[name]
        if name in pinned_versions:
            candidates = [package for package in candidates
                          if package["version"].startswith(pinned_versions[name])]
            if not candidates:
                raise RuntimeError("workspace lock has no compatible " + name + " package")
        package = candidates[0]
        direct.append(name + (" " + package["version"] if len(packages[name]) > 1 else ""))
    lock += "\n[[package]]\nname = \"surface-carousel-fullscreen-audit\"\nversion = \"0.1.0\"\ndependencies = [\n"
    lock += "".join(" \"" + name + "\",\n" for name in direct)
    lock += "]\n"
    (output / "Cargo.lock").write_text(lock)
    pins = {
        "source": str(source), "commit": args.commit, "tree": args.tree, "parent": args.parent,
        "source_manifest_sha256": args.manifest_sha256, "source_files": len(rows),
        "fixture_main_sha256": digest(output / "src/main.rs"),
        "cargo_toml_sha256": digest(output / "Cargo.toml"),
        "cargo_lock_sha256": digest(output / "Cargo.lock"),
        "lock_strategy": "copy exact workspace lock and add this fixture root package; later build must pass --locked",
    }
    (output / "pins.json").write_text(json.dumps(pins, indent=2) + "\n")
    print(json.dumps(pins, indent=2))


if __name__ == "__main__":
    main()

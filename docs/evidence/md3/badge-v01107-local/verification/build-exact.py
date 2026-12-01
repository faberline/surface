#!/usr/bin/env python3
"""Build the exact stock or direct Badge evidence binaries without launching them."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tomllib

KIT = Path(__file__).resolve().parent
ROOT = KIT.parent
FIXTURES = {
    "motion": (
        "direct-gallery.rs",
        "18544a3039ed831d000403ba25ab15026f95fa025b7bd4a37658be32c6eaac1b",
        {"surface-material-gallery": "examples/material-gallery"},
    ),
    "pointer": (
        "direct-pointer.rs",
        "1c618c1a188d801b32fd9286f04f6953111a79d591bda3e25aec755cffd213e0",
        {"surface": "crates/surface", "surface-material": "crates/surface-material"},
    ),
}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args], text=True
    )


def verify_source(source, manifest, pin):
    ids = [pin[key] for key in ("candidate", "tree", "parent")]
    need(all(re.fullmatch(r"[0-9a-f]{40}", value) for value in ids), "invalid source IDs")
    need(git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == ids
         and git(source, "branch", "--show-current").strip() == pin["branch"]
         and not git(source, "status", "--porcelain", "--untracked-files=all"),
         "Badge source checkout differs")
    need(git(source, "diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD").splitlines()
         == ["Cargo.lock", "Cargo.toml"], "Badge source is not version-only")
    paths = sorted(path for path in git(source, "ls-files", "-z").split("\0") if path)
    need(all((source / path).is_file() and not (source / path).is_symlink()
             and (source / path).resolve().is_relative_to(source) for path in paths),
         "Badge source contains an unsafe tracked path")
    rows = "".join(f"{sha(source / path)}  {path}\n" for path in paths)
    need(manifest.read_text() == rows and sha(manifest) == pin["manifest_sha256"]
         and len(paths) == pin["source_files"], "Badge source manifest differs")
    registry = (source / "e2e/src/material.rs").read_text().split(
        "pub const STEPS: &[&str] = &[", 1
    )[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    need(len(steps) == len(set(steps)) == pin["material_steps"], "Badge registry differs")
    return rows


def build_env(target):
    env = os.environ.copy()
    env.update({
        "PATH": os.pathsep.join([str(Path.home() / ".cargo/bin"),
                                 str(Path.home() / ".local/bin"),
                                 "/opt/homebrew/bin", env["PATH"]]),
        "CARGO_BUILD_JOBS": "2",
        "CARGO_HOME": "/tmp/cargo-home-surface-md3",
        "CARGO_TARGET_DIR": str(target),
        "CARGO_BUILD_BUILD_DIR": str(target / "build"),
        "CARGO_PROFILE_DEV_DEBUG": "0",
        "CARGO_PROFILE_TEST_DEBUG": "0",
        "CARGO_INCREMENTAL": "0",
        "DEVELOPER_DIR": "/Library/Developer/CommandLineTools",
    })
    env["SDKROOT"] = subprocess.check_output(
        ["xcrun", "--sdk", "macosx", "--show-sdk-path"], env=env, text=True
    ).strip()
    return env


def run(command, source, env, log, commands):
    with commands.open("a") as stream:
        stream.write(json.dumps(command) + "\n")
    with log.open("xb") as stream:
        subprocess.run(command, cwd=source, env=env, stdout=stream, stderr=subprocess.STDOUT, check=True)


def seal(root, paths, output):
    output.write_text("".join(f"{sha(path)}  {path.relative_to(root).as_posix()}\n"
                              for path in sorted(paths)))


def build_stock(source, target, out, env, commands):
    run(["cap", "sh", "scripts/check.sh"], source, env, out / "check.log", commands)
    run(["cap", "cargo", "build", "--locked", "-p", "surface-material-gallery",
         "-p", "surface-devtools", "-p", "surface-e2e", "--features",
         "surface-material-gallery/devtools"], source, env, out / "native-build.log", commands)
    stock = target / out.name
    stock.mkdir()
    (out / "build").symlink_to(stock, target_is_directory=True)
    native = stock / "native"
    native.mkdir()
    for name in ("surface-material-gallery", "surface-devtools"):
        shutil.copy2(target / "debug" / name, native / name)
    stock_debug = stock / "stock/debug"
    stock_debug.mkdir(parents=True)
    shutil.copy2(target / "debug/surface-e2e", stock_debug / "surface-e2e")
    web = stock / "stock/web/release"
    web.mkdir(parents=True)
    run(["cap", "cargo", "xtask", "web", "build", "material-gallery", "--no-compress",
         "--out", str(web / "material-gallery")], source, env, out / "web-build.log", commands)
    seal(native, list(native.iterdir()), native / "SHA256SUMS")
    seal(stock, [path for path in (stock / "stock").rglob("*") if path.is_file()], stock / "stock.sha256")
    return stock


def lock_packages(path):
    return {tuple(package.get(key) for key in ("name", "version", "source", "checksum"))
            for package in tomllib.loads(path.read_text())["package"]}


def build_direct(kind, source, target, out, env, commands):
    fixture_name, fixture_sha, extra = FIXTURES[kind]
    fixture = KIT / fixture_name
    need(sha(fixture) == fixture_sha, "Badge direct fixture source changed")
    package = f"surface-badge-{kind}-actual-probe"
    (out / "src").mkdir()
    shutil.copy2(fixture, out / "src/main.rs")
    shutil.copy2(source / "Cargo.lock", out / "seed.Cargo.lock")
    shutil.copy2(out / "seed.Cargo.lock", out / "Cargo.lock")
    deps = {"surface-app": "crates/surface-app", "surface-wgpu": "crates/surface-wgpu", **extra}
    cargo = out / "Cargo.toml"
    cargo.write_text(
        f'[package]\nname = "{package}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'
        + "".join(f"{name} = {{ path = {json.dumps(str(source / path))} }}\n"
                  for name, path in sorted(deps.items()))
        + 'wgpu = "24.0.5"\npng = "0.17"\npollster = "0.4"\nserde_json = "1"\n'
    )
    run(["cap", "cargo", "metadata", "--offline", "--format-version", "1", "--manifest-path",
         str(cargo)], source, env, out / "metadata.log", commands)
    seed, normalized = (lock_packages(out / name) for name in ("seed.Cargo.lock", "Cargo.lock"))
    local = (package, "0.1.0", None, None)
    need(local in normalized and local not in seed and normalized - {local} <= seed,
         "Badge direct dependency differs from the exact workspace lock")
    seal(out, [cargo, out / "src/main.rs", out / "Cargo.lock", out / "seed.Cargo.lock"],
         out / "fixture.sha256")
    run(["cap", "cargo", "build", "--offline", "--locked", "--manifest-path", str(cargo)],
        source, env, out / "build.log", commands)
    binary = target / "debug" / package
    return {"binary": str(binary), "binary_sha256": sha(binary),
            "fixture_source_sha256": fixture_sha, "workspace_dependencies_pinned": len(normalized) - 1}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["stock", *FIXTURES])
    for name in ("source", "manifest", "pin", "out"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--pin-sha256", required=True)
    args = parser.parse_args()
    source, manifest, pin_path = (getattr(args, name).resolve(strict=True)
                                  for name in ("source", "manifest", "pin"))
    out = args.out.resolve()
    need(out.parent == ROOT / "receipts" and not out.exists(), "choose a fresh durable receipt")
    need(pin_path.parent == manifest.parent == out.parent and sha(pin_path) == args.pin_sha256,
         "Badge private preparation or manifest path differs")
    pin = json.loads(pin_path.read_text())
    need(re.fullmatch(r"0\.1\.[0-9]+", pin["version"]) is not None, "invalid Badge version")
    slug = pin["version"].replace(".", "")
    prefix = f"badge-v{slug}-actual"
    predecessor = pin["predecessor"]
    need(source == ROOT / prefix and pin["branch"] == f"codex/badge-v{slug}"
         and pin["runtime"] == "NOT_RUN" and pin["predecessor_commit"] == pin["parent"]
         and predecessor["main_sha"] == predecessor["bottom_merge_sha"] == pin["parent"]
         and pin["predecessor_tag"] == "v0.1.106",
         "Badge preparation identity differs")
    expected_release = "v0.1.106" if predecessor["released"] else "v0.1.105"
    need(type(predecessor["released"]) is bool and predecessor["latest_release"] == expected_release,
         "Badge predecessor release state differs")
    target = Path("/tmp/cargo-target", f"surface-{source.name}").resolve()
    need(args.mode != "stock" or not (target / out.name).exists(), "stock output already exists")
    rows = verify_source(source, manifest, pin)
    build_environment = build_env(target)
    out.mkdir(mode=0o700)
    (out / "source-before.sha256").write_text(rows)
    commands = out / "commands.jsonl"
    identity = {key: pin[key] for key in ("candidate", "tree", "parent", "manifest_sha256",
                                         "source_files", "material_steps", "version")}
    if args.mode == "stock":
        stock = build_stock(source, target, out, build_environment, commands)
    else:
        identity.update(build_direct(args.mode, source, target, out, build_environment, commands))
    (out / "source-after.sha256").write_text(verify_source(source, manifest, pin))
    if args.mode == "stock":
        (stock / "BUILD-COMPLETE").write_text(f'{pin["tree"]}\n{pin["manifest_sha256"]}\n')
        pins = out / "build-pins"
        pins.mkdir()
        for name in ("BUILD-COMPLETE", "stock.sha256"):
            shutil.copy2(stock / name, pins / name)
        shutil.copy2(stock / "native/SHA256SUMS", pins / "native.sha256")
    (out / "build.json").write_text(json.dumps({"status": "PASS", "mode": args.mode, **identity}, indent=2) + "\n")
    print(f"Badge {args.mode} build passed for {pin['candidate']}")


if __name__ == "__main__":
    main()

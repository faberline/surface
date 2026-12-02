#!/usr/bin/env python3
"""Build exact stock or direct Tooltip evidence binaries without launching them."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
RECEIPTS = ROOT / "receipts"
BADGE_BUILD = ROOT / "badge-audit/build-exact.py"
BADGE_BUILD_SHA256 = "86c6fa2800a0dc39f8c14f20add83c638a95d17daa20d0a05088847792726c70"
MOTION = HERE / "direct-motion.rs"
MOTION_SHA256 = "8f2511e8430d036d944da03a7677155b69d0f475f38df79e96871e26517bd561"
FIXTURE_BUILD = HERE / "direct-preview-03-build"
PACKAGE = "surface-tooltip-motion-actual-probe"
DEPENDENCIES = {
    "surface-app": "crates/surface-app",
    "surface-material-gallery": "examples/material-gallery",
    "surface-wgpu": "crates/surface-wgpu",
}


def need(ok, message):
    if not ok:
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
         "Tooltip source checkout differs")
    tracked = sorted(path for path in git(source, "ls-files", "-z").split("\0") if path)
    need(all((source / path).is_file() and not (source / path).is_symlink()
             and (source / path).resolve().is_relative_to(source) for path in tracked),
         "Tooltip source contains an unsafe tracked path")
    rows = "".join(f"{sha(source / path)}  {path}\n" for path in tracked)
    need(len(tracked) == pin["source_files"] == 799 and manifest.read_text() == rows
         and sha(manifest) == pin["manifest_sha256"], "Tooltip source manifest differs")
    registry = (source / "e2e/src/material.rs").read_text().split(
        "pub const STEPS: &[&str] = &[", 1
    )[1].split("];") [0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    need(len(steps) == len(set(steps)) == pin["material_steps"] == 455,
         "Tooltip Material registry differs")
    return rows


def build_direct(source, target, out, env, support, commands):
    need(sha(MOTION) == MOTION_SHA256, "Tooltip direct-motion fixture changed")
    seed_manifest = FIXTURE_BUILD / "Cargo.toml"
    fixture_deps = tomllib.loads(seed_manifest.read_text())["dependencies"]
    need(set(fixture_deps) == set(DEPENDENCIES) | {"wgpu", "png", "pollster", "serde_json"},
         "Tooltip fixture dependency list differs")
    for name, relative in DEPENDENCIES.items():
        need(fixture_deps[name]["path"].endswith("/" + relative),
             f"Tooltip fixture dependency path differs: {name}")

    (out / "src").mkdir()
    shutil.copy2(MOTION, out / "src/main.rs")
    shutil.copy2(source / "Cargo.lock", out / "seed.Cargo.lock")
    shutil.copy2(out / "seed.Cargo.lock", out / "Cargo.lock")
    cargo = out / "Cargo.toml"
    cargo.write_text(
        f'[package]\nname = "{PACKAGE}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'
        + "".join(f"{name} = {{ path = {json.dumps(str(source / path))} }}\n"
                  for name, path in sorted(DEPENDENCIES.items()))
        + "".join(f"{name} = {json.dumps(spec)}\n" for name, spec in fixture_deps.items()
                  if name not in DEPENDENCIES)
    )
    support["run"](["cap", "cargo", "metadata", "--offline", "--format-version", "1",
                    "--manifest-path", str(cargo)], source, env, out / "metadata.log", commands)
    seed, normalized = (support["lock_packages"](out / name)
                        for name in ("seed.Cargo.lock", "Cargo.lock"))
    local = (PACKAGE, "0.1.0", None, None)
    need(local in normalized and local not in seed and normalized - {local} <= seed,
         "Tooltip direct dependency differs from exact workspace lock")
    support["seal"](out, [cargo, out / "src/main.rs", out / "Cargo.lock",
                         out / "seed.Cargo.lock"], out / "fixture.sha256")
    support["run"](["cap", "cargo", "build", "--offline", "--locked", "--manifest-path",
                    str(cargo)], source, env, out / "build.log", commands)
    binary = target / "debug" / PACKAGE
    return {"binary": str(binary), "binary_sha256": sha(binary),
            "fixture_source_sha256": MOTION_SHA256,
            "workspace_dependencies_pinned": len(normalized) - 1}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["stock", "motion"])
    parser.add_argument("--source", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--pin", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--pin-sha256", required=True)
    args = parser.parse_args()

    need(sha(BADGE_BUILD) == BADGE_BUILD_SHA256, "pinned Badge build helper differs")
    support = runpy.run_path(str(BADGE_BUILD))
    source, manifest, pin_path = (getattr(args, name).resolve(strict=True)
                                  for name in ("source", "manifest", "pin"))
    out = args.out.resolve()
    need(out.parent == RECEIPTS and not out.exists(), "choose a fresh durable receipt")
    need(pin_path.parent == manifest.parent == RECEIPTS and sha(pin_path) == args.pin_sha256,
         "Tooltip private preparation or manifest identity differs")
    pin = json.loads(pin_path.read_text())
    need(re.fullmatch(r"0\.1\.[0-9]+", pin["version"]) is not None,
         "invalid explicitly prepared Tooltip version")
    slug = pin["version"].replace(".", "")
    need(source == ROOT / f"tooltip-v{slug}-actual"
         and pin["branch"] == f"codex/tooltip-v{slug}"
         and pin["runtime"] == "NOT_RUN" and pin["source_files"] == 799
         and pin["material_steps"] == 455,
         "Tooltip prepared source identity differs")
    target = Path("/tmp/cargo-target", f"surface-{source.name}").resolve()
    need(args.mode != "stock" or not (target / out.name).exists(),
         "stock output already exists")
    rows = verify_source(source, manifest, pin)
    env = support["build_env"](target)
    out.mkdir(mode=0o700)
    (out / "source-before.sha256").write_text(rows)
    commands = out / "commands.jsonl"
    identity = {key: pin[key] for key in ("candidate", "tree", "parent", "branch",
                                          "manifest_sha256", "source_files",
                                          "material_steps", "version")}
    if args.mode == "stock":
        stock = support["build_stock"](source, target, out, env, commands)
    else:
        identity.update(build_direct(source, target, out, env, support, commands))
    after_rows = verify_source(source, manifest, pin)
    need(after_rows == rows, "Tooltip source changed during build")
    (out / "source-after.sha256").write_text(after_rows)
    if args.mode == "stock":
        (stock / "BUILD-COMPLETE").write_text(f'{pin["tree"]}\n{pin["manifest_sha256"]}\n')
        pins = out / "build-pins"
        pins.mkdir()
        for name in ("BUILD-COMPLETE", "stock.sha256"):
            shutil.copy2(stock / name, pins / name)
        shutil.copy2(stock / "native/SHA256SUMS", pins / "native.sha256")
    (out / "build.json").write_text(
        json.dumps({"status": "PASS", "mode": args.mode, **identity}, indent=2) + "\n")
    print(f"Tooltip {args.mode} build passed for {pin['candidate']}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Build exact stock or direct Snackbar evidence binaries without launching them."""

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
BADGE_PREPARE = ROOT / "badge-audit/prepare-actual.py"
BADGE_PREPARE_SHA256 = "d0c50fc6a4e8aa79d76bdd56e6877c7c11aa88e4aa6c9b94c509d87ffcae3998"
MOTION = HERE / "direct-motion.rs"
MOTION_SHA256 = "d2d54d725e3749ecc9bb8f4e3439f5d75ab3fe9f9db06721edf130d1334dacd9"
REFERENCE_CARGO = RECEIPTS / "snackbar-motion-bottom-r2-reference-build-02/Cargo.toml"
REFERENCE_CARGO_SHA256 = "e09bf48bcd2069635b8cccb88aa86bee35fa4f8dc9a9b71ea078167389f0a5d8"
PACKAGE = "surface-snackbar-motion-actual-probe"
DEPENDENCIES = {
    "surface-app": "crates/surface-app",
    "surface-material-gallery": "examples/material-gallery",
    "surface-wgpu": "crates/surface-wgpu",
}
REFERENCE_EXTERNAL = {"wgpu", "png", "pollster", "serde_json"}
SOURCE_FIELDS = (
    "candidate", "tree", "parent", "manifest_sha256", "version", "branch",
    "source_files", "material_steps", "runtime",
)


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args], text=True
    ).strip()


def verify_source(source, manifest, pin, prepare):
    ids = [pin[key] for key in ("candidate", "tree", "parent")]
    need(all(re.fullmatch(r"[0-9a-f]{40}", value) for value in ids),
         "invalid Snackbar source IDs")
    need(re.fullmatch(r"[0-9a-f]{64}", pin["manifest_sha256"]) is not None,
         "invalid Snackbar source manifest digest")
    need(git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == ids
         and git(source, "branch", "--show-current") == pin["branch"]
         and not git(source, "status", "--porcelain", "--untracked-files=all"),
         "Snackbar source checkout differs")
    changed = git(source, "diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD").splitlines()
    need(changed == ["Cargo.lock", "Cargo.toml"],
         "Snackbar candidate is not a version-only change")
    tracked = sorted(path for path in git(source, "ls-files", "-z").split("\0") if path)
    need(all((source / path).is_file() and not (source / path).is_symlink()
             and (source / path).resolve().is_relative_to(source) for path in tracked),
         "Snackbar source contains an unsafe tracked path")
    rows = "".join(f"{sha(source / path)}  {path}\n" for path in tracked)
    need(len(tracked) == pin["source_files"] == 799 and manifest.read_text() == rows
         and sha(manifest) == pin["manifest_sha256"], "Snackbar source manifest differs")
    cargo = tomllib.loads((source / "Cargo.toml").read_text())
    need(cargo["workspace"]["package"]["version"] == pin["version"],
         "Snackbar workspace version differs from its preparation pin")
    package_versions = prepare["local_lock_versions"]((source / "Cargo.lock").read_text())
    need(package_versions == dict.fromkeys(prepare["LOCAL_PACKAGES"], pin["version"]),
         "Snackbar local workspace lock versions differ")

    def read_steps(text):
        marker = "pub const STEPS: &[&str] = &["
        need(text.count(marker) == 1, "Material registry declaration differs")
        body = text.split(marker, 1)[1].split("];")[0]
        return re.findall(r'"(M[0-9]+)"', body)

    steps = read_steps((source / "e2e/src/material.rs").read_text())
    inherited = read_steps(git(source, "show", ids[2] + ":e2e/src/material.rs"))
    need(len(steps) == len(set(steps)) == pin["material_steps"] == 455
         and steps[-2:] == ["M460", "M461"] and inherited == steps
         and len(inherited) == len(set(inherited)) == 455,
         "Snackbar candidate must inherit the exact 455 Tooltip Material IDs")
    return rows


def read_fixture_dependencies():
    need(sha(REFERENCE_CARGO) == REFERENCE_CARGO_SHA256,
         "pinned Snackbar motion reference dependency manifest differs")
    parsed = tomllib.loads(REFERENCE_CARGO.read_text())
    dependencies = parsed.get("dependencies", {})
    need(set(dependencies) == set(DEPENDENCIES) | REFERENCE_EXTERNAL,
         "Snackbar motion dependency list differs")
    for name, relative in DEPENDENCIES.items():
        value = dependencies[name]
        need(isinstance(value, dict) and set(value) == {"path"}
             and value["path"].endswith("/" + relative),
             f"Snackbar motion path dependency differs: {name}")
    for name in REFERENCE_EXTERNAL:
        need(isinstance(dependencies[name], str),
             f"Snackbar motion package spec differs: {name}")
    return dependencies


def build_motion(source, target, out, env, support, commands):
    need(sha(MOTION) == MOTION_SHA256, "Snackbar direct-motion fixture changed")
    fixture_deps = read_fixture_dependencies()
    (out / "src").mkdir()
    shutil.copy2(MOTION, out / "src/main.rs")
    shutil.copy2(source / "Cargo.lock", out / "seed.Cargo.lock")
    shutil.copy2(out / "seed.Cargo.lock", out / "Cargo.lock")
    cargo = out / "Cargo.toml"
    cargo.write_text(
        f'[package]\nname = "{PACKAGE}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'
        + "".join(f"{name} = {{ path = {json.dumps(str(source / relative))} }}\n"
                  for name, relative in sorted(DEPENDENCIES.items()))
        + "".join(f"{name} = {json.dumps(fixture_deps[name])}\n"
                  for name in sorted(REFERENCE_EXTERNAL))
    )
    support["run"](["cap", "cargo", "metadata", "--offline", "--format-version", "1",
                     "--manifest-path", str(cargo)], source, env, out / "metadata.log", commands)
    seed, normalized = (support["lock_packages"](out / name)
                        for name in ("seed.Cargo.lock", "Cargo.lock"))
    local = (PACKAGE, "0.1.0", None, None)
    need(local in normalized and local not in seed and normalized - {local} <= seed,
         "Snackbar motion lock is not normalized against the exact workspace lock")
    support["seal"](out, [cargo, out / "src/main.rs", out / "Cargo.lock",
                         out / "seed.Cargo.lock"], out / "fixture.sha256")
    support["run"](["cap", "cargo", "build", "--offline", "--locked", "--manifest-path",
                     str(cargo)], source, env, out / "build.log", commands)
    binary = target / "debug" / PACKAGE
    binary_sha = sha(binary)
    (out / "binary.sha256").write_text(f"{binary_sha}  {binary}\n")
    return {"binary": str(binary), "binary_sha256": binary_sha,
            "fixture_source_sha256": MOTION_SHA256,
            "fixture_cargo_sha256": REFERENCE_CARGO_SHA256,
            "workspace_dependencies_pinned": len(normalized) - 1}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["stock", "motion"])
    for name in ("source", "manifest", "pin", "out"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--pin-sha256", required=True)
    args = parser.parse_args()

    need(sha(BADGE_BUILD) == BADGE_BUILD_SHA256, "pinned Badge build helper differs")
    need(sha(BADGE_PREPARE) == BADGE_PREPARE_SHA256, "pinned Badge preparation helper differs")
    support = runpy.run_path(str(BADGE_BUILD))
    prepare = runpy.run_path(str(BADGE_PREPARE))
    source, manifest, pin_path = (getattr(args, name).resolve(strict=True)
                                  for name in ("source", "manifest", "pin"))
    out = args.out.resolve()
    need(out.parent == RECEIPTS and not out.exists(),
         "choose a fresh durable Snackbar build receipt")
    need(pin_path.parent == manifest.parent == RECEIPTS and sha(pin_path) == args.pin_sha256,
         "Snackbar preparation pin or source manifest identity differs")
    pin = json.loads(pin_path.read_text())
    need(set(SOURCE_FIELDS) <= pin.keys()
         and re.fullmatch(r"0\.1\.[0-9]+", pin["version"]) is not None,
         "Snackbar preparation schema or version differs")
    slug = pin["version"].replace(".", "")
    need(source == ROOT / f"snackbar-v{slug}-actual"
         and manifest == RECEIPTS / f"snackbar-v{slug}-actual-source.sha256"
         and pin["branch"] == f"codex/snackbar-v{slug}"
         and pin["runtime"] == "NOT_RUN" and pin["source_files"] == 799
         and pin["material_steps"] == 455,
         "Snackbar prepared source identity differs")
    target = Path("/tmp/cargo-target", f"surface-{source.name}").resolve()
    need(args.mode != "stock" or not (target / out.name).exists(),
         "Snackbar stock output already exists")
    rows = verify_source(source, manifest, pin, prepare)
    env = support["build_env"](target)
    out.mkdir(mode=0o700)
    (out / "source-before.sha256").write_text(rows)
    commands = out / "commands.jsonl"
    identity = {key: pin[key] for key in SOURCE_FIELDS if key != "runtime"}
    if args.mode == "stock":
        stock = support["build_stock"](source, target, out, env, commands)
    else:
        identity.update(build_motion(source, target, out, env, support, commands))
    after = verify_source(source, manifest, pin, prepare)
    need(after == rows, "Snackbar source changed during build")
    (out / "source-after.sha256").write_text(after)
    if args.mode == "stock":
        (stock / "BUILD-COMPLETE").write_text(f'{pin["tree"]}\n{pin["manifest_sha256"]}\n')
        pins = out / "build-pins"
        pins.mkdir()
        for name in ("BUILD-COMPLETE", "stock.sha256"):
            shutil.copy2(stock / name, pins / name)
        shutil.copy2(stock / "native/SHA256SUMS", pins / "native.sha256")
    (out / "build.json").write_text(
        json.dumps({"status": "PASS", "mode": args.mode, **identity}, indent=2) + "\n")
    artifacts = [path for path in out.rglob("*")
                 if path.is_file() and not path.is_symlink()
                 and path.name != "build-receipt.sha256"]
    support["seal"](out, artifacts, out / "build-receipt.sha256")
    print(f"Snackbar {args.mode} build passed for {pin['candidate']}")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Build exact stock or direct-motion Side Sheets binaries without launching them."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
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
MOTION_SHA256 = "8620aa269efd5dd760edad6c45decbf9c9e1953d3280888bf67631beb4d8638b"
REFERENCE_CARGO = RECEIPTS / "snackbar-motion-bottom-r2-reference-build-02/Cargo.toml"
REFERENCE_CARGO_SHA256 = "e09bf48bcd2069635b8cccb88aa86bee35fa4f8dc9a9b71ea078167389f0a5d8"
MOTION_PACKAGE = "surface-side-sheet-motion-actual-probe"
MOTION_DEPENDENCIES = {
    "surface-app": "crates/surface-app",
    "surface-material-gallery": "examples/material-gallery",
    "surface-wgpu": "crates/surface-wgpu",
}
MOTION_EXTERNAL = {"wgpu", "png", "pollster", "serde_json"}
SOURCE_FIELDS = ("candidate", "tree", "parent", "manifest_sha256", "version", "branch",
                 "source_files", "material_steps", "runtime")
CHANGED_PATHS = {
    "Cargo.lock", "Cargo.toml",
    "crates/surface-app/src/captured_drag.rs",
    "crates/surface-app/src/frame_input.rs",
    "crates/surface-app/src/lib.rs",
    "crates/surface-app/src/touch_scroll.rs",
    "crates/surface-app/tests/drag_vertical_touch.rs",
    "crates/surface-material/src/side_sheet.rs",
    "examples/material-gallery/tests/side_sheet_touch_probe.rs",
    "e2e/src/material_side_sheet.rs",
}


def need(condition, message):
    if not condition:
        raise ValueError(message)


def sha(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def git(source, *args):
    import subprocess
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args],
        text=True, stderr=subprocess.PIPE,
    ).strip()


def registry(text):
    marker = "pub const STEPS: &[&str] = &["
    need(text.count(marker) == 1, "Material registry declaration differs")
    return re.findall(r'"(M[0-9]+)"', text.split(marker, 1)[1].split("];", 1)[0])


def ensure_tomllib():
    try:
        import tomllib
    except ModuleNotFoundError as error:
        raise RuntimeError("use Python 3.11 or newer; exact build helpers require tomllib") from error
    return tomllib


def build_motion(source, target, out, env, support, commands):
    need(sha(MOTION) == MOTION_SHA256, "Side Sheets direct-motion fixture changed")
    need(sha(REFERENCE_CARGO) == REFERENCE_CARGO_SHA256,
         "pinned Snackbar motion reference dependency manifest differs")
    dependencies = tomllib.loads(REFERENCE_CARGO.read_text()).get("dependencies", {})
    need(set(dependencies) == set(MOTION_DEPENDENCIES) | MOTION_EXTERNAL,
         "Side Sheets motion dependency list differs")
    for name, relative in MOTION_DEPENDENCIES.items():
        value = dependencies[name]
        need(isinstance(value, dict) and set(value) == {"path"}
             and value["path"].endswith("/" + relative),
             f"Side Sheets motion path dependency differs: {name}")
    for name in MOTION_EXTERNAL:
        need(isinstance(dependencies[name], str),
             f"Side Sheets motion package spec differs: {name}")

    (out / "src").mkdir()
    shutil.copy2(MOTION, out / "src/main.rs")
    shutil.copy2(source / "Cargo.lock", out / "seed.Cargo.lock")
    shutil.copy2(out / "seed.Cargo.lock", out / "Cargo.lock")
    cargo = out / "Cargo.toml"
    cargo.write_text(
        f'[package]\nname = "{MOTION_PACKAGE}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'
        + "".join(f"{name} = {{ path = {json.dumps(str(source / relative))} }}\n"
                  for name, relative in sorted(MOTION_DEPENDENCIES.items()))
        + "".join(f"{name} = {json.dumps(dependencies[name])}\n"
                  for name in sorted(MOTION_EXTERNAL))
    )
    support["run"](["cap", "cargo", "metadata", "--offline", "--format-version", "1",
                     "--manifest-path", str(cargo)], source, env,
                   out / "metadata.log", commands)
    seed, normalized = (support["lock_packages"](out / name)
                        for name in ("seed.Cargo.lock", "Cargo.lock"))
    local = (MOTION_PACKAGE, "0.1.0", None, None)
    need(local in normalized and local not in seed and normalized - {local} <= seed,
         "Side Sheets motion lock is not normalized against the exact workspace lock")
    (out / "lock-package-manifest.json").write_text(json.dumps({
        "seed": [list(package) for package in sorted(seed, key=repr)],
        "normalized": [list(package) for package in sorted(normalized, key=repr)],
        "fixture_package": list(local),
    }, indent=2) + "\n")
    (out / "lock-sha256.txt").write_text(
        f"{sha(out / 'seed.Cargo.lock')}  seed.Cargo.lock\n"
        f"{sha(out / 'Cargo.lock')}  Cargo.lock\n"
    )
    support["seal"](
        out,
        [cargo, out / "src/main.rs", out / "Cargo.lock", out / "seed.Cargo.lock"],
        out / "fixture.sha256",
    )
    binary = target / "debug" / MOTION_PACKAGE
    need(not binary.exists(), "Side Sheets motion binary already exists in the exact target")
    support["run"](["cap", "cargo", "build", "--offline", "--locked", "--manifest-path",
                     str(cargo)], source, env, out / "motion-build.log", commands)
    need(binary.is_file(), "Side Sheets motion binary is missing after the build")
    binary_sha = sha(binary)
    (out / "binary.sha256").write_text(f"{binary_sha}  {binary}\n")
    return {
        "motion_fixture_sha256": MOTION_SHA256,
        "motion_reference_cargo_sha256": REFERENCE_CARGO_SHA256,
        "motion_package": MOTION_PACKAGE,
        "motion_binary": str(binary),
        "motion_binary_sha256": binary_sha,
        "motion_workspace_packages_pinned": len(normalized) - 1,
    }


def verify_source(source, manifest, pin, prepare):
    tomllib = ensure_tomllib()
    ids = [pin[key] for key in ("candidate", "tree", "parent")]
    need(all(re.fullmatch(r"[0-9a-f]{40}", value) for value in ids)
         and re.fullmatch(r"[0-9a-f]{64}", pin["manifest_sha256"]) is not None,
         "invalid Side Sheets source pins")
    need(git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() == ids
         and git(source, "branch", "--show-current") == pin["branch"]
         and not git(source, "status", "--porcelain", "--untracked-files=all"),
         "Side Sheets source commit, branch, or clean state differs")
    changed = set(git(source, "diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD").splitlines())
    need(changed == CHANGED_PATHS, "Side Sheets candidate changed paths differ")

    tracked = sorted(path for path in git(source, "ls-files", "-z").split("\0") if path)
    need(len(tracked) == pin["source_files"] == 801,
         "Side Sheets candidate must have exactly 801 tracked files")
    for name in tracked:
        path = source / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(source),
             "unsafe Side Sheets tracked path: " + name)
    rows = "".join(f"{sha(source / name)}  {name}\n" for name in tracked)
    need(manifest.read_text() == rows and sha(manifest) == pin["manifest_sha256"],
         "Side Sheets source manifest differs")

    cargo = tomllib.loads((source / "Cargo.toml").read_text())
    need(cargo["workspace"]["package"]["version"] == pin["version"],
         "Side Sheets workspace version differs from its preparation receipt")
    local_versions = prepare["local_lock_versions"]((source / "Cargo.lock").read_text())
    need(local_versions == dict.fromkeys(prepare["LOCAL_PACKAGES"], pin["version"]),
         "Side Sheets local Cargo.lock packages differ from the prepared version")

    steps = registry((source / "e2e/src/material.rs").read_text())
    inherited = registry(git(source, "show", pin["parent"] + ":e2e/src/material.rs"))
    need(len(steps) == len(set(steps)) == pin["material_steps"] == 455
         and steps[-2:] == ["M460", "M461"] and inherited == steps
         and len(inherited) == len(set(inherited)) == 455,
         "Side Sheets must inherit the exact ordered 455-step Snackbar registry")
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--motion", action="store_true",
                        help="build the pinned direct-motion fixture instead of the stock suite")
    for name in ("source", "manifest", "pin", "out"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--pin-sha256", required=True)
    args = parser.parse_args()

    need(sha(BADGE_BUILD) == BADGE_BUILD_SHA256, "pinned Badge build helper differs")
    need(sha(BADGE_PREPARE) == BADGE_PREPARE_SHA256,
         "pinned Badge lock-version helper differs")
    ensure_tomllib()
    support = runpy.run_path(str(BADGE_BUILD))
    prepare = runpy.run_path(str(BADGE_PREPARE))

    source, manifest, pin_path = (getattr(args, name).resolve(strict=True)
                                  for name in ("source", "manifest", "pin"))
    out = args.out.resolve()
    need(pin_path.parent == manifest.parent == RECEIPTS
         and re.fullmatch(r"[0-9a-f]{64}", args.pin_sha256) is not None
         and sha(pin_path) == args.pin_sha256,
         "Side Sheets preparation receipt or manifest path differs")
    pin = json.loads(pin_path.read_text())
    need(set(SOURCE_FIELDS) <= pin.keys()
         and re.fullmatch(r"0\.1\.[0-9]+", pin["version"]) is not None
         and pin["runtime"] == "NOT_RUN" and pin["source_files"] == 801
         and pin["material_steps"] == 455,
         "Side Sheets preparation schema differs")
    slug = pin["version"].replace(".", "")
    need(source == ROOT / f"side-sheets-v{slug}-actual"
         and manifest == RECEIPTS / f"side-sheets-v{slug}-actual-source.sha256"
         and pin_path == RECEIPTS / f"side-sheets-v{slug}-actual-preparation.json"
         and pin["branch"] == f"codex/side-sheets-v{slug}"
         and set(pin.get("changed_paths", [])) == CHANGED_PATHS,
         "Side Sheets prepared source identity differs")
    mode = "motion" if args.motion else "stock"
    out_name = (f"side-sheets-v{slug}-actual-build" if mode == "stock"
                else f"side-sheets-v{slug}-actual-motion-build")
    need(out.parent == RECEIPTS and out == RECEIPTS / out_name and not out.exists(),
         "choose a fresh exact Side Sheets build receipt under durable receipts")

    rows = verify_source(source, manifest, pin, prepare)
    target = Path("/tmp/cargo-target", f"surface-{source.name}").resolve()
    stock_target = target / out.name
    need(not stock_target.exists(), f"Side Sheets {mode} build target already exists")
    env = support["build_env"](target)
    out.mkdir(mode=0o700)
    (out / "source-before.sha256").write_text(rows)
    commands = out / "commands.jsonl"
    if args.motion:
        identity = build_motion(source, target, out, env, support, commands)
    else:
        stock = support["build_stock"](source, target, out, env, commands)
        identity = {}
    after = verify_source(source, manifest, pin, prepare)
    need(after == rows, "Side Sheets source changed during the stock build")
    (out / "source-after.sha256").write_text(after)

    if not args.motion:
        (stock / "BUILD-COMPLETE").write_text(f'{pin["tree"]}\n{pin["manifest_sha256"]}\n')
        pins = out / "build-pins"
        pins.mkdir()
        for name in ("BUILD-COMPLETE", "stock.sha256"):
            shutil.copy2(stock / name, pins / name)
        shutil.copy2(stock / "native/SHA256SUMS", pins / "native.sha256")
    source_identity = {key: pin[key] for key in SOURCE_FIELDS if key != "runtime"}
    identity.update(source_identity)
    (out / "build.json").write_text(
        json.dumps({"status": "PASS", "mode": mode, **identity}, indent=2) + "\n")
    (out / "build-pin.json").write_text(json.dumps({
        "mode": mode,
        "candidate": pin["candidate"],
        "tree": pin["tree"],
        "parent": pin["parent"],
        "source_manifest_sha256": pin["manifest_sha256"],
        "build_json_sha256": sha(out / "build.json"),
        **{key: value for key, value in identity.items() if key.startswith("motion_")},
    }, indent=2) + "\n")
    artifacts = [path for path in out.rglob("*")
                 if path.is_file() and not path.is_symlink()
                 and path.name != "build-receipt.sha256"]
    support["seal"](out, artifacts, out / "build-receipt.sha256")
    print(f"Side Sheets {mode} build passed for {pin['candidate']}")


if __name__ == "__main__":
    main()

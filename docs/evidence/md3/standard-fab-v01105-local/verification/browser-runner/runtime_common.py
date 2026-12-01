#!/usr/bin/env python3
"""Shared pin checks for the actual Standard FAB runtime."""
import hashlib
import json
import re
import subprocess
from pathlib import Path

EXPECTED_TREE = "b356070b4f0218c41ff9cba707e27a8d00021d63"
EXPECTED_PARENT = "a5ea9d615122a9a257bb2f0ca4c9b081f373fa2f"
EXPECTED_MANIFEST_SHA256 = "d9856a4d0ff847d20ceca623bb23338e8e66048388dad991c023ea8887d04ae6"
EXPECTED_STEPS = 447


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def git(source, *args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(source), *args],
        text=True, stderr=subprocess.PIPE,
    ).strip()


def read_source_manifest(manifest):
    rows = {}
    for line in manifest.read_text().splitlines():
        parts = line.split("  ", 1)
        require(len(parts) == 2, "source manifest row is malformed")
        expected, name = parts
        relative = Path(name)
        require(re.fullmatch(r"[0-9a-f]{64}", expected) is not None
                and not relative.is_absolute() and ".." not in relative.parts
                and name not in rows, "source manifest has an unsafe or duplicate path")
        rows[name] = expected
    return rows


EXPECTED_COMMIT = "58674e51c10edb8e840b83663b01519c76e442d5"

def verify_source(source, manifest, commit, tree=EXPECTED_TREE, parent=EXPECTED_PARENT,
                  manifest_sha256=EXPECTED_MANIFEST_SHA256):
    source = Path(source).resolve(strict=True)
    manifest = Path(manifest).resolve(strict=True)
    require(source.is_dir() and manifest.is_file(), "source checkout or manifest is missing")
    require(commit == EXPECTED_COMMIT, "source commit differs from actual candidate receipt")
    require(tree == EXPECTED_TREE and parent == EXPECTED_PARENT,
            "source tree or parent differs from the approved recovery pin")
    require(manifest_sha256 == EXPECTED_MANIFEST_SHA256 and digest(manifest) == manifest_sha256,
            "source manifest digest differs from the approved recovery pin")
    actual = git(source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
    require(actual == [commit, tree, parent], "source commit, tree, or parent differs")
    require(not git(source, "status", "--porcelain", "--untracked-files=all"),
            "source checkout is dirty")
    rows = read_source_manifest(manifest)
    tracked = sorted(name for name in git(source, "ls-files", "-z").split("\0") if name)
    require(sorted(rows) == tracked, "source manifest does not cover the exact tracked source")
    for name, expected in rows.items():
        path = source / name
        require(not path.is_symlink() and path.is_file() and digest(path) == expected,
                f"source manifest mismatch: {name}")
    material = (source / "e2e/src/material.rs").read_text()
    registry = material.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    steps = re.findall(r'"(M[0-9]+)"', registry)
    require(len(steps) == len(set(steps)) == EXPECTED_STEPS,
            "Material registry is not the exact 447-step suite")
    require({"M424", "M451", "M458", "M459"}.issubset(steps),
            "Inherited Extended FAB steps are missing")
    prior = git(source, "show", parent + ":e2e/src/material.rs")
    block = prior.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    inherited = re.findall(r'"(M[0-9]+)"', block)
    require(len(inherited) == 443 and len(set(inherited)) == 443
            and steps == inherited + ["M433", "M434", "M454", "M455"],
            "Standard FAB registry differs from exact parent plus four ordered steps")
    require(inherited[-6:] == ["M431", "M432", "M435", "M436", "M437", "M438"],
            "inherited Carousel tail differs from the exact six ordered steps")
    require({"M425", "M426", "M427", "M428", "M429", "M430"}.issubset(inherited),
            "inherited Progress steps are missing")
    return {
        "source": str(source), "source_commit": commit, "source_tree": tree,
        "source_parent": parent, "source_manifest": str(manifest),
        "source_manifest_sha256": manifest_sha256, "source_files": len(rows),
        "material_steps": steps,
    }


def binary(path, expected_name):
    path = Path(path).resolve(strict=True)
    require(path.is_file() and path.name == expected_name and path.stat().st_mode & 0o111,
            f"expected executable {expected_name}")
    return {"path": str(path), "sha256": digest(path)}


def sealed_entries(manifest, root):
    entries = {}
    for line in manifest.read_text().splitlines():
        parts = line.split("  ", 1)
        require(len(parts) == 2, f"malformed build seal: {manifest.name}")
        expected, name = parts
        relative = Path(name)
        require(re.fullmatch(r"[0-9a-f]{64}", expected) is not None
                and not relative.is_absolute() and ".." not in relative.parts
                and name not in entries, f"unsafe or duplicate build path: {name}")
        path = root / relative
        require(not path.is_symlink() and path.is_file() and digest(path) == expected,
                f"build seal mismatch: {name}")
        entries[name] = expected
    return entries


def verify_build(args, source):
    build = Path(args.build_root).resolve(strict=True)
    marker = build / "BUILD-COMPLETE"
    stock_manifest = build / "stock.sha256"
    native_manifest = build / "native/SHA256SUMS"
    require(marker.is_file() and stock_manifest.is_file() and native_manifest.is_file(),
            "stock build seal is incomplete")
    require(marker.read_text().splitlines()
            == [source["source_tree"], source["source_manifest_sha256"]],
            "BUILD-COMPLETE names a different source tree or manifest")
    stock = sealed_entries(stock_manifest, build)
    native = sealed_entries(native_manifest, build / "native")
    e2e = Path(args.e2e).resolve(strict=True)
    gallery = Path(args.gallery).resolve(strict=True)
    devtools = Path(args.devtools).resolve(strict=True)
    require(e2e == (build / "stock/debug/surface-e2e").resolve()
            and stock.get("stock/debug/surface-e2e") == digest(e2e),
            "surface-e2e is not the sealed stock binary")
    require(gallery == (build / "native/surface-material-gallery").resolve()
            and native == {
                "surface-material-gallery": digest(gallery),
                "surface-devtools": digest(devtools),
            }, "Native binaries do not match the exact native seal")
    require(devtools == (build / "native/surface-devtools").resolve(),
            "surface-devtools is not at the sealed build path")
    if hasattr(args, "web_root"):
        web_root = Path(args.web_root).resolve(strict=True)
        sealed_web_root = build / "stock/web/release"
        require(web_root == sealed_web_root.resolve(),
                "web root is not the sealed stock Web build")
        expected_web = {
            name.removeprefix("stock/web/release/"): value
            for name, value in stock.items()
            if name.startswith("stock/web/release/")
        }
        actual_web = {}
        for item in sorted(web_root.rglob("*")):
            require(not item.is_symlink(), "web root contains a symbolic link")
            if item.is_file():
                actual_web[item.relative_to(web_root).as_posix()] = digest(item)
        require(expected_web == actual_web,
                "Web build files differ from the stock build seal")
    return {
        "build_root": str(build),
        "build_complete_sha256": digest(marker),
        "stock_manifest_sha256": digest(stock_manifest),
        "native_manifest_sha256": digest(native_manifest),
        "stock_files": len(stock), "native_files": len(native),
        "web_files": len(expected_web) if hasattr(args, "web_root") else None,
    }


def browser_inputs(args):
    source = verify_source(args.source, args.manifest, args.commit, args.tree,
                           args.parent, args.manifest_sha256)
    build = verify_build(args, source)
    e2e = binary(args.e2e, "surface-e2e")
    gallery = binary(args.gallery, "surface-material-gallery")
    devtools = binary(args.devtools, "surface-devtools")
    web_root = Path(args.web_root).resolve(strict=True)
    require((web_root / "material-gallery").is_dir(),
            "web root does not contain the material-gallery app")
    chrome = Path(args.chrome).resolve(strict=True)
    require(chrome.is_file() and chrome.stat().st_mode & 0o111, "Chrome executable is missing")
    web_entries = []
    for item in sorted(web_root.rglob("*")):
        if item.is_symlink():
            raise RuntimeError("web root contains a symbolic link")
        if item.is_file():
            web_entries.append(f"{digest(item)}  {item.relative_to(web_root).as_posix()}")
    web_seal = hashlib.sha256(("\n".join(web_entries) + "\n").encode()).hexdigest()
    return {**source, **build, "surface_e2e": e2e, "gallery": gallery, "devtools": devtools,
            "web_root": str(web_root), "web_root_files": len(web_entries),
            "web_root_manifest_sha256": web_seal, "chrome": str(chrome),
            "chrome_sha256": digest(chrome)}


def verify_browser_inputs(args, before):
    after = browser_inputs(args)
    require(after == before, "a pinned Browser input changed during the run")
    return after


def common_source_args(parser):
    parser.add_argument("--source", type=Path, required=True, help="exact candidate checkout")
    parser.add_argument("--commit", required=True, help="full commit SHA for this prepared source tree")
    parser.add_argument("--tree", default=EXPECTED_TREE)
    parser.add_argument("--parent", default=EXPECTED_PARENT)
    parser.add_argument("--manifest", type=Path, required=True, help="controller SHA-256 manifest")
    parser.add_argument("--manifest-sha256", default=EXPECTED_MANIFEST_SHA256)


def common_binary_args(parser):
    parser.add_argument("--build-root", type=Path, required=True,
                        help="controller build root with BUILD-COMPLETE and seals")
    parser.add_argument("--e2e", type=Path, required=True, help="built full surface-e2e executable")
    parser.add_argument("--gallery", type=Path, required=True, help="built surface-material-gallery executable")
    parser.add_argument("--devtools", type=Path, required=True, help="built surface-devtools executable")


def write_json(path, value):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


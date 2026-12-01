#!/usr/bin/env python3
"""Run two headless native profiles twice through Page, CLI, and MCP."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

from runtime_common import binary, common_binary_args, common_source_args, digest, verify_build
from runtime_common import require, verify_source, write_json

HERE = Path(__file__).resolve().parent
NATIVE_TOOLS = HERE.parent / "extended-fab/native/tools"
HELPERS = ("extended_fab_native.py", "gallery_transport.py", "native_runtime.py",
           "render_helpers.py", "window_check.py")


def prepare_toolkit(args, out):
    source = verify_source(args.source, args.manifest, args.commit, args.tree,
                           args.parent, args.manifest_sha256)
    binary(args.e2e, "surface-e2e")
    build = verify_build(args, source)
    binaries = {
        "surface-material-gallery": Path(args.gallery).resolve(strict=True),
        "surface-devtools": Path(args.devtools).resolve(strict=True),
    }
    for name, executable in binaries.items():
        require(executable.is_file() and executable.name == name and executable.stat().st_mode & 0o111,
                f"expected executable {name}")
    kit = out / "native-toolkit"
    kit.mkdir(mode=0o700)
    for name in HELPERS:
        shutil.copyfile(NATIVE_TOOLS / name, kit / name)
    shutil.copyfile(HERE / "runtime_common.py", kit / "runtime_common.py")
    binary_dir = kit / "native-bin"
    binary_dir.mkdir(mode=0o700)
    rows = []
    for name, original in binaries.items():
        linked = binary_dir / name
        linked.symlink_to(original)
        rows.append(f"{digest(original)}  {name}")
    manifest = binary_dir / "SHA256SUMS"
    manifest.write_text("\n".join(rows) + "\n")
    manifest_sha256 = digest(manifest)
    pins = {**source, **build, "binary_manifest": str(manifest),
            "binary_manifest_sha256": manifest_sha256, "build": str(binary_dir),
            "gallery_path": str(binaries["surface-material-gallery"]),
            "devtools_path": str(binaries["surface-devtools"]),
            "gallery_binary_sha256": digest(binaries["surface-material-gallery"]),
            "devtools_binary_sha256": digest(binaries["surface-devtools"])}
    encoded = json.dumps(pins, ensure_ascii=False)
    (kit / "create-config.py").write_text(
        "import json\nfrom pathlib import Path\n"
        "from runtime_common import digest, require, verify_source\n"
        f"PINS = json.loads({encoded!r})\n"
        "def source_check():\n"
        "    now = verify_source(PINS['source'], PINS['source_manifest'], PINS['source_commit'], "
        "manifest_sha256=PINS['source_manifest_sha256'])\n"
        "    return {k: now[k] for k in ('source', 'source_commit', 'source_tree', "
        "'source_parent', 'source_manifest_sha256', 'source_files')}\n"
        "def stock_check(build):\n"
        "    require(Path(build).resolve() == Path(PINS['build']).resolve(), 'native binary root differs')\n"
        "    manifest = Path(PINS['binary_manifest'])\n"
        "    require(digest(manifest) == PINS['binary_manifest_sha256'], 'native manifest changed')\n"
        "    checked = set()\n"
        "    for line in manifest.read_text().splitlines():\n"
        "        expected, name = line.split('  ', 1)\n"
        "        path = manifest.parent / name\n"
        "        target = PINS['gallery_path'] if name == 'surface-material-gallery' else PINS['devtools_path']\n"
        "        require(path.is_file() and path.resolve() == Path(target).resolve() "
        "and digest(path) == expected, "
        "'native executable changed')\n"
        "        checked.add(name)\n"
        "    require(checked == {'surface-material-gallery', 'surface-devtools'}, "
        "'native manifest inventory differs')\n"
        "    return {k: PINS[k] for k in ('binary_manifest', 'binary_manifest_sha256', "
        "'gallery_binary_sha256', 'devtools_binary_sha256', 'build')}\n"
    )
    config = {**pins, "source_manifest_sha256": source["source_manifest_sha256"]}
    config_path = kit / "config.json"
    write_json(config_path, config)
    return source, build, binaries, kit, config_path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    common_source_args(parser)
    common_binary_args(parser)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    require(sys.platform == "darwin", "native CoreGraphics window checks require macOS")
    out = args.out.resolve()
    require(not out.exists() and out != out.parent, "Native output must be a fresh directory")
    out.mkdir(mode=0o700, parents=True)
    source, build, binaries, kit, config = prepare_toolkit(args, out)
    invocation = {
        **source,
        **build,
        "surface_e2e": binary(args.e2e, "surface-e2e"),
        "gallery": {"path": str(binaries["surface-material-gallery"]),
                    "sha256": digest(binaries["surface-material-gallery"])},
        "devtools": {"path": str(binaries["surface-devtools"]),
                     "sha256": digest(binaries["surface-devtools"])},
        "config_sha256": digest(config),
        "gallery_profiles": ["wide-light", "compact-dark-rtl"],
        "repeats": 2,
        "screenshot_transports": ["Page.screenshot", "CLI", "MCP"],
    }
    write_json(out / "invocation.json", invocation)
    capture = kit / "run-01"
    command = [sys.executable, "-B", str(kit / "extended_fab_native.py"), "run",
               "--config", str(config), "--config-sha256", digest(config),
               "--out", str(capture)]
    result = subprocess.run(command, cwd=kit, stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (out / "native-runner.log").write_text(result.stdout)
    require(result.returncode == 0, "native Page/CLI/MCP replay failed; see native-runner.log")
    after = verify_source(args.source, args.manifest, args.commit, args.tree,
                          args.parent, args.manifest_sha256)
    require(after == source, "source checkout changed during the native replay")
    require(verify_build(args, after) == build,
            "stock build changed during the native replay")
    for name, path, expected in (
        ("surface-material-gallery", Path(args.gallery), invocation["gallery"]["sha256"]),
        ("surface-devtools", Path(args.devtools), invocation["devtools"]["sha256"]),
        ("surface-e2e", Path(args.e2e), invocation["surface_e2e"]["sha256"]),
    ):
        require(digest(path.resolve(strict=True)) == expected,
                f"{name} binary changed during the native replay")
    report = json.loads((capture / "report.json").read_text())
    require(report.get("source_commit") == source["source_commit"]
            and set(report.get("runs", {})) == {"1", "2"},
            "native receipt does not bind both repeats to the pinned source")
    write_json(out / "native-summary.json", {
        "status": "PASS", "source_commit": source["source_commit"],
        "profiles": 2, "repeats": 2,
        "transports": ["Page.screenshot", "CLI", "MCP"],
        "native_receipt_sha256": digest(capture / "SHA256SUMS"),
    })
    print(json.dumps({"status": "PASS", "source_commit": source["source_commit"],
                      "profiles": 2, "repeats": 2,
                      "output": str(capture)}, indent=2))


if __name__ == "__main__":
    main()


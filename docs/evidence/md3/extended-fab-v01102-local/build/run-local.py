#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Verify pinned Extended FAB inputs and print or run offline/read-only readers."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

KIT = Path(__file__).resolve().parent
SOURCE = Path("/tmp/surface-md3-recovery/extended-fab-v01102-candidate").resolve(strict=True)
BUILD = KIT / "build"
PYTHON = "/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(*args):
    return subprocess.check_output(
        ["git", "--no-optional-locks", "-C", str(SOURCE), *args], text=True,
        env=dict(os.environ, GIT_OPTIONAL_LOCKS="0"),
    ).strip()


def verify_file_manifest(manifest, root):
    seen = set()
    for row in manifest.read_text().splitlines():
        expected, relative = row.split("  ", 1)
        rel = Path(relative)
        if rel.is_absolute() or ".." in rel.parts or relative in seen:
            raise RuntimeError(f"unsafe or duplicate manifest entry: {relative}")
        seen.add(relative)
        path = root / rel
        if path.is_symlink() or not path.is_file() or sha(path) != expected:
            raise RuntimeError(f"sealed input changed: {relative}")
    return seen


def verify_inputs():
    state_path = KIT / "runtime-pins.json"
    if not state_path.is_file():
        raise RuntimeError("runtime is not bound; run prepare-runtime.sh after BUILD-COMPLETE")
    state = json.loads(state_path.read_text())
    expected = (state["source_commit"], state["source_tree"], state["source_parent"])
    if tuple(git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()) != expected:
        raise RuntimeError("candidate source revision differs from runtime pins")
    if git("status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("candidate source worktree is dirty")
    source_manifest = KIT / "source.sha256"
    native_source_manifest = KIT / "native-reader/source.sha256"
    stock = BUILD / "stock.sha256"
    native_manifest = BUILD / "native/SHA256SUMS"
    marker = BUILD / "BUILD-COMPLETE"
    if source_manifest.read_bytes() != native_source_manifest.read_bytes():
        raise RuntimeError("controller and Native source manifests differ")
    if sha(source_manifest) != state["source_manifest_sha256"]:
        raise RuntimeError("source manifest changed")
    if sha(marker) != state["build_complete_sha256"] or marker.read_text().splitlines() != [
        state["source_tree"], state["source_manifest_sha256"],
    ]:
        raise RuntimeError("BUILD-COMPLETE changed or names another source")
    if sha(stock) != state["stock_manifest_sha256"]:
        raise RuntimeError("stock manifest changed")
    if sha(native_manifest) != state["native_manifest_sha256"]:
        raise RuntimeError("Native manifest changed")
    verify_file_manifest(source_manifest, SOURCE)
    verify_file_manifest(stock, BUILD)
    verify_file_manifest(native_manifest, native_manifest.parent)

    reader_manifest = KIT / "reader-inputs.sha256"
    if sha(reader_manifest) != state["reader_inputs_sha256"]:
        raise RuntimeError("reader manifest changed")
    expected_readers = verify_file_manifest(reader_manifest, KIT)
    actual_readers = {
        path.relative_to(KIT).as_posix()
        for folder in (KIT / "native-reader", KIT / "browser-reader")
        for path in folder.iterdir() if path.is_file()
    }
    if actual_readers != expected_readers:
        raise RuntimeError("reader file inventory differs")

    native_config = KIT / "native-reader/config.json"
    browser_config = KIT / "browser-reader/full-config.json"
    if sha(native_config) != state["native_config_sha256"]:
        raise RuntimeError("Native config changed")
    if sha(browser_config) != state["browser_config_sha256"]:
        raise RuntimeError("Browser config changed")
    native = json.loads(native_config.read_text())
    browser = json.loads(browser_config.read_text())
    if (native["source_commit"], native["source_tree"], native["source_parent"]) != expected:
        raise RuntimeError("Native config points at another source")
    if (browser["source_commit"], browser["source_tree"]) != expected[:2]:
        raise RuntimeError("Browser config points at another source")
    if browser["steps"] != state["steps"] or len(browser["steps"]) != 429:
        raise RuntimeError("Browser Material registry differs from the exact 429 steps")
    if browser["steps"][-6:] != ["M423", "M439", "M440", "M453", "M424", "M451"]:
        raise RuntimeError("Card and Extended FAB steps are in the wrong order")
    if browser["runner_sha256"] != sha(Path(browser["runner"])):
        raise RuntimeError("stock E2E runner changed")
    return state, native_config, browser_config


def commands(state, native_config, browser_config):
    native_hash = sha(native_config)
    browser_hash = sha(browser_config)
    native_out = Path(state["native_output"])
    browser_out = Path(state["browser_output"])
    native_tool = KIT / "native-reader/extended_fab_native.py"
    browser_tool = KIT / "browser-reader/run.py"
    artifacts = browser_out / "artifacts"
    return [
        [PYTHON, "-E", "-B", str(native_tool), "run", "--config", str(native_config),
         "--config-sha256", native_hash, "--out", str(native_out)],
        [PYTHON, "-E", "-B", str(native_tool), "verify", "--config", str(native_config),
         "--config-sha256", native_hash, "--out", str(native_out)],
        [PYTHON, "-E", "-B", str(browser_tool), "--config", str(browser_config),
         "--config-sha256", browser_hash, "--out", str(browser_out), "--timeout", "1200"],
        [PYTHON, "-E", "-B", str(KIT / "browser-reader/verify_extended_fab_motion.py"), str(artifacts)],
        [PYTHON, "-E", "-B", str(KIT / "browser-reader/verify_extended_fab_ripple.py"), str(artifacts)],
        [PYTHON, "-E", "-B", str(KIT / "browser-reader/verify_card_artwork_cli.py"), str(artifacts)],
        [PYTHON, "-E", "-B", str(KIT / "browser-reader/verify_card_ripple.py"), str(artifacts)],
        [PYTHON, "-E", "-B", str(KIT / "browser-reader/verify_pixels.py"), str(artifacts)],
    ]


def execute(commands_list, state):
    native_out = Path(state["native_output"])
    browser_out = Path(state["browser_output"])
    if native_out.exists() or browser_out.exists():
        raise RuntimeError("runtime output path already exists; keep old evidence and use a fresh kit")
    readbacks = []
    for index, command in enumerate(commands_list):
        if index in (0, 2):
            print("RUN:", shlex.join(command), flush=True)
            subprocess.run(command, check=True)
        elif index == 1:
            print("VERIFY:", shlex.join(command), flush=True)
            subprocess.run(command, check=True)
        else:
            completed = subprocess.run(command, check=True, capture_output=True, text=True)
            payload = json.loads(completed.stdout)
            if payload.get("status", "").upper() != "PASS":
                raise RuntimeError(f"offline readback did not PASS: {command[-2]}")
            names = {
                3: "independent-extended-fab-motion.json",
                4: "independent-extended-fab-ripple.json",
                5: "independent-card-artwork.json",
                6: "independent-card-ripple.json",
                7: "independent-tabs-contrast.json",
            }
            name = names[index]
            (browser_out / name).write_text(json.dumps(payload, indent=2) + "\n")
            readbacks.append(name)
            print(json.dumps({"readback": name, "status": payload["status"]}))
    focused = json.loads((browser_out / "focused-result.json").read_text())
    if not focused.get("checks") or not all(focused["checks"].values()):
        raise RuntimeError("Browser focused result contains failed checks")
    summary = {
        "status": "PASS", "source_commit": state["source_commit"],
        "source_tree": state["source_tree"], "steps": len(state["steps"]),
        "native_report_sha256": sha(native_out / "SHA256SUMS"),
        "browser_result_sha256": sha(browser_out / "focused-result.json"),
        "offline_readbacks": readbacks,
        "native_scope": state["native_endpoint_limitation"],
    }
    (KIT / "runtime-result.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", action="store_true", help="launch Native and Browser only after all pins pass")
    args = parser.parse_args()
    state, native_config, browser_config = verify_inputs()
    command_list = commands(state, native_config, browser_config)
    print(json.dumps({
        "status": "INPUTS_VERIFIED", "source_commit": state["source_commit"],
        "source_tree": state["source_tree"], "steps": len(state["steps"]),
        "commands": [shlex.join(command) for command in command_list],
    }, indent=2))
    if args.run:
        execute(command_list, state)


if __name__ == "__main__":
    main()

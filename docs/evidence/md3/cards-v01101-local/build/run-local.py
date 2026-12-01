#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Verify bound Cards inputs and print or run the Native and Browser readers."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

KIT = Path(__file__).resolve().parent
SOURCE = Path("/tmp/surface-md3-recovery/cards-v01101-after-tabs-pr288").resolve(strict=True)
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
            raise RuntimeError(f"unsafe or duplicate manifest item: {relative}")
        seen.add(relative)
        path = root / rel
        if path.is_symlink() or not path.is_file() or sha(path) != expected:
            raise RuntimeError(f"manifest input changed: {relative}")
    return seen


def verify_inputs():
    state_path = KIT / "runtime-pins.json"
    if not state_path.is_file():
        raise RuntimeError("runtime is not bound; run prepare-runtime.sh after BUILD-COMPLETE")
    state = json.loads(state_path.read_text())
    expected = [state["source_commit"], state["source_tree"], state["source_parent"]]
    if git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines() != expected:
        raise RuntimeError("candidate source revision differs from runtime pins")
    if git("status", "--porcelain", "--untracked-files=all"):
        raise RuntimeError("candidate source worktree is dirty")
    source_manifest = KIT / "source.sha256"
    stock = BUILD / "stock.sha256"
    native_manifest = BUILD / "native" / "SHA256SUMS"
    marker = BUILD / "BUILD-COMPLETE"
    if sha(source_manifest) != state["source_manifest_sha256"]:
        raise RuntimeError("source manifest changed")
    if sha(marker) != state["build_complete_sha256"] or marker.read_text().splitlines() != [
        state["source_tree"], state["source_manifest_sha256"],
    ]:
        raise RuntimeError("BUILD-COMPLETE changed or names another source")
    if sha(stock) != state["stock_manifest_sha256"]:
        raise RuntimeError("stock manifest changed")
    if sha(native_manifest) != state["native_manifest_sha256"]:
        raise RuntimeError("Native binary manifest changed")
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
    if native["source_commit"] != state["source_commit"] or native["source_tree"] != state["source_tree"]:
        raise RuntimeError("Native config points at another source")
    if browser["source_commit"] != state["source_commit"] or browser["source_tree"] != state["source_tree"]:
        raise RuntimeError("Browser config points at another source")
    if browser["steps"] != state["steps"] or len(browser["steps"]) != 427:
        raise RuntimeError("Browser Material registry differs from the pinned 427 steps")
    if browser["runner_sha256"] != sha(Path(browser["runner"])):
        raise RuntimeError("stock E2E runner changed")
    return state, native_config, browser_config


def command_lines(state, native_config, browser_config):
    native_hash = sha(native_config)
    browser_hash = sha(browser_config)
    native_out = Path(state["native_output"])
    browser_out = Path(state["browser_output"])
    native_script = KIT / "native-reader/card_native_q111.py"
    native_verify = KIT / "native-reader/verify_q111_capture.py"
    browser_script = KIT / "browser-reader/run.py"
    art = KIT / "browser-reader/verify_card_artwork_cli.py"
    ripple = KIT / "browser-reader/verify_card_ripple.py"
    contrast = KIT / "browser-reader/verify_pixels.py"
    artifacts = browser_out / "artifacts"
    return [
        [PYTHON, "-E", "-B", str(native_script), str(native_config), native_hash, str(native_out)],
        [PYTHON, "-E", "-B", str(native_verify), str(native_config), str(native_out)],
        [PYTHON, "-E", "-B", str(browser_script), "--config", str(browser_config),
         "--config-sha256", browser_hash, "--out", str(browser_out), "--timeout", "1200"],
        [PYTHON, "-E", "-B", str(art), str(artifacts)],
        [PYTHON, "-E", "-B", str(ripple), str(artifacts)],
        [PYTHON, "-E", "-B", str(contrast), str(artifacts)],
    ]


def run(commands, state):
    native_out = Path(state["native_output"])
    browser_out = Path(state["browser_output"])
    if native_out.exists() or browser_out.exists():
        raise RuntimeError("runtime output path already exists; choose a fresh sealed kit")
    for index, command in enumerate(commands):
        if index in (0, 2):
            print("RUN:", shlex.join(command), flush=True)
            subprocess.run(command, check=True)
        elif index == 1:
            print("VERIFY:", shlex.join(command), flush=True)
            subprocess.run(command, check=True)
        else:
            result = subprocess.run(command, check=True, capture_output=True, text=True)
            payload = json.loads(result.stdout)
            if payload.get("status", "").upper() != "PASS":
                raise RuntimeError(f"independent readback did not PASS: {command[-2]}")
            name = {
                3: "independent-card-artwork.json",
                4: "independent-card-ripple.json",
                5: "independent-tabs-contrast.json",
            }[index]
            (browser_out / name).write_text(json.dumps(payload, indent=2) + "\n")
            print(json.dumps({"readback": name, "status": payload.get("status")}, indent=2))
    focused = json.loads((browser_out / "focused-result.json").read_text())
    if not focused.get("checks") or not all(focused["checks"].values()):
        raise RuntimeError("Browser run focused-result has failed checks")
    summary = {
        "status": "PASS", "source_commit": state["source_commit"],
        "source_tree": state["source_tree"], "steps": len(state["steps"]),
        "native_report_sha256": sha(native_out / "SHA256SUMS"),
        "browser_result_sha256": sha(browser_out / "focused-result.json"),
        "readbacks": ["Card artwork", "Card ripple", "Tabs Increased contrast"],
    }
    (KIT / "runtime-result.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(json.dumps(summary, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run", action="store_true", help="launch Native and Browser after all pins pass")
    args = parser.parse_args()
    state, native_config, browser_config = verify_inputs()
    commands = command_lines(state, native_config, browser_config)
    print(json.dumps({
        "status": "INPUTS_VERIFIED", "source_commit": state["source_commit"],
        "source_tree": state["source_tree"], "steps": len(state["steps"]),
        "commands": [shlex.join(command) for command in commands],
    }, indent=2))
    if args.run:
        run(commands, state)


if __name__ == "__main__":
    main()

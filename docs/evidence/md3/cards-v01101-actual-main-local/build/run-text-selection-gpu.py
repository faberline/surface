"""Run the exact Cards inherited text selection GPU tests with a process-owned window guard."""
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
from time import monotonic, sleep

KIT = Path(__file__).resolve().parent
ROOT = KIT.parent
SOURCE = ROOT / "cards-v01101-on-tabs-actual-main"
BROWSER = ROOT / "cards-v01101-actual-main-browser-run-01"
COMMIT = "875db56a767a8671150f932ae738d5aff75a027e"


def main():
    head = subprocess.check_output(["git", "-C", str(SOURCE), "rev-parse", "HEAD"], text=True).strip()
    assert head == COMMIT
    last = json.loads((BROWSER / "headless-window-observation.json").read_text())
    assert not any(last[field] for field in ("problems", "visible_owned_windows", "remaining_observed_processes"))
    out = KIT / "metal-text-selection"
    out.mkdir()
    (out / "guard-ledger").mkdir()
    guard = runpy.run_path(str(KIT / "browser-reader/observer.py"))
    target = "/tmp/cargo-target/surface-cards-v01101-on-tabs-actual-main"
    cargo_paths = [str(Path.home() / p) for p in (".cargo/bin", ".local/bin")]
    environment = os.environ | {
        "PATH": os.pathsep.join([*cargo_paths, "/opt/homebrew/bin", os.environ["PATH"]]),
        "CARGO_BUILD_JOBS": "2", "CARGO_HOME": str(ROOT / "cargo-home"),
        "CARGO_TARGET_DIR": target, "CARGO_BUILD_BUILD_DIR": target + "/build",
        "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0", "CARGO_INCREMENTAL": "0",
        "DEVELOPER_DIR": "/Library/Developer/CommandLineTools",
        "SURFACE_GPU_EVIDENCE": str(out / "gpu-offscreen.png"),
    }
    for name in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"):
        environment.pop(name, None)
    environment["SDKROOT"] = subprocess.check_output(
        ["xcrun", "--sdk", "macosx", "--show-sdk-path"], env=environment, text=True,
    ).strip()
    problems = []
    windows = guard["WindowOwners"]()
    with (out / "check-gpu.log").open("xb") as log:
        command = ["cap", "cargo", "test", "--locked", "-p", "surface-wgpu", "--test",
                   "text_selection_gpu", "--", "--ignored", "--nocapture"]
        child = subprocess.Popen(command, cwd=SOURCE, env=environment, stdout=log,
                                 stderr=subprocess.STDOUT, start_new_session=True)
        observer = guard["Observer"](out, windows, Path("/usr/bin/false"),
                                    Path("/usr/bin/false"), child.pid)
        owned = {}
        try:
            deadline = monotonic() + 900
            while child.poll() is None:
                owned = observer.sample()
                if observer.visible or monotonic() > deadline:
                    problems.append("visible owned window or offscreen test timeout")
                    guard["terminate_owned"](child, owned)
                    break
                sleep(.05)
        except BaseException:
            problems.append("window observation stopped")
            guard["terminate_owned"](child, owned)
            raise
        finally:
            code = child.wait(timeout=12)
            survivors = observer.sample()
            deadline = monotonic() + 5
            while survivors and monotonic() < deadline:
                sleep(.05)
                survivors = observer.sample()
            if survivors:
                problems.append("offscreen test left owned processes")
                guard["terminate_owned"](child, survivors)
            saved = observer.report(code, observer.sample(), problems)
            (out / "headless-window-observation.json").write_text(json.dumps(saved, indent=2) + "\n")
    log = (out / "check-gpu.log").read_text()
    counts = [int(n) for n in re.findall(r"test result: ok\. (\d+) passed; 0 failed;", log)]
    assert code == 0 and not problems and not observer.visible
    assert counts == [2]
    assert subprocess.check_output(
        ["git", "-C", str(SOURCE), "rev-parse", "HEAD"], text=True,
    ).strip() == COMMIT
    print(json.dumps({"status": "PASS", "passed": sum(counts), "head": head, "windows": 0}))


if __name__ == "__main__":
    main()

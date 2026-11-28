"""Run the detached Switch probe and check its live owned windows."""

import hashlib
import json
import os
from pathlib import Path
import select
import subprocess
import sys
from time import monotonic, sleep

from window_check import onscreen_windows


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


records, target, output = [Path(value).resolve(strict=True) for value in sys.argv[1:4]]
executables = []
for line in records.read_text().splitlines():
    if not line.startswith("{"):
        continue
    entry = json.loads(line)
    if (entry.get("reason") == "compiler-artifact"
            and entry.get("target", {}).get("name") == "switch_accessibility"
            and entry.get("executable")):
        executables.append(Path(entry["executable"]).resolve(strict=True))
assert len(executables) == 1 and executables[0].is_relative_to(target), executables
executable = executables[0]
assert executable.is_file() and os.access(executable, os.X_OK)
process_env = dict(os.environ, SURFACE_APPKIT_WINDOW_GATE="1", TMPDIR=str(output))
for variable in ("DISPLAY","WAYLAND_DISPLAY","WAYLAND_SOCKET"):
    process_env.pop(variable, None)

samples = []
with (output / "switch-assertions.stderr").open("wb") as stderr:
    proc = subprocess.Popen([str(executable)], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=stderr, env=process_env, cwd=output, text=True)
    try:
        deadline = monotonic() + 12
        line = ""
        while monotonic() < deadline and proc.poll() is None:
            count = onscreen_windows(proc.pid)
            samples.append(count)
            assert count == 0, "detached probe has an on-screen window"
            if select.select([proc.stdout], [], [], .05)[0]:
                line = proc.stdout.readline()
                break
        (output / "switch-assertions.stdout").write_text(line)
        assert line.rstrip("\n") == "APPKIT_SWITCH_ASSERTIONS_PASSED", "AppKit assertions failed"
        for _ in range(4):
            assert proc.poll() is None, "probe exited before the final window sample"
            count = onscreen_windows(proc.pid)
            samples.append(count)
            assert count == 0, "detached view owns an on-screen window"
            sleep(.02)
        proc.stdin.write("window-check-complete\n")
        proc.stdin.flush()
        assert proc.wait(timeout=4) == 0, "probe exit failed"
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait(timeout=4)

report = {
    "probe_executable_sha256":sha(executable), "assertions":"passed",
    "build_receipt_sha256":sha(records), "monitor":"CoreGraphics owner PID",
    "test_owned_visible_window_counts":samples, "exited":proc.returncode == 0,
    "system_comparison":"detached native NSSwitch",
}
(output / "assertions.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, separators=(",",":")))

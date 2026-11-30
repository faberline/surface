from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import tempfile
import time

from gallery_transport import Gallery, require


def digest(path):
    sha256 = hashlib.sha256()
    with path.open("rb") as handle:
        for data in iter(lambda: handle.read(1024 * 1024), b""):
            sha256.update(data)
    return sha256.hexdigest()


@contextmanager
def launch(plan, name, width, height):
    command = [plan.gallery, "--headless", "--width", str(width), "--height", str(height),
               *getattr(plan, "native_args", ())]
    with tempfile.TemporaryDirectory(dir=plan.out.parent, prefix="surface-placeholder-session-") as tmp:
        private = Path(tmp)
        session = private / "session"
        env = os.environ.copy()
        env.pop("SURFACE_BRIDGE_SESSION", None)
        for display in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"):
            env.pop(display, None)
        env.update({
            "SURFACE_DEVTOOLS_SESSION": str(session),
            "SURFACE_REDUCED_MOTION": "1",
            "TMPDIR": str(private),
        })
        with (private / "gallery.log").open("wb") as log:
            proc = subprocess.Popen(command, cwd=private, env=env, stdout=log, stderr=subprocess.STDOUT)
            try:
                app = Gallery(plan, session, proc)
                deadline = time.monotonic() + 22
                while time.monotonic() < deadline:
                    if proc.poll() is not None:
                        raise RuntimeError(
                            f"{name} Gallery exited before readiness with status {proc.returncode}"
                        )
                    if session.is_file():
                        # Never send a token from a session readable by other users.
                        require(stat.S_IMODE(session.stat().st_mode) == 0o600, "Session mode is not 0600")
                        try:
                            snapshot = app.dom()
                        except (OSError, ValueError, RuntimeError):
                            time.sleep(0.1)
                            continue
                        break
                    time.sleep(0.1)
                else:
                    raise RuntimeError(f"{name} Gallery did not become ready")
                viewport = snapshot["layout"]["viewport"]
                require((viewport["width"], viewport["height"]) == (width, height),
                        f"{name} logical viewport was {viewport}")
                caps = app.cli(["capabilities"])
                require("Page.screenshot" in caps["methods"], "Production screenshot capability is missing")
                yield app
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try:
                        proc.wait(timeout=4)
                    except subprocess.TimeoutExpired:
                        proc.kill()
                        proc.wait(timeout=4)
                log.flush()
                if hasattr(plan, "logs"):
                    data = (private / "gallery.log").read_text(errors="replace")
                    if session.is_file():
                        try:
                            credentials = json.loads(session.read_text())
                        except (OSError, ValueError):
                            credentials = {}
                        for secret in (credentials.get("token"), credentials.get("endpoint")):
                            if isinstance(secret, str) and secret:
                                data = data.replace(secret, "[REDACTED]")
                    data = data.replace(str(private), "[PRIVATE_SESSION]")
                    data = data.replace(str(Path.home()), "[HOME]")
                    safe_lines = []
                    for line in data.splitlines():
                        if any(marker in line.lower() for marker in
                               ("token", "secret", "password", "credential", "authorization", "api_key")):
                            safe_lines.append("[REDACTED SENSITIVE LOG LINE]")
                        else:
                            line = re.sub(r"/(?:Users|private|tmp)/[^\s\"']+", "[LOCAL_PATH]", line)
                            safe_lines.append(line)
                    target = plan.logs / f"{name}.gallery.log"
                    target.write_text("\n".join(safe_lines) + "\n")


def focused(snapshot):
    return snapshot["interaction"]["focused"]


def focus_by_tab(app, target, limit=36):
    if not isinstance(limit, int) or not 1 <= limit <= 128:
        raise ValueError("Tab traversal limit must be between 1 and 128")
    steps = []
    for _ in range(limit):
        app.key("tab")
        current_focus = focused(app.dom())
        steps.append(current_focus)
        if current_focus == target:
            return steps
    raise RuntimeError(f"Tab did not reach {target}: {steps!r}")


def same_box(parent, child, tolerance=0.5):
    return all(child[k] >= parent[k] - tolerance
               and child[k] + child[d] <= parent[k] + parent[d] + tolerance
               for k, d in (("x", "width"), ("y", "height")))

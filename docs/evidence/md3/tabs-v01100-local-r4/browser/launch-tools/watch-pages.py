#!/usr/bin/env python3
"""Count targets in one guard-owned test Chrome without modifying any page."""

import argparse
import json
from pathlib import Path
import re
import time
from urllib.error import URLError
from urllib.request import ProxyHandler, build_opener


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("run", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--timeout", type=int, default=1500)
    args = parser.parse_args()
    opener = build_opener(ProxyHandler({}))
    deadline = time.monotonic() + args.timeout
    observed = 0
    with args.out.open("x", buffering=1) as output:
        while time.monotonic() < deadline:
            if (args.run / "headless-window-observation.json").exists():
                if not observed:
                    raise RuntimeError("test Chrome reports no target samples")
                return
            events = list((args.run / "guard-ledger").glob("chrome-primary-*.json"))
            if not events:
                time.sleep(1)
                continue
            if len(events) != 1:
                raise RuntimeError("expected exactly one guarded Chrome")
            try:
                event = json.loads(events[0].read_text())
            except json.JSONDecodeError:
                time.sleep(0.25)
                continue
            if not event["allowed"] or event["role"] != "chrome-primary":
                raise RuntimeError("test Chrome guard rejected the launch")
            ports = [m[1] for arg in event["argv"]
                     if (m := re.fullmatch(r"--remote-debugging-port=(\d+)", arg))]
            if len(ports) != 1 or not 0 < int(ports[0]) < 65536:
                raise RuntimeError("guard did not record a fixed Chrome port")
            try:
                with opener.open(f"http://127.0.0.1:{ports[0]}/json/list", timeout=1) as response:
                    targets = json.load(response)
            except (URLError, TimeoutError):
                time.sleep(1)
                continue
            steps = re.findall(r"^  \[([MSI]\d+)\]", (args.run / "runner.log").read_text(), re.M)
            output.write(json.dumps({"step": steps[-1] if steps else None,
                                     "total_targets": len(targets),
                                     "pages": sum(target.get("type") == "page" for target in targets)}) + "\n")
            observed += 1
            time.sleep(5)
    raise TimeoutError("guarded browser run did not reach a terminal receipt")


if __name__ == "__main__":
    main()

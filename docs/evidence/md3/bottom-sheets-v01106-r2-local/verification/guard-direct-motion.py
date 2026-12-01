#!/usr/bin/env python3
"""Run one pinned offscreen Bottom Sheet fixture and observe its window count."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import time

DURABLE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(DURABLE / "standard-fab-audit/direct-legacy"))
from window_check import onscreen_windows


def verify(file, expected):
    if not file.is_file() or hashlib.sha256(file.read_bytes()).hexdigest() != expected:
        raise ValueError(f"Digest differs for {file}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("binary", "reference", "out"):
        parser.add_argument("--" + name, required=True, type=Path)
    for name in ("binary-sha256", "reference-sha256"):
        parser.add_argument("--" + name, required=True)
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    reference = args.reference.resolve(strict=True)
    out = args.out.resolve()
    guard = out.with_name(out.name + "-guard.json")
    log = out.with_name(out.name + "-guard.log")
    if out.exists() or guard.exists() or log.exists() or not out.is_relative_to(DURABLE):
        raise ValueError("Expected a new output path in the Surface audit workspace.")
    verify(binary, args.binary_sha256)
    verify(reference, args.reference_sha256)
    samples, errors = [], []
    with log.open("x") as sink:
        child = subprocess.Popen([binary, out, reference], stdout=sink, stderr=subprocess.STDOUT)
        deadline = time.monotonic() + 45
        try:
            while child.poll() is None:
                samples.append(onscreen_windows(child.pid))
                if samples[-1]:
                    raise RuntimeError("Native fixture opened a visible window")
                if time.monotonic() >= deadline:
                    raise TimeoutError("Native fixture did not finish")
                time.sleep(.01)
        except Exception as error:
            errors.append(str(error))
        finally:
            if child.poll() is None:
                child.terminate()
            status = child.wait(timeout=5)
    verify(binary, args.binary_sha256)
    verify(reference, args.reference_sha256)
    guard.write_text(json.dumps({"binary_sha256": args.binary_sha256,
                                 "reference_sha256": args.reference_sha256,
                                 "status": status, "samples": samples, "errors": errors},
                                indent=2) + "\n")
    if status or not samples or any(samples) or errors:
        raise SystemExit(1)


if __name__ == "__main__":
    main()

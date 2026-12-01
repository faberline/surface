#!/usr/bin/env python3
"""Copy the qualified preview Browser runner with only its exact source pins changed."""

import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent


def main():
    receipt, destination = map(Path, sys.argv[1:])
    assert destination.resolve() == ROOT / "browser-actual"
    pins = json.loads(receipt.read_text())
    assert pins["material_steps"] == 437 and pins["runtime"] == "NOT_RUN"
    destination.mkdir(exist_ok=True)
    driver = (ROOT / "browser" / "run_browser.py").read_bytes()
    common = (ROOT / "browser" / "runtime_common.py").read_text()
    for key, field, length in (
        ("EXPECTED_TREE", "tree", 40),
        ("EXPECTED_PARENT", "parent", 40),
        ("EXPECTED_MANIFEST_SHA256", "manifest_sha256", 64),
    ):
        value = pins[field]
        assert re.fullmatch(rf"[0-9a-f]{{{length}}}", value)
        common, count = re.subn(rf'^{key} = "[0-9a-f]+"$', f'{key} = "{value}"',
                               common, flags=re.M)
        assert count == 1
    for name, contents in (("run_browser.py", driver), ("runtime_common.py", common.encode())):
        path = destination / name
        if path.exists():
            assert path.read_bytes() == contents, path
        else:
            path.write_bytes(contents)


if __name__ == "__main__":
    main()

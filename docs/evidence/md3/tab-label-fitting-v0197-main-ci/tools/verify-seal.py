#!/usr/bin/env python3
"""Check that a collected main evidence folder matches its SHA256SUMS file."""
import hashlib
import json
import re
import sys
from pathlib import Path, PurePosixPath

root = Path(sys.argv[1]).resolve(strict=True)
seal = root / "SHA256SUMS"
if not seal.is_file():
    raise SystemExit("SHA256SUMS is missing")
rows = seal.read_text().splitlines()
listed = []
for row in rows:
    match = re.fullmatch(r"([0-9a-f]{64})  (.+)", row)
    if not match:
        raise SystemExit("Malformed SHA256SUMS entry")
    rel = PurePosixPath(match[2])
    if rel.is_absolute() or ".." in rel.parts or rel.as_posix() != match[2]:
        raise SystemExit("Unsafe path in SHA256SUMS")
    path = root / rel
    if not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != match[1]:
        raise SystemExit(f"Digest mismatch: {match[2]}")
    listed.append(match[2])
actual = sorted(p.relative_to(root).as_posix() for p in root.rglob("*")
                if p.is_file() and p.name != "SHA256SUMS")
if listed != sorted(set(listed)) or listed != actual:
    raise SystemExit("SHA256SUMS inventory differs")
receipt = json.loads((root / "verified.json").read_text())
if receipt.get("acceptance") is not True or receipt.get("pr") != 284:
    raise SystemExit("Verified receipt does not record successful q97 main acceptance")
print(json.dumps({
    "status": "PASS",
    "files": len(listed),
    "seal_sha256": hashlib.sha256(seal.read_bytes()).hexdigest(),
    "run_id": receipt["run_id"],
    "checkout": receipt["checkout"],
    "artifact_id": receipt["artifact_id"],
}, sort_keys=True))

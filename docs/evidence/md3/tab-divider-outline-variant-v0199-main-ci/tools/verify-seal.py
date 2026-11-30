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
if (receipt.get("acceptance") is not True or receipt.get("pr") != 286
        or receipt.get("issue") != 44 or receipt.get("source_manifest_sha256") !=
        "3bacb4e6aaf538ed80f2c9c71aefe45d3faa0dab620a3adfce00bc13aa5b3051"
        or receipt.get("candidate_head") != "16735db64b0ba795cfdb6b87ca8858c2d97bb6a6"
        or receipt.get("candidate_tree") != "1a8a98cf750458d85a63a70fab175d9269816d75"
        or receipt.get("candidate_parents") != ["34d1ec5a52758909a853e537f8a0ee2711979e3b"]
        or receipt.get("checkout_tree") != "1a8a98cf750458d85a63a70fab175d9269816d75"
        or receipt.get("checkout_parents") != ["15f53bb689386eb4eba4a23007c0a9a41cb6fea6"]
        or receipt.get("run_attempt") != 1 or not isinstance(receipt.get("run_id"), int)
        or receipt.get("run_conclusion") != "success"
        or receipt.get("job_conclusions") != {"build-and-behavior": "success", "browser-e2e": "success"}
        or receipt.get("browser", {}).get("material_steps") != 420):
    raise SystemExit("Verified receipt does not record successful q99 main acceptance")
print(json.dumps({
    "status": "PASS",
    "files": len(listed),
    "seal_sha256": hashlib.sha256(seal.read_bytes()).hexdigest(),
    "run_id": receipt["run_id"],
    "checkout": receipt["checkout"],
    "artifact_id": receipt["artifact_id"],
}, sort_keys=True))

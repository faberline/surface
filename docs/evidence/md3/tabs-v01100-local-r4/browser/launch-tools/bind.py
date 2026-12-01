#!/usr/bin/env python3
"""Bind Chrome replay to the clean Tabs candidate and its built stock."""

import hashlib
import json
from pathlib import Path
import re
import subprocess


here = Path(__file__).resolve().parent
kit = here.parent
source = kit.parent / "tabs-v01100-candidate-r4"
build = kit / "build"
runner = build / "stock/debug/surface-e2e"
head = "646b843c78e416699e73a448a9dd28b3d4608e6a"
tree = "803be4b2f6c3722aef3494e5fdb46ea5aa9e1d06"


def git(*args):
    return subprocess.check_output(["git", "-C", source, "--no-optional-locks", *args], text=True).strip()


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def steps(suite, prefix):
    text = (source / f"e2e/src/{suite}.rs").read_text()
    registry = text.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]
    return re.findall(rf'"({prefix}[0-9]+)"', registry)


if git("rev-parse", "HEAD") != head or git("rev-parse", "HEAD^{tree}") != tree or git("status", "--porcelain"):
    raise RuntimeError("candidate changed")
source_digest = sha(kit / "source.sha256")
if (build / "BUILD-COMPLETE").read_text().splitlines() != [tree, source_digest]:
    raise RuntimeError("stock build has a different source seal")
material = steps("material", "M")
if len(material) != 423 or not {"M421", "M422", "M441", "M442"}.issubset(material):
    raise RuntimeError("wrong Material registry")
config = {
    "source": str(source), "source_commit": head, "source_tree": tree,
    "runner": str(runner), "runner_sha256": sha(runner),
    "reader_sha256": sha(here / "verify_pixels.py"),
    "source_manifest_sha256": source_digest,
    "stock_manifest_sha256": sha(build / "stock.sha256"),
    "steps": material, "smoke_steps": steps("smoke", "S"), "ime_steps": steps("ime", "I"),
}
out = here / "646b843-config.json"
with out.open("x") as file:
    json.dump(config, file, indent=2)
    file.write("\n")
print(sha(out))

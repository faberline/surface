"""Bind the exact finished stock build to the Extended FAB ripple headless runner."""

import argparse
from hashlib import file_digest
import json
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parent
source = (root / "surface").resolve(strict=True)
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("revision")
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
build = (root / f"build-{args.revision}").resolve(strict=True)
manifest = (root / f"source-q107-{args.revision}.sha256").resolve(strict=True)


def sha(path):
    with path.open("rb") as file:
        return file_digest(file, "sha256").hexdigest()


def git(*args):
    return subprocess.check_output(["git", "-C", str(source), *args], text=True).strip()


commit, tree = git("rev-parse", "HEAD", "HEAD^{tree}").splitlines()
source_sha = sha(manifest)
assert not git("--no-optional-locks", "status", "--porcelain")
assert (build / "BUILD-COMPLETE").read_text().splitlines() == [tree, source_sha]
runner = build / "stock/debug/surface-e2e"
stock = build / "stock.sha256"
assert len(manifest.read_text().splitlines()) == 726
common = {
    "source": str(source), "source_manifest": str(manifest), "source_sha256": source_sha,
    "source_files": 726, "source_commit": commit, "source_tree": tree,
}
browser = {
    **common,
    "build_root": str(build), "build_manifest": str(stock), "build_sha256": sha(stock),
    "build_files": len(stock.read_text().splitlines()),
    "runner": str(runner), "runner_sha256": sha(runner),
    "web_root": str(build / "stock/web/release"),
}
with args.output.open("x", encoding="utf-8") as output:
    output.write(json.dumps(browser, indent=2, sort_keys=True) + "\n")
print(f"{sha(args.output)}  {args.output}")

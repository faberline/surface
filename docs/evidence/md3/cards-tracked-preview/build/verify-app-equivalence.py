"""Verify that the Card GPU test repair preserves all stock app binaries."""
import hashlib
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
BEFORE = ROOT / "cards-tracked-r2-stock/build"
AFTER = ROOT / "cards-tracked-r3-stock/build"
CHECKOUT = ROOT / "cards-after-tracked-tabs"
BEFORE_HEAD = "bdcedc003236bdf2c0f2564e6ad717905dd4bd11"
AFTER_HEAD = "5687f87e69c03c8bf7bc7f71de6fc62abba57428"
GPU_TEST = "crates/surface-wgpu/tests/it/opacity_group.rs"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def records(root, manifest):
    found = {}
    for row in (root / manifest).read_text().splitlines():
        digest, name = row.split("  ", 1)
        path = root / name
        assert name not in found and path.is_file() and not path.is_symlink()
        assert sha(path) == digest, path
        found[name] = digest
    return found


def main():
    diff = subprocess.check_output(
        ["git", "-C", str(CHECKOUT), "diff", "--name-only", BEFORE_HEAD, AFTER_HEAD],
        text=True,
    ).splitlines()
    assert diff == [GPU_TEST], diff
    original = records(BEFORE, "stock.sha256")
    now = records(AFTER, "stock.sha256")
    original_native = records(BEFORE / "native", "SHA256SUMS")
    now_native = records(AFTER / "native", "SHA256SUMS")
    assert len(original) == 5 and set(original_native) == {"surface-material-gallery", "surface-devtools"}
    assert original == now, "stock tasks differ"
    assert original_native == now_native, "stock native binaries differ"
    print(json.dumps({
        "status": "PASS", "before_head": BEFORE_HEAD, "after_head": AFTER_HEAD,
        "paths_changed": diff, "native": now_native, "stock": now,
    }, indent=2))


if __name__ == "__main__":
    main()

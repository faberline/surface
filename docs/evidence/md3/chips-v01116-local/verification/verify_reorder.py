#!/usr/bin/env python3
"""Verify retained M468 Chips Browser evidence without launching a browser."""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from png_reader import read_png

PRODUCT = {
    "commit": "9ce9ebd0c426468151ca18f0d8ec950d3bd59f6c",
    "tree": "cfd7db5d67d5fc9d98da3381f80c00251ea3be9f",
    "parent": "8dc91bc0f077640c94c81835c65feb7aa677be7f",
    "source_path": "e2e/src/material_chip_reorder.rs",
    "source_sha256": "2522d6ff6cf81c42405ddbc061222526cb0af41f933b75bc195aac88ae75f957",
}
ARTIFACTS = (
    "material-chip-reorder-wide.png",
    "material-chip-reorder-moving.png",
    "material-chip-reorder-compact.png",
    "material-chip-reorder-wide-ax.json",
    "material-chip-reorder-compact-ax.json",
    "material-chip-reorder.json",
)
CASES = ("before", "same", "cross", "canceled", "invalid", "compact", "touch_cancel", "touch_move")
INITIAL_TO = ["chip-reorder-chen", "chip-reorder-mei", "chip-reorder-lin"]
INITIAL_CC = ["chip-reorder-tan"]
SAME_TO = ["chip-reorder-mei", "chip-reorder-lin", "chip-reorder-chen"]
CROSS_TO = ["chip-reorder-mei", "chip-reorder-lin"]
CROSS_CC = ["chip-reorder-chen", "chip-reorder-tan"]
COMPACT_TO = ["chip-reorder-mei", "chip-reorder-lin", "chip-reorder-chen"]
TOUCH_TO = ["chip-reorder-chen", "chip-reorder-mei", "chip-reorder-lin"]


def require(ok, message):
    if not ok:
        raise ValueError(message)


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def read_exact(root, name):
    require(Path(name).name == name, "Artifact name is not a basename")
    path = root / name
    require(path.is_file() and not path.is_symlink(), "Missing exact artifact: " + name)
    return path.read_bytes()


def load_json(root, name):
    raw = read_exact(root, name)
    try:
        return json.loads(raw), raw
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ValueError("Invalid JSON artifact: " + name) from error


def check_source_receipt(path, source_root):
    receipt = json.loads(path.read_text(encoding="utf-8"))
    require(receipt == PRODUCT, "Source receipt does not match the pinned M468 product")
    if source_root is not None:
        source = source_root / PRODUCT["source_path"]
        require(source.is_file() and not source.is_symlink(), "Pinned M468 source file is missing")
        require(sha256(source.read_bytes()) == PRODUCT["source_sha256"], "Pinned M468 source digest differs")
    return receipt


def check_allowlist(path, digests):
    expected = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        match = re.fullmatch(r"([0-9a-f]{64})  ([^/\\]+)", line)
        require(match is not None, "Malformed SHA-256 allow-list row")
        digest, name = match.groups()
        require(name not in expected, "Duplicate SHA-256 allow-list name")
        expected[name] = digest
    require(set(expected) == set(ARTIFACTS), "SHA-256 allow-list must name all six exact artifacts")
    missing = [name for name in ARTIFACTS if name not in digests]
    require(not missing, "Allow-listed artifacts are missing: " + ", ".join(missing))
    require(expected == digests, "Artifact SHA-256 allow-list differs")
    return expected


def check_case(name, value):
    require(isinstance(value, dict), "Case is not an object: " + name)
    expected_keys = {"visible", "rtl", "text_scale", "fields", "selected", "moves", "edits", "removals", "dragging"}
    require(set(value) == expected_keys, "Case fields differ: " + name)
    require(value["visible"] is True and value["selected"] == "chip-reorder-chen"
            and value["edits"] == 1 and value["removals"] == 0 and value["dragging"] is False,
            "Selection or action counters differ: " + name)
    require(type(value["moves"]) is int, "Move counter is not an integer: " + name)
    require(value["fields"] == {"to": value["fields"].get("to"), "cc": value["fields"].get("cc")}
            and all(isinstance(value["fields"][field], list) for field in ("to", "cc")),
            "Field order record differs: " + name)
    if name in ("before", "same", "cross", "canceled", "invalid"):
        require(value["rtl"] is False and value["text_scale"] == 1, "Wide state differs: " + name)
    else:
        require(value["rtl"] is True and value["text_scale"] == 2, "Compact RTL state differs: " + name)
    expected = {
        "before": (0, INITIAL_TO, INITIAL_CC),
        "same": (1, SAME_TO, INITIAL_CC),
        "cross": (2, CROSS_TO, CROSS_CC),
        "canceled": (2, CROSS_TO, CROSS_CC),
        "invalid": (2, CROSS_TO, CROSS_CC),
        "compact": (3, COMPACT_TO, INITIAL_CC),
        "touch_cancel": (3, COMPACT_TO, INITIAL_CC),
        "touch_move": (4, TOUCH_TO, INITIAL_CC),
    }[name]
    require((value["moves"], value["fields"]["to"], value["fields"]["cc"]) == expected,
            "Field order or move counter differs: " + name)


def check_ax(root, filename):
    tree, raw = load_json(root, filename)
    require(isinstance(tree, list) and tree, "AX snapshot is empty: " + filename)
    names = []
    for node in tree:
        if (isinstance(node, dict) and node.get("ignored") is False
                and (node.get("role") or {}).get("value") == "button"):
            names.append((node.get("name") or {}).get("value"))
    required = ("小陳", "移除小陳")
    for label in required:
        require(names.count(label) == 1, "AX snapshot lacks one independent button named " + label)
    return {"sha256": sha256(raw), "button_labels_observed": list(required),
            "claim": "AX tree labels only; no spoken-output claim"}


def changed_pixels(left, right):
    lw, lh, lrows = left
    rw, rh, rrows = right
    require((lw, lh) == (rw, rh), "Compared screenshots have different dimensions")
    return sum(lrows[y][x:x + 4] != rrows[y][x:x + 4]
               for y in range(lh) for x in range(0, lw * 4, 4))


def verify(receipt_root, allowlist=None, source_receipt=None, source_root=None):
    root = receipt_root.resolve(strict=True)
    require(root.is_dir(), "Receipt path is not a directory")
    blobs = {name: read_exact(root, name) for name in ARTIFACTS}
    digests = {name: sha256(data) for name, data in blobs.items()}
    if allowlist is not None:
        check_allowlist(allowlist.resolve(strict=True), digests)

    report = json.loads(blobs["material-chip-reorder.json"])
    require(set(report) == {*CASES, "limits"}, "M468 JSON case keys differ")
    require(report["limits"] == ["emulated touch, not physical input or spoken accessibility"],
            "M468 limitation statement differs")
    for name in CASES:
        check_case(name, report[name])
    require(report["canceled"] == report["cross"] and report["invalid"] == report["cross"],
            "Escape cancel or outside drop changed the committed cross-field order")
    require(report["touch_cancel"] == report["compact"], "Touch cancel changed compact order")

    pngs = {}
    png_checks = {}
    # The full browser viewport includes the 44 CSS pixel Gallery page header.
    dimensions = {
        "material-chip-reorder-wide.png": (1920, 1696),
        "material-chip-reorder-moving.png": (1920, 1696),
        "material-chip-reorder-compact.png": (640, 1688),
    }
    for name, expected in dimensions.items():
        decoded = read_png(blobs[name])
        require(decoded[:2] == expected, "PNG dimensions differ: " + name)
        pngs[name] = decoded
        png_checks[name] = {"sha256": digests[name], "width": decoded[0], "height": decoded[1],
                            "valid_png": True}
    diff = changed_pixels(pngs["material-chip-reorder-wide.png"],
                          pngs["material-chip-reorder-moving.png"])
    require(diff >= 100, "Wide and moving screenshots do not show a meaningful pixel change")
    png_checks["wide_vs_moving_changed_pixels"] = diff

    ax = {
        "material-chip-reorder-wide-ax.json": check_ax(root, "material-chip-reorder-wide-ax.json"),
        "material-chip-reorder-compact-ax.json": check_ax(root, "material-chip-reorder-compact-ax.json"),
    }
    result = {
        "status": "PASS", "product": PRODUCT, "artifact_sha256": digests,
        "json_case_order": list(report), "case_counters": {
            name: {key: report[name][key] for key in ("moves", "edits", "removals")}
            for name in CASES},
        "unchanged_cancel_checks": ["canceled == cross", "invalid == cross", "touch_cancel == compact"],
        "png_checks": png_checks, "ax_checks": ax,
    }
    if source_receipt is not None:
        result["source_receipt"] = check_source_receipt(source_receipt.resolve(strict=True), source_root)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt-root", type=Path, required=True,
                        help="directory with the exact six M468 Browser artifacts")
    parser.add_argument("--sha256-allowlist", type=Path,
                        help="optional sha256sum-style file with all six artifact names")
    parser.add_argument("--source-receipt", type=Path,
                        help="optional JSON receipt for the exact M468 source pins")
    parser.add_argument("--source-root", type=Path,
                        help="optional source checkout; checks the pinned Rust file digest")
    parser.add_argument("--write-report", type=Path,
                        help="optional output path; default prints the verification JSON")
    args = parser.parse_args()
    require((args.source_root is None) or (args.source_receipt is not None),
            "--source-root requires --source-receipt")
    result = verify(args.receipt_root, args.sha256_allowlist, args.source_receipt, args.source_root)
    rendered = json.dumps(result, ensure_ascii=False, indent=2) + "\n"
    if args.write_report is not None:
        args.write_report.write_text(rendered, encoding="utf-8")
    print(rendered, end="")


if __name__ == "__main__":
    main()

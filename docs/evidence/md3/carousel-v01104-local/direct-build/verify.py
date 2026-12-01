#!/usr/bin/env python3
"""Check the direct fixture's Metal, window, page-focus, and snap receipts."""
import argparse
import hashlib
import json
from pathlib import Path

from gallery_transport import read_png


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--guard", type=Path, required=True)
    args = parser.parse_args()
    report = json.loads((args.out / "report.json").read_text())
    guard = json.loads(args.guard.read_text())
    assert "Metal" in report["adapter"], report["adapter"]
    assert guard["status"] == 0 and guard["samples"] and not any(guard["samples"]) and not guard["errors"]
    assert set(("horizontal", "vertical")) == {key for key in report if key in ("horizontal", "vertical")}
    result = {}
    for axis in ("horizontal", "vertical"):
        item = report[axis]
        assert item["axis"] == axis and item["active_endpoint"] == 5
        offsets = item["snap_offsets"]
        assert len(offsets) == 6 and offsets[0] == 0 and all(a < b for a, b in zip(offsets, offsets[1:]))
        assert item["intermediate_settle_offset"] > offsets[0]
        assert item["intermediate_settle_offset"] < offsets[2]
        hashes = {}
        for state, filename in item["captures"].items():
            path = args.out / filename
            width, height, rows = read_png(path.read_bytes())
            assert (width, height) == (320, 560)
            hashes[state] = hashlib.sha256(path.read_bytes()).hexdigest()
            if state in ("start", "focus_next", "endpoint"):
                assert list(rows[1][4:8]) == item["edge_pixels"][state]
        start = item["edge_pixels"]["start"]
        focus = item["edge_pixels"]["focus_next"]
        end = item["edge_pixels"]["endpoint"]
        assert start == item["expected_start_color"]
        assert focus == item["expected_focus_color"]
        assert end == item["expected_end_color"]
        assert len({tuple(start), tuple(focus), tuple(end)}) == 3
        result[axis] = {"png_sha256": hashes, "start_edge": start, "focus_edge": focus, "end_edge": end,
                        "snap_offsets": offsets, "focus_next_offset": item["focus_next_offset"]}
    print(json.dumps({"status": "PASS", "adapter": report["adapter"],
                      "visible_windows": max(guard["samples"]), "axes": result,
                      "scope": "direct Runtime, explicit Full Screen page colors, Metal offscreen capture"}, indent=2))


if __name__ == "__main__":
    main()

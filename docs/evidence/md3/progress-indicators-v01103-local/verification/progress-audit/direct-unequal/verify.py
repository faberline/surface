#!/usr/bin/env python3
"""Read the actual bands away from the ends of each flat Metal contour."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import sys

MATRIX = Path(__file__).resolve().parent.parent / "matrix"
sys.path[:0] = [str(MATRIX), str(MATRIX / "tools")]
from gallery_transport import read_png
from thickness import measure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--guard", required=True, type=Path)
    args = parser.parse_args()
    report = json.loads((args.out / "report.json").read_text())
    guard = json.loads(args.guard.read_text())
    assert "backend: Metal" in report["adapter"]
    assert guard["status"] == 0 and guard["samples"] and not any(guard["samples"])
    assert not guard["errors"]
    assert {(c["scheme"], c["active_dp"], c["track_dp"]) for c in report["cases"]} == {
        (scheme, active, track) for scheme in ("light", "dark")
        for active, track in ((4, 8), (8, 4))
    }
    results = []
    for case in report["cases"]:
        path = args.out / case["png"]
        data = path.read_bytes()
        width, height, rows = read_png(data)
        assert (width, height) == (160, 96)
        background = list(rows[10][40 * 4:40 * 4 + 3])
        readbacks = {}
        for form, specimen in case["specimens"].items():
            assert specimen["role"] == "Progress" and specimen["name"] == "Transfer"
            assert specimen["range"] == [0, 1, 0.25]
            x, y, w, h = specimen["bounds"]
            assert (w, h) == ((120, 8) if form == "linear" else (40, 40))
            for kind in ("active", "track"):
                if form == "linear":
                    center = (x + (15 if kind == "active" else 60), y + h / 2)
                    normal = (0, 1)
                else:
                    # Active spans -90° to 0°. The remainder spans the inactive
                    # arc around 135°, with a gap at each shared endpoint.
                    angle = math.radians(-45 if kind == "active" else 135)
                    normal = (math.cos(angle), math.sin(angle))
                    center = (x + 20 + 16 * normal[0], y + 20 + 16 * normal[1])
                readback = measure(rows, center, normal, case[kind + "_rgb"], background, radius=8)
                assert abs(readback["width_px"] - case[kind + "_dp"]) <= 1.25
                readbacks[f"{form}_{kind}"] = readback
        assert set(readbacks) == {"linear_active", "linear_track", "circular_active", "circular_track"}
        results.append({"scheme": case["scheme"], "active_dp": case["active_dp"],
                        "track_dp": case["track_dp"], "readbacks": readbacks,
                        "png_sha256": hashlib.sha256(data).hexdigest()})
    assert len(results) == 4
    print(json.dumps({"status": "PASS", "adapter": report["adapter"], "results": results,
                      "window_samples": len(guard["samples"])}, indent=2))


if __name__ == "__main__":
    main()

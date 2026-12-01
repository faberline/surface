#!/usr/bin/env python3
"""Replay and check the six stock Native Progress thickness measurements."""

import argparse
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("matrix", type=Path)
    parser.add_argument("out", type=Path)
    args = parser.parse_args()
    report_path = args.matrix.resolve(strict=True) / "report.json"
    report = json.loads(report_path.read_text())
    assert len(report["profiles"]) == 6
    args.out.mkdir()
    counts = {"measured": 0, "track_absent_as_expected": 0, "long_arc_probe_required": 0}
    for profile in report["profiles"]:
        name = profile["profile"]
        pixels = profile["specimens"]["progress-linear-flat"]["pixels"]
        background = "248,242,250" if profile["theme"] == "light" else "29,27,32"
        png = report_path.parent / name / profile["image"]["name"]
        raw = subprocess.check_output([
            sys.executable, "-E", "-B", str(ROOT / "matrix/thickness.py"),
            "--png", str(png), "--report", str(report_path), "--profile", name,
            "--background", background,
            "--active", ",".join(map(str, pixels["active_rgb"])),
            "--track", ",".join(map(str, pixels["track_rgb"])),
        ])
        evidence = json.loads(raw)
        (args.out / f"{name}.json").write_bytes(raw)
        assert len(evidence["results"]) == 10
        for specimen, roles in evidence["results"].items():
            for role, result in roles.items():
                if result["status"] == "measured":
                    assert result["within_1_5px"]
                    counts["measured"] += 1
                elif not profile["known"] and specimen in (
                    "progress-circular-flat", "progress-thickness-circular-default",
                    "progress-thickness-circular-eight",
                ) and role == "track":
                    assert result["status"] == "not applicable: default unknown flat circular has no track"
                    assert profile["specimens"][specimen]["pixels"]["isolated_track_pixels"] == 0
                    counts["track_absent_as_expected"] += 1
                else:
                    assert (not profile["known"] and specimen == "progress-thickness-circular-eight"
                            and role == "active" and result ==
                            {"status": "ambiguous", "reason": "8dp unknown arc is too short to exclude endcaps"}), (
                                name, specimen, role, result,
                            )
                    counts["long_arc_probe_required"] += 1
    assert counts == {"measured": 108, "track_absent_as_expected": 9, "long_arc_probe_required": 3}
    (args.out / "summary.json").write_text(json.dumps(counts, indent=2) + "\n")
    print(json.dumps(counts))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Independently read back the exact q110 native capture package."""
import hashlib
import json
from pathlib import Path

RUN = Path("/private/tmp/surface-md3-recovery/carousel-v01104-r2-prebuild/native-artwork/run-01")
PINS = {
    "source_commit": "469065889f163f31c9b13e47c7c076e94f270ee7",
    "source_tree": "b52e72c31dd0641d0a01f13b081bafcffc2000ba",
    "source_parent": "69dc2136f911e49ffbee23f239c3f995a192a19d",
    "source_manifest_sha256": "c92ea06553c0494e9a248078920e8e67c5a481713e0edee3487817b731e025ef",
    "binary_manifest_sha256": "152e805c056054933472930008e44495d175b7fc42bf85a9bec7b61cfe7a53bb",
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    report = json.loads((RUN / "report.json").read_text())
    check(all(report.get(key) == value for key, value in PINS.items()),
          "capture report source or binary pins differ")
    sumfile = RUN / "SHA256SUMS"
    rows = sumfile.read_text().splitlines()
    listed = set()
    for row in rows:
        digest, name = row.split("  ", 1)
        path = RUN / name
        check(path.is_file() and sha(path) == digest, f"run file hash differs: {name}")
        listed.add(name)
    actual = {path.relative_to(RUN).as_posix() for path in RUN.rglob("*")
              if path.is_file() and path != sumfile}
    check(listed == actual, "run checksum inventory differs")
    profiles = {"wide-light-hero-center", "compact-dark-rtl-200-full-screen"}
    check(set(report["runs"]) == {"1", "2"}, "two repeats are not present")
    for repeat, runs in report["runs"].items():
        check(set(runs) == profiles, f"repeat {repeat} profile inventory differs")
        for profile, result in runs.items():
            check(set(result["window_samples"].values()) == {0},
                  f"visible window sample in {repeat}/{profile}")
            states = result["states"]
            for state in states.values():
                if not isinstance(state, dict) or "capture" not in state:
                    continue
                capture = state["capture"]
                transport = capture["transport_pngs"]
                check({entry["sha256"] for entry in transport.values()} == {capture["sha256"]},
                      f"Page, CLI, and MCP image hashes differ in {repeat}/{profile}")
            action = states["action"]["action"]
            check(action == {"stable_id": "carousel-card-0",
                             "name": "山野，第 1 張，共 12 張",
                             "role": "button", "status": "已選取山野"},
                  f"accessible action differs in {repeat}/{profile}")
            probe = states["probe"]["crop_alpha"]
            check(probe["pixels"]["green_top_left"][:3] == [19, 190, 82]
                  and probe["pixels"]["blue_top_right"][:3] == [27, 91, 238]
                  and probe["pixels"]["yellow_bottom_right"][:3] == [250, 205, 41],
                  f"probe quadrant differs in {repeat}/{profile}")
            check(probe["pixels"]["red_alpha_bottom_left"][3] == 255,
                  f"alpha probe is not opaque after raster blending in {repeat}/{profile}")
            if profile == "wide-light-hero-center":
                focus = states["focus"]
                check(all(edge["changed_pixels"] >= 100
                          for edge in focus["edge_deltas"].values()),
                      f"focus perimeter is incomplete in repeat {repeat}")
                check(focus["center_before"] == focus["center_after"],
                      f"focus changed the photo center in repeat {repeat}")
                check(all(pixel["scene"] == pixel["photo"]
                          for pixel in states["probe"]["rounded_corner_parity"].values()),
                      f"rounded mask corner differs in repeat {repeat}")
            else:
                check(probe["crop_confirmed"], f"Full Screen crop is absent in repeat {repeat}")
                check(len(states["probe"]["square_corner_pixels"]) == 3
                      and all(pixel["scene_rgba"] != pixel["photo_rgba"]
                              for pixel in states["probe"]["square_corner_pixels"]),
                      f"Full Screen square corner proof is incomplete in repeat {repeat}")
    print(json.dumps({"status": "pass", "repeats": 2,
                      "profiles": sorted(profiles), "files": len(listed),
                      "run_sha256": sha(sumfile)}, sort_keys=True))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Read the original stock and offscreen Snackbar captures."""

import argparse
import hashlib
import json
from pathlib import Path
import re

from PIL import Image


PROFILES = {"wide-light": [960, 804], "compact-dark-rtl-200": [320, 720]}
TIMES = [0, 60, 900, 20000, 20000, 20016, 20620]
TAGS = ["entry-0", "entry-60", "rest-900", "persistent-20000", "exit-20000",
        "exit-20016", "closed-20620"]


def need(ok, explanation):
    if not ok:
        raise ValueError(explanation)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def known_file(folder, name):
    path = folder / name
    need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(folder),
         f"unsafe or absent capture: {name}")
    return path


def read_png(folder, name, size):
    path = known_file(folder, name)
    with Image.open(path) as sample:
        need(sample.format == "PNG" and list(sample.size) == size, f"unexpected PNG dimensions: {name}")
        image = sample.convert("RGB")
    return image, sha(path)


def stock(folder):
    report = json.loads(known_file(folder, "report.json").read_text())
    need(report["status"] == "PASS" and [case["profile"] for case in report["cases"]] == list(PROFILES),
         "stock profiles differ")
    for case in report["cases"]:
        profile = case["profile"]
        size = PROFILES[profile]
        compact = profile == "compact-dark-rtl-200"
        need(case["viewport"] == size and case["dark"] is compact and case["rtl"] is compact
             and case["text_scale"] == (2 if compact else 1) and case["window_samples"]
             and not any(case["window_samples"]) and not case["window_errors"],
             "stock profile or window observation differs")
        expected = {"long"} if compact else set((
            "action-dismissed", "actionable", "close-dismissed", "escape-dismissed",
            "passive-expired", "passive-visible"))
        need(set(case["captures"]) == expected, "stock screenshot inventory differs")
        for caption, record in case["captures"].items():
            frame = json.loads(known_file(folder, f'{profile}/{record["frame"]}').read_text())
            need(frame["interaction"]["focused"] == record["focused"], "recorded stock focus differs")
            shot = record["shot"]
            transports = shot["transport_pngs"]
            need(set(transports) == {"Page.screenshot", "CLI", "MCP"} and shot["scale"] == 1,
                 "stock transports differ")
            for transport, saved in transports.items():
                _, digest = read_png(folder, f'{profile}/{saved["name"]}', size)
                need(saved["sha256"] == digest == shot["sha256"], f"stock PNG parity differs: {caption}/{transport}")
    return {"screenshots": sum(len(case["captures"]) for case in report["cases"]),
            "zero_window_samples": sum(len(case["window_samples"]) for case in report["cases"]),
            "source": report["pins"]}


def motion(folder, guard_path, expected_binary):
    guard = json.loads(guard_path.read_text())
    need(re.fullmatch(r"[0-9a-f]{64}", expected_binary)
         and guard["binary_sha256"] == guard["binary_sha256_after"] == expected_binary
         and guard["status"] == 0 and guard["samples"] and not any(guard["samples"])
         and not guard["visible_owned_windows"] and not guard["remaining_observed_processes"]
         and not guard["errors"], "offscreen binary or window observation differs")
    report = json.loads(known_file(folder, "report.json").read_text())
    need("backend: Metal" in report["adapter"], "offscreen report is not from Metal")
    profiles = [("wide-normal", False, False), ("wide-reduced", False, True),
                ("compact-normal", True, False), ("compact-reduced", True, True)]
    frames = report["frames"]
    need([frame["label"] for frame in frames] == [f"{profile}-{tag}" for profile, _, _ in profiles for tag in TAGS],
         "offscreen frame order differs")
    results = {}
    hashes = {}
    for profile, compact, reduced in profiles:
        size = PROFILES["compact-dark-rtl-200" if compact else "wide-light"]
        owner = "snackbar-show-long" if compact else "snackbar-show-undo"
        rows = [row for row in frames if row["label"].startswith(profile + "-")]
        need([row["time_ms"] for row in rows] == TIMES and all(
            row["size"] == size and row["reduced"] is reduced and row["focused"] == owner
            and row["png"] == row["label"] + ".png" for row in rows), "offscreen clock, owner or viewport differs")
        need([row["ax"] for row in rows] == [[True] * 3] * 4 + [[False] * 3] * 3,
             "offscreen accessibility retirement differs")
        images = []
        for row in rows:
            image, checksum = read_png(folder, row["png"], size)
            images.append(image)
            hashes[row["png"]] = checksum
        panels = [row["panel"] for row in rows]
        base = panels[2]
        need(base == panels[3] and panels[-1] is None, "offscreen lifetime or resting geometry differs")
        x, y = base[:2]
        color = images[2].getpixel((int(x + 8), int(y + 8)))
        need(images[3].getpixel((int(x + 8), int(y + 8))) == color
             and images[-1].getpixel((int(x + 8), int(y + 8))) != color,
             "the original panels do not show the long-lived view followed by removal")
        if reduced:
            need(panels[:4] == [base] * 4 and panels[4:] == [None] * 3
                 and images[4].getpixel((int(x + 8), int(y + 8))) != color,
                 "Reduce Motion did not snap in the original frames")
            offset = 0
        else:
            need(panels[0][1] > panels[1][1] > y and panels[4] == base
                 and panels[5][:1] == base[:1] and panels[5][2:] == base[2:] and panels[5][1] > y + 8,
                 "normal entry or exit trajectory differs")
            exit_y = panels[5][1]
            need(images[4].getpixel((int(x + 8), int(y + 8))) == color
                 and images[5].getpixel((int(x + 8), int(exit_y + 8))) == color
                 and images[5].getpixel((int(x + 8), int(y + 8))) != color,
                 "original Metal frames do not show painted retirement and downward motion")
            offset = exit_y - y
        results[profile] = {"fill": color, "exit_motion_dp_at_16_ms": offset}
    need(results["wide-normal"]["fill"] == results["wide-reduced"]["fill"]
         and results["compact-normal"]["fill"] == results["compact-reduced"]["fill"]
         and results["wide-normal"]["fill"] != results["compact-normal"]["fill"],
         "offscreen inverse theme samples differ")
    return {"profiles": results, "png_sha256": hashes, "zero_window_samples": len(guard["samples"])}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("stock", "motion", "guard"):
        parser.add_argument("--" + key, required=True, type=Path)
    parser.add_argument("--binary-sha256", required=True)
    args = parser.parse_args()
    result = {
        "status": "PASS", "stock": stock(args.stock.resolve(strict=True)),
        "motion": motion(args.motion.resolve(strict=True), args.guard.resolve(strict=True), args.binary_sha256),
        "scope": "Saved PNG pixels, original byte parity and recorded focus/geometry; no speech or physical input proof.",
    }
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()

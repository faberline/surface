#!/usr/bin/env python3
"""Independently verify the q111 R2 headless native evidence package."""
import hashlib
import json
import sys
from pathlib import Path

RUN = Path(sys.argv[2]).resolve(strict=True)
config = json.loads(Path(sys.argv[1]).read_text())
PINS = {key: config[key] for key in (
    "source_commit", "source_tree", "source_parent", "source_manifest_sha256",
    "binary_manifest_sha256",
)}
FILLED = "card-artwork-filled"
ELEVATED = "card-artwork-elevated"
OUTLINED = "card-artwork-outlined"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def main():
    report = json.loads((RUN / "report.json").read_text())
    check(all(report.get(key) == value for key, value in PINS.items()),
          "report source/build pins differ")
    sumfile = RUN / "SHA256SUMS"
    listed = set()
    for row in sumfile.read_text().splitlines():
        expected, relative = row.split("  ", 1)
        path = RUN / relative
        check(path.is_file() and sha(path) == expected, f"file checksum differs: {relative}")
        listed.add(relative)
    actual = {path.relative_to(RUN).as_posix() for path in RUN.rglob("*")
              if path.is_file() and path != sumfile}
    check(listed == actual, "checksum inventory differs from run files")
    check(set(report["runs"]) == {"1", "2"}, "two capture repeats are missing")
    profiles = {"wide-light-ltr", "compact-dark-rtl-200"}
    for repeat, profile_runs in report["runs"].items():
        check(set(profile_runs) == profiles, f"profile inventory differs in repeat {repeat}")
        for profile, result in profile_runs.items():
            check(set(result["window_samples"].values()) == {0},
                  f"a visible window was found in {repeat}/{profile}")
            states = result["states"]
            for state in states.values():
                capture = state["capture"]
                transport = capture["transport_pngs"]
                check(set(item["sha256"] for item in transport.values())
                      == {capture["sha256"]},
                      f"Page/CLI/MCP PNG mismatch in {repeat}/{profile}")
            initial = states["initial"]
            filled = states["filled_action"]
            elevated_rest = states["elevated_rest"]
            elevated_action = states["elevated_action"]
            outlined_rest = states["outlined_rest"]
            outlined_off = states["outlined_toggle_off"]
            check(initial["geometry"][OUTLINED]["checked"] is True,
                  f"Outlined initial selection differs in {repeat}/{profile}")
            check(outlined_off["geometry"][OUTLINED]["checked"] is False,
                  f"Outlined toggle state differs in {repeat}/{profile}")
            check(elevated_rest["geometry"][ELEVATED]["description"] == "紐西蘭上空 · NASA"
                  and elevated_action["geometry"][ELEVATED]["description"] == "已開啟紐西蘭影像",
                  f"Elevated action state differs in {repeat}/{profile}")
            check(outlined_rest["geometry"][OUTLINED]["description"] == "已選取 · 藍色彈珠"
                  and outlined_off["geometry"][OUTLINED]["description"] == "藍色彈珠 · NASA",
                  f"Outlined description state differs in {repeat}/{profile}")
            for name, state in states.items():
                for card, pixels in state["pixel_readback"].items():
                    check(pixels["card_corner_rgba"] == pixels["page_background_rgba"]
                          and pixels["outside_clip_rgba"] == pixels["page_background_rgba"],
                          f"rounded corner or outside clip differs: {repeat}/{profile}/{name}/{card}")
                    if card == FILLED:
                        check(pixels["probe"]["yellow"][:3] == [250, 205, 41]
                              and pixels["probe"]["rounded_source"][:3] == [255, 167, 16],
                              f"Filled probe paint differs: {repeat}/{profile}/{name}")
            pairs = ((initial, filled, FILLED), (elevated_rest, elevated_action, ELEVATED),
                     (outlined_rest, outlined_off, OUTLINED))
            for before, after, card in pairs:
                a = before["pixel_readback"][card]["media_center_rgba"]
                b = after["pixel_readback"][card]["media_center_rgba"]
                check(a == b, f"card media changed across its action in {repeat}/{profile}/{card}")
            check(outlined_rest["geometry"][OUTLINED]["media"]["bounds"]["y"]
                  - outlined_rest["geometry"][OUTLINED]["card"]["bounds"]["y"] == 32.,
                  f"Outlined selected media offset differs in {repeat}/{profile}")
            check(outlined_rest["geometry"][OUTLINED]["visible_fraction"] == 1.,
                  f"Outlined card was not fully revealed in {repeat}/{profile}")
    print(json.dumps({"status": "pass", "repeats": 2, "profiles": sorted(profiles),
                      "files": len(listed), "run_sha256": sha(sumfile)}, sort_keys=True))


if __name__ == "__main__":
    main()

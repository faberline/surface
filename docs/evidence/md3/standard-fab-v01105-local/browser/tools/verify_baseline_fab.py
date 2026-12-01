#!/usr/bin/env python3
"""Read Baseline FAB shadow pixels and Chrome accessibility evidence."""
import argparse
import json
import math
from pathlib import Path

from PIL import Image

STATES = ("rest", "hover", "press", "focus", "disabled")
PROFILES = {"wide": ("wide-light", 1100), "compact": ("compact-dark-rtl", 320)}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def ax_property(ax, key):
    return next((item["value"]["value"] for item in ax["properties"] if item["name"] == key), None)


def read_ax(profile):
    result = profile["accessibility"]
    for key, name in (("enabled", "Add baseline"), ("disabled", "Add disabled baseline")):
        node = result[key]
        require(not node["ignored"] and node["role"]["value"] == "button" and node["name"]["value"] == name,
                f"unexpected Chrome accessibility node: {key}")
        require((ax_property(node, "disabled") is True) == (key == "disabled"),
                f"incorrect Chrome disabled state: {key}")
        require((ax_property(node, "focused") is True) == (key == "enabled"),
                f"incorrect Chrome focus state: {key}")
    return True


def shadow_score(directory, variant, state, receipt, viewport, dpr):
    name = f"material-baseline-fab-{variant}-{state}.png"
    require(receipt["png"] == name, f"unexpected PNG name: {name}")
    x, y, width, height = receipt["bounds"]
    require(abs(width - 56) < 0.75 and abs(height - 56) < 0.75, f"hit target changed: {name}")
    cx, cy, _, _ = receipt["canvas"]
    points = [[x + width / 2, y + height + offset] for offset in range(7, 17)]
    blank = [x + width / 2, y + height + 20]
    require([sample["point"] for sample in receipt["samples"]] == points
            and receipt["background_point"] == blank, f"outside-face sample positions differ: {name}")
    with Image.open(directory / name) as screenshot:
        require(screenshot.format == "PNG", f"expected original PNG: {name}")
        scale = screenshot.width / viewport[0]
        require(abs(scale - dpr) < 0.001, f"device scale disagrees with original PNG: {name}")
        image = screenshot.convert("RGB")

        def sample(point):
            px = math.floor((cx + point[0]) * scale)
            py = math.floor((cy + point[1]) * scale)
            require(0 <= px < image.width and 0 <= py < image.height, f"sample outside PNG: {name}")
            return list(image.getpixel((px, py)))

        rgb = [sample(point) for point in points]
        background = sample(blank)
    require(rgb == [sample["rgb"] for sample in receipt["samples"]] and background == receipt["background"],
            f"original PNG pixels differ from browser report: {name}")
    score = sum(abs(channel - base) for pixel in rgb for channel, base in zip(pixel, background))
    require(score == receipt["score"], f"outside-face shadow score differs: {name}")
    return score


def read_focus_outline(directory, profile):
    colors = {}
    for state in ("rest", "focus"):
        capture = profile[state]
        probe = capture["focus_probe"]
        x, y, width, _ = capture["bounds"]
        cx, cy, _, _ = capture["canvas"]
        scale = profile["device_scale"]
        require(probe["stroke_point"] == [x + width / 2, y - 4]
                and probe["gap_point"] == [x + width / 2, y - 1],
                f"focus sample lies outside the expected contour: {state}")
        with Image.open(directory / capture["png"]) as screenshot:
            image = screenshot.convert("RGB")
            points = {}
            for key in ("gap", "stroke"):
                px, py = probe[f"{key}_point"]
                position = (math.floor((cx + px) * scale), math.floor((cy + py) * scale))
                require(0 <= position[0] < image.width and 0 <= position[1] < image.height,
                        f"focus sample lies outside original PNG: {state}/{key}")
                points[key] = list(image.getpixel(position))
                require(points[key] == probe[f"{key}_rgb"], f"original focus pixels differ: {state}/{key}")
        colors[state] = points
    expected = profile["focus"]["focus_probe"]["theme_primary"]
    require(expected == profile["rest"]["focus_probe"]["theme_primary"], "primary role changed")

    def difference(a, b):
        return sum(abs(x - y) for x, y in zip(a, b))

    require(difference(colors["focus"]["stroke"], expected) <= 16, "focused stroke is not primary")
    require(difference(colors["focus"]["stroke"], colors["rest"]["stroke"]) >= 40,
            "focus does not visibly change the exterior stroke")
    require(difference(colors["focus"]["gap"], colors["rest"]["gap"]) <= 8, "focus fills the 2 dp gap")
    return colors["focus"]["stroke"]


def verify(directory):
    directory = Path(directory).resolve(strict=True)
    filename = directory / "browser-material-baseline-fab.json"
    report = json.loads(filename.read_text())
    require(report["browser"].startswith(("Chrome/", "HeadlessChrome/")), "Chrome receipt missing")
    summaries = {}
    for key, (variant, width) in PROFILES.items():
        profile = report[key]
        viewport = profile["viewport"]
        dpr = profile["device_scale"]
        require(profile["variant"] == variant and viewport[0] == width and dpr == 2,
                f"unexpected Browser viewport: {variant}")
        require(read_ax(profile), f"Chrome accessibility evidence differs: {variant}")
        require(profile["actions"] == (2 if key == "wide" else 4), f"unexpected action count: {variant}")
        require(all(profile[state]["bounds"] == profile["rest"]["bounds"] for state in STATES[:-1]),
                f"enabled bounds changed across states: {variant}")
        scores = {state: shadow_score(directory, variant, state, profile[state], viewport, dpr)
                  for state in STATES}
        rest = scores["rest"]
        require(scores["hover"] > rest > 0 and scores["disabled"] == 0,
                f"rest, hover, or disabled shadow differs: {variant}")
        for state in ("press", "focus"):
            require(abs(scores[state] - rest) <= max(rest // 20, 4), f"{state} shadow differs: {variant}")
        summaries[variant] = {"scores": scores, "actions": profile["actions"],
                              "chrome_ax": True, "pngs": len(scores),
                              "exterior_focus_rgb": read_focus_outline(directory, profile)}
    return {"status": "PASS", "browser": report["browser"], "profiles": summaries}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    args = parser.parse_args()
    print(json.dumps(verify(args.artifacts), indent=2))

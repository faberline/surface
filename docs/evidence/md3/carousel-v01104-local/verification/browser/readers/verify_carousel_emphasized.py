#!/usr/bin/env python3
"""Read the captured Carousel settle samples and original browser frames."""
from argparse import ArgumentParser
from json import load, dumps
from math import floor, isfinite
from pathlib import Path

from PIL import Image


SAMPLES = (30, 50, 90, 150)
SEGMENTS = (
    ((0, 0), (0.05, 0), (0.133333, 0.06), (0.166666, 0.4)),
    ((0.166666, 0.4), (0.208333, 0.82), (0.25, 1), (1, 1)),
)
PROFILES = ("wide-light-ltr", "compact-dark-rtl")


def interpolate(values, position):
    while len(values) > 1:
        values = [a * (1 - position) + b * position for a, b in zip(values, values[1:])]
    return values[0]


def progress(time):
    x, y = zip(*SEGMENTS[time > 0.166666])
    left, right = 0.0, 1.0
    for _ in range(52):
        mid = (left + right) / 2
        if interpolate(x, mid) < time:
            left = mid
        else:
            right = mid
    return interpolate(y, (left + right) / 2)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read_frame(directory, name, profile):
    image = directory / f"material-carousel-emphasized-{profile}-{name}.png"
    with Image.open(image) as frame:
        require(frame.format == "PNG", f"{image.name} must be PNG")
        return frame.convert("RGB")


def verify(directory):
    with (directory / "browser-material-carousel-emphasized.json").open() as file:
        report = load(file)
    require(report["browser"].startswith(("Chrome/", "HeadlessChrome/")), "Chrome receipt")
    require([item["profile"] for item in report["profiles"]] == list(PROFILES), "profile order")
    result = {}
    for item in report["profiles"]:
        profile = item["profile"]
        start, finish = item["anchors"]
        require(all(map(isfinite, (start, finish))) and finish - start > 20, f"{profile} distinct snaps")
        require(item["focus"] == "carousel-hero-next", f"{profile} keyboard focus identity")
        require(abs(item["reduced_snap"] - finish) < .01, f"{profile} reduced final snap")
        require(tuple(row["ms"] for row in item["frames"]) == SAMPLES, f"{profile} samples")
        for row in item["frames"]:
            expect = start + (finish - start) * progress(row["ms"] / 300)
            require(abs(row["offset"] - expect) <= 0.6, f"{profile} offset at {row['ms']} ms")

        pictures = {name: read_frame(directory, name, profile)
                    for name in ("start", "moving", "end", "reduced")}
        sizes = {image.size for image in pictures.values()}
        require(len(sizes) == 1, f"{profile} image dimensions are stable")
        require(pictures["start"].width == (640 if profile.startswith("compact") else 1920),
                f"{profile} actual browser width")
        cx, cy, _, _ = item["canvas"]
        scale = item["dpr"]
        require(scale == 2, f"{profile} physical scale")
        y = floor((cy + item["sample_y"]) * scale)
        points = [(floor((cx + x) * scale), y) for x in item["sample_x"]]
        require(len(points) == 5 and all(0 <= x < pictures["start"].width and
                0 <= y < pictures["start"].height for x, y in points), f"{profile} raster probes")
        wanted = [[list(pictures[name].getpixel(point)) for name in ("start", "moving")] for point in points]
        require(wanted == item["paint"], f"{profile} original PNG pixels")
        changed = sum(sum(abs(x - y) for x, y in zip(a, b)) > 20 for a, b in wanted)
        require(changed > 0, f"{profile} intermediate frame pixels")
        result[profile] = {"samples": len(SAMPLES), "changed_probes": changed,
                           "pngs": len(pictures), "width": pictures["start"].width}
    return {"status": "PASS", "browser": report["browser"], "profiles": result}


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    args = parser.parse_args()
    print(dumps(verify(args.artifacts.resolve(strict=True)), indent=2))


if __name__ == "__main__":
    main()

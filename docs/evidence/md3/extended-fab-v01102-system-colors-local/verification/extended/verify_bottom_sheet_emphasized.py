"""Check the original Bottom Sheet trajectory and WebGPU screenshots."""

from hashlib import sha256
from math import ceil, floor, isclose
from pathlib import Path

from PIL import Image

from evidence_common import data, require


STEPS = ["M447", "M448"]
PREFIX = "material-bottom-sheet-emphasized"
PROFILES = {
    "wide": ("expand", [0, 44, 960, 760], 400, 206, 624),
    "compact": ("dismiss", [0, 44, 320, 600], 350, 246, 0),
}
SAMPLES = [("ten-percent", 0.1), ("join", 0.166666), ("thirty-percent", 0.3)]


def ordinate(x):
    # MDC Android 1.14.0, motion/res/values/tokens.xml, stable 66c334b7946d.
    left = ((0, 0), (0.05, 0), (0.133333, 0.06), (0.166666, 0.4))
    right = ((0.166666, 0.4), (0.208333, 0.82), (0.25, 1), (1, 1))
    segment = left if x < 0.166666 else right

    def curve(t, axis):
        u = 1 - t
        p0, p1, p2, p3 = [point[axis] for point in segment]
        return p0 * u**3 + 3 * p1 * u**2 * t + 3 * p2 * u * t**2 + p3 * t**3

    low, high = 0., 1.
    for _ in range(52):
        middle = (low + high) / 2
        if curve(middle, 0) < x:
            low = middle
        else:
            high = middle
    return curve((low + high) / 2, 1)


def open_original(path, canvas):
    with Image.open(path) as source:
        require(source.format == "PNG", f"not an original PNG: {path.name}")
        require(source.size == (2 * canvas[2], 2 * (canvas[1] + canvas[3])),
                f"Chrome screenshot dimensions differ: {path.name}")
        return source.convert("RGB")


def region_matches(image, canvas, patch, target):
    x, y, width, height = patch
    cx, cy, _, _ = canvas
    left, top = ceil((cx + x + 2) * 2), ceil((cy + y + 2) * 2)
    right, bottom = floor((cx + x + width - 2) * 2), floor((cy + y + height - 2) * 2)
    require(0 <= left < right <= image.width and 0 <= top < bottom <= image.height,
            "paint patch lies outside the original PNG")
    return sum(max(abs(ch - ref) for ch, ref in zip(pixel, target, strict=True)) <= 4
               for pixel in image.crop((left, top, right, bottom)).getdata())


def read_frames(root, report, profile):
    direction, canvas, duration, first, last = PROFILES[profile]
    frames = report[profile]["frames"]
    require(len(frames) == len(SAMPLES), f"{profile} frame count differs")
    hashes = {}
    measurements = []
    for frame, (sample, progress) in zip(frames, SAMPLES, strict=True):
        require(frame["sample"] == sample and frame["progress"] == progress and frame["canvas"] == canvas,
                f"{profile} sample identity or viewport differs")
        expected = first + (last - first) * ordinate(progress)
        require(isclose(frame["elapsed_ms"], progress * duration, abs_tol=0.0001)
                and isclose(frame["expected_height"], expected, abs_tol=0.001)
                and isclose(frame["actual_height"], expected, abs_tol=0.08),
                f"{profile} {sample} differs from the exact source curve")
        x, y, width, height = frame["panel"]
        require(x >= 0 and y >= 0 and x + width <= canvas[2] + .75
                and isclose(y + height, canvas[3], abs_tol=.75)
                and isclose(height, expected, abs_tol=.75), "panel lacks a fixed, measured bottom anchor")
        require(frame["patch"] == [x + 12, y + 16, 18, 16]
                and len(frame["background"]) == 4 and frame["background"][3] == 255,
                "paint patch or opaque panel color differs")
        require((max(frame["background"][:3]) < 90) == (profile == "compact"),
                "the applied panel theme differs")
        name = f"{PREFIX}-{direction}-{sample}.png"
        require(frame["image"] == name, "original screenshot name differs")
        path = root / name
        count = region_matches(open_original(path, canvas), canvas, frame["patch"], frame["background"][:3])
        require(count == frame["matching_pixels"] and count >= 48, "original panel pixels differ from the receipt")
        hashes[name] = sha256(path.read_bytes()).hexdigest()
        measurements.append({"elapsed_ms": frame["elapsed_ms"], "height": frame["actual_height"],
                             "original_panel_color_pixels": count})
    return {"frames": measurements, "png_sha256": hashes}


def verify(directory):
    root = Path(directory).resolve(strict=True)
    report = data(root / "browser-material-bottom-sheet-emphasized.json")
    require(report["steps"] == STEPS and report["browser"].startswith(("Chrome/", "HeadlessChrome/")),
            "missing browser identity or actual steps")
    expanded = report["wide"]["expanded"]
    compact = report["compact"]
    require(expanded["state"] == "expanded" and expanded["visible_height"] == 624
            and expanded["settling"] is False, "wide expansion endpoint differs")
    require(compact["dismissed"]["state"] == "closed" and compact["dismissed"]["visible_height"] == 0
            and compact["return_focus"] == "bottom-sheet-demo-open" and compact["frozen_at_ms"] == 350,
            "modal dismissal does not return focus at the exact endpoint")
    for key, status, height in (("reduced_open", "peek", 246), ("reduced_closed", "closed", 0)):
        state = compact[key]
        require(state["reduced_motion"] is True and state["settling"] is False
                and state["state"] == status and state["visible_height"] == height,
                f"{key} does not jump to the target under Reduce Motion")
    reduced = root / f"{PREFIX}-reduced-open.png"
    open_original(reduced, PROFILES["compact"][1])
    return {"status": "PASS", "browser": report["browser"], "steps": STEPS,
            "wide": read_frames(root, report, "wide"), "compact": read_frames(root, report, "compact"),
            "reduced_png_sha256": sha256(reduced.read_bytes()).hexdigest()}


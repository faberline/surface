"""Independently read the original Carousel artwork PNG captures."""

from hashlib import sha256
from math import floor, isfinite
from pathlib import Path

from PIL import Image

from evidence_common import data, require
from verify_pixels import verify as verify_tab_palette


PROFILES = {
    "artwork-wide": {"width": 960, "height": 804, "interaction": True, "full_screen": False,
                     "palette_profile": "wide-light", "rtl": False, "selected_after": 1,
                     "variant_after": "hero-center"},
    "artwork-compact": {"width": 320, "height": 724, "interaction": False, "full_screen": True,
                        "palette_profile": "compact-dark-rtl-200", "rtl": True, "selected_after": 0,
                        "variant_after": "full-screen"},
}


def bounds(value, label):
    require(isinstance(value, list) and len(value) == 4
            and all(type(part) in (int, float) and isfinite(part) for part in value),
            f"invalid {label} bounds")
    require(value[2] > 0 and value[3] > 0, f"empty {label} bounds")
    return value


def distance(a, b):
    return sum((int(x) - int(y)) ** 2 for x, y in zip(a, b, strict=True)) ** 0.5


def verify(paths):
    directory = Path(paths).resolve(strict=True)
    report = data(directory / "browser-material-carousel-artwork.json")
    require(report["browser"].startswith(("Chrome/", "HeadlessChrome/")), "missing Chrome version")
    require(report["steps"] == ["M437", "M438"], "Carousel artwork step order differs")
    require([profile["profile"] for profile in report["profiles"]] == list(PROFILES),
            "unexpected Carousel artwork profiles")
    palette = verify_tab_palette(directory)
    require(palette["status"] == "PASS" and palette["browser"] == report["browser"],
            "Gallery palette evidence differs from the artwork run")
    results = {}
    digests = {}
    images = {}

    def original(profile_name, record, label):
        require(isinstance(record, dict), f"missing {label} raster record")
        filename = record.get("png")
        require(isinstance(filename, str) and Path(filename).name == filename and filename.endswith(".png"),
                f"unsafe {label} PNG name")
        path = directory / filename
        with Image.open(path) as source:
            require(source.format == "PNG", f"{filename} is not PNG")
            image = source.convert("RGB")
        profile = PROFILES[profile_name]
        require(image.size == (profile["width"] * 2, profile["height"] * 2),
                f"{filename} pixel dimensions differ from viewport at DPR 2")
        canvas = record.get("canvas")
        require(canvas == [0, 44, profile["width"], profile["height"] - 44],
                f"{label} canvas bounds differ from the Gallery viewport")
        samples = record.get("samples")
        require(isinstance(samples, list) and samples, f"{label} has no reported samples")
        actual = []
        for sample in samples:
            point = sample.get("point")
            rgb = sample.get("rgb")
            require(isinstance(point, list) and len(point) == 2
                    and all(type(part) in (int, float) and isfinite(part) for part in point),
                    f"{label} sample point invalid")
            require(isinstance(rgb, list) and len(rgb) == 3
                    and all(type(channel) is int and 0 <= channel <= 255 for channel in rgb),
                    f"{label} sample RGB invalid")
            px, py = floor((canvas[0] + point[0]) * 2), floor((canvas[1] + point[1]) * 2)
            require(0 <= px < image.width and 0 <= py < image.height, f"{label} point outside original PNG")
            pixel = list(image.getpixel((px, py)))
            require(pixel == rgb, f"{filename} pixel differs from browser report at {point}")
            actual.append(pixel)
        digests[filename] = sha256(path.read_bytes()).hexdigest()
        images[filename] = image
        return actual

    def changed(a, b):
        require(len(a) == len(b), "paired raster samples differ in count")
        return sum(left != right for left, right in zip(a, b, strict=True))

    for item in report["profiles"]:
        name = item["profile"]
        spec = PROFILES[name]
        require(item["dpr"] == 2 and item["state"]["active"] == spec["selected_after"]
                and item["state"]["variant"] == spec["variant_after"]
                and item["state"]["rtl"] is spec["rtl"],
                f"{name} DPR, final selected card, layout or direction differs")
        require(item["ax_name"] == "海灣，第 2 張，共 6 張", f"{name} accessible name differs")

        rounded = item["rounded"]
        card = bounds(rounded["bounds"], f"{name} rounded card")
        track = bounds(rounded["track"], f"{name} track")
        require(card[0] >= track[0] - 0.75 and card[0] + card[2] <= track[0] + track[2] + 0.75,
                f"{name} rounded card exceeds track")
        pixels = original(name, rounded, f"{name} rounded card")
        require(len(pixels) == 4 and distance(pixels[0], pixels[1]) <= 12,
                f"{name} rounded corner does not reveal background")
        require(distance(pixels[0], pixels[2]) >= 18 or distance(pixels[0], pixels[3]) >= 18,
                f"{name} interior does not show distinct artwork")

        before = item["focus_before"]
        after = item["focus_after"]
        before_bounds = bounds(before["bounds"], f"{name} pre-focus")
        after_bounds = bounds(after["bounds"], f"{name} focused")
        require(before_bounds == after_bounds, f"{name} focus changes card geometry")
        focus_before = original(name, before, f"{name} pre-focus")
        focus_after = original(name, after, f"{name} focused")
        focus_changes = changed(focus_before, focus_after)
        require(focus_changes >= 3, f"{name} focus does not alter exterior/face raster samples")
        primary = palette["profiles"][spec["palette_profile"]]["changes"]["selection"]["colors"]["normal"]
        require(any(pixel == primary for pixel in focus_after),
                f"{name} focus does not paint opaque theme-primary ink")

        interaction = item["interaction"]
        if spec["interaction"]:
            require(set(interaction) == {"rest", "hover", "press", "actions_before", "actions_after"},
                    "wide pointer states missing")
            rest = original(name, interaction["rest"], "wide rest")
            hover = original(name, interaction["hover"], "wide hover")
            press = original(name, interaction["press"], "wide press")
            require(interaction["rest"]["bounds"] == interaction["hover"]["bounds"]
                    == interaction["press"]["bounds"], "wide pointer state changes artwork geometry")
            state_changes = [changed(rest, hover), changed(hover, press)]
            require(min(state_changes) >= 3 and interaction["actions_after"] == interaction["actions_before"] + 1,
                    "wide hover/press raster or card action differs")
        else:
            require(interaction is None, "compact profile unexpectedly reports pointer interaction")
            state_changes = []

        full = item["full_screen"]
        if spec["full_screen"]:
            rect = bounds(full["bounds"], "compact full-screen card")
            full_track = bounds(full["track"], "compact full-screen track")
            require(abs(rect[0] - full_track[0]) <= 0.75 and abs(rect[2] - full_track[2]) <= 0.75,
                    "full-screen artwork does not fill track width")
            values = original(name, full, "compact full-screen")
            require(len(values) == 4 and distance(values[0], values[1]) <= 12
                    and distance(values[0], values[2]) <= 12
                    and distance(values[0], values[3]) >= 16,
                    "full-screen square raster corner or exterior differs")
        else:
            require(full is None, "wide profile unexpectedly reports full-screen state")

        results[name] = {"rounded_bounds": card, "track_bounds": track,
                         "focus_changed_samples": focus_changes,
            "focus_primary": primary,
                         "interaction_changed_samples": state_changes,
                         "rounding_samples": pixels,
                         "screenshots": {filename: digests[filename] for filename in digests
                                         if filename.startswith(f"material-carousel-{name}-")}}
    return {"status": "PASS", "browser": report["browser"], "steps": report["steps"],
            "profiles": results, "png_sha256": digests}

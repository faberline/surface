"""Independently read q107 Extended FAB ripple report and original PNGs."""
import math
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require


REPORT = "browser-material-extended-fab-ripple.json"
BASE_REPORT = "browser-material-extended-fab.json"
PREFIX = "material-extended-fab-ripple-compact-dark-rtl-200-"
PHASES = (
    "baseline",
    "early",
    "held",
    "cancelled",
    "reduced-baseline",
    "reduced-pressed",
)


def vector(value, count, label):
    require(
        isinstance(value, list)
        and len(value) == count
        and all(type(item) in (int, float) and math.isfinite(item) for item in value),
        f"invalid {label}",
    )
    return value


def rgb(value, label):
    require(
        isinstance(value, list)
        and len(value) == 3
        and all(type(item) is int and 0 <= item <= 255 for item in value),
        f"invalid {label} RGB",
    )
    return value


def delta(first, second):
    return sum(abs(a - b) for a, b in zip(first, second, strict=True))


def blend(under, over, opacity):
    return [
        round(under[index] * (1.0 - opacity) + over[index] * opacity)
        for index in range(3)
    ]


def dark_primary_palette(artifacts, browser):
    path = Path(artifacts) / BASE_REPORT
    report = data(path)
    require(report.get("browser") == browser and report.get("errors") == [],
            "Extended FAB base report identity or errors differ")
    rows = report.get("appearance", {}).get("palettes")
    require(isinstance(rows, list), "Extended FAB palette samples are missing")
    matches = [
        row for row in rows
        if row.get("palette") == "tonal-primary" and row.get("dark") is True
    ]
    require(len(matches) == 1, "dark Tonal Primary palette sample is not unique")
    return rgb(matches[0].get("fill"), "dark face fill"), rgb(matches[0].get("ink"), "dark face ink")


def read_samples(path, canvas, scale, points):
    with Image.open(path) as source:
        require(source.format == "PNG", f"not an original PNG: {path.name}")
        require(source.width == round(canvas[2] * scale), f"PNG width differs: {path.name}")
        require(source.height >= math.ceil((canvas[1] + canvas[3]) * scale),
                f"PNG does not contain the reported canvas: {path.name}")
        image = source.convert("RGB")
        samples = []
        for x, y in points:
            require(0 <= x < canvas[2] and 0 <= y < canvas[3],
                    f"sample is outside the canvas in {path.name}")
            px = math.floor((canvas[0] + x) * scale)
            py = math.floor((canvas[1] + y) * scale)
            require(0 <= px < image.width and 0 <= py < image.height,
                    f"sample is outside the original PNG: {path.name}")
            samples.append(list(image.getpixel((px, py))))
        return samples, [image.width, image.height]


def verify_extended_fab_ripple(artifacts, browser):
    artifacts = Path(artifacts)
    report_path = artifacts / REPORT
    report = data(report_path)
    required = {
        "browser", "profile", "face", "label", "icon", "canvas", "device_pixel_ratio",
        "probes", "baseline", "early", "held", "cancel_events", "cancelled_probe",
        "reduced_baseline", "reduced_pressed", "reduced_motion",
        "actions_before_and_after_cancel", "images", "errors",
    }
    require(set(report) == required, "Extended FAB ripple report schema differs")
    require(report["browser"] == browser and report["profile"] == "compact-dark-rtl-200",
            "Extended FAB ripple browser/profile identity differs")
    require(report["errors"] == [] and report["reduced_motion"] is True,
            "Extended FAB ripple reports errors or the wrong motion preference")

    canvas = vector(report["canvas"], 4, "canvas")
    require(canvas[2:] == [320.0, 720.0], "Extended FAB ripple viewport differs")
    dpr = report["device_pixel_ratio"]
    require(type(dpr) in (int, float) and math.isfinite(dpr) and 0 < dpr <= 4,
            "invalid device pixel ratio")
    face = vector(report["face"], 4, "face bounds")
    label = vector(report["label"], 4, "label bounds")
    icon = vector(report["icon"], 4, "icon bounds")
    inside = lambda outer, inner: (
        inner[0] >= outer[0] - 0.75
        and inner[1] >= outer[1] - 0.75
        and inner[0] + inner[2] <= outer[0] + outer[2] + 0.75
        and inner[1] + inner[3] <= outer[1] + outer[3] + 0.75
    )
    require(inside([0.0, 0.0, 320.0, 720.0], face)
            and inside(face, label) and inside(face, icon),
            "compact face, label or icon escaped its bounds")

    probes = report["probes"]
    require(set(probes) == {"near", "far", "corner"}, "ripple probe keys differ")
    expected_points = {
        "near": [face[0] + 8.0, face[1] + face[3] / 2.0],
        "far": [face[0] + face[2] - 8.0, face[1] + face[3] / 2.0],
        "corner": [face[0] + 1.0, face[1] + 1.0],
    }
    points = [vector(probes[name], 2, f"{name} probe") for name in ("near", "far", "corner")]
    require(all(abs(actual - expected) < 1e-5
                for point, expected in zip(points, expected_points.values(), strict=True)
                for actual, expected in zip(point, expected, strict=True)),
            "reported ripple sample points differ from the source recipe")

    expected_images = [f"{PREFIX}{phase}.png" for phase in PHASES]
    require(report["images"] == expected_images, "original image list or order differs")
    observed_images = {path.name for path in artifacts.glob(f"{PREFIX}*.png")}
    require(observed_images == set(expected_images), "missing or unexpected original ripple PNGs")

    fill, ink = dark_primary_palette(artifacts, browser)
    captured = {}
    sizes = {}
    for phase, expected in (
        ("baseline", report["baseline"]),
        ("early", report["early"]),
        ("held", report["held"]),
    ):
        values = [rgb(value, f"{phase} sample") for value in expected]
        samples, size = read_samples(artifacts / f"{PREFIX}{phase}.png", canvas, dpr, points)
        require(samples == values, f"{phase} report pixels do not match original PNG")
        captured[phase] = samples
        sizes[phase] = size

    baseline, early, held = (captured[name] for name in ("baseline", "early", "held"))
    require(delta(baseline[0], fill) <= 9 and delta(baseline[1], fill) <= 9,
            "near/far baseline pixels do not match the dark face fill")
    require(delta(early[0], baseline[0]) >= 5 and delta(early[1], baseline[1]) <= 4
            and delta(early[2], baseline[2]) <= 4,
            "early wave does not change only the near probe or escaped its corner")
    require(delta(early[0], ink) < delta(baseline[0], ink),
            "early near pixel did not move toward the pressed ink")
    require(delta(held[1], baseline[1]) >= 5 and delta(held[2], baseline[2]) <= 4
            and delta(held[1], ink) < delta(baseline[1], ink),
            "held wave did not reach the far probe inside the rounded face")

    cancel_events = report["cancel_events"]
    require(cancel_events == [
        {"phase": "pointerdown", "device": "touch"},
        {"phase": "pointercancel", "device": "touch"},
    ], "trusted touch press/cancel sequence differs")
    actions = report["actions_before_and_after_cancel"]
    require(type(actions) is int and actions >= 0, "invalid cancellation action count")
    cancelled = rgb(report["cancelled_probe"], "cancelled probe")
    cancel_image, cancel_size = read_samples(
        artifacts / f"{PREFIX}cancelled.png", canvas, dpr, [points[0]])
    require(cancel_image == [cancelled], "cancelled probe differs from original PNG")
    require(delta(cancelled, baseline[0]) <= 4,
            "cancelled touch did not restore the clear face pixel")
    sizes["cancelled"] = cancel_size

    reduced_baseline = [rgb(value, "reduced baseline pixel") for value in report["reduced_baseline"]]
    reduced_pressed = [rgb(value, "reduced pressed pixel") for value in report["reduced_pressed"]]
    require(len(reduced_baseline) == 2 and len(reduced_pressed) == 2,
            "Reduce Motion needs near and far pixel pairs")
    reduced_points = points[:2]
    baseline_image, baseline_size = read_samples(
        artifacts / f"{PREFIX}reduced-baseline.png", canvas, dpr, reduced_points)
    pressed_image, pressed_size = read_samples(
        artifacts / f"{PREFIX}reduced-pressed.png", canvas, dpr, reduced_points)
    require(baseline_image == reduced_baseline and pressed_image == reduced_pressed,
            "Reduce Motion report pixels do not match the original PNGs")
    require(all(delta(pixel, fill) <= 9 for pixel in baseline_image),
            "Reduce Motion baseline is not clear")
    expected_static = blend(fill, ink, 26.0 / 255.0)
    require(all(delta(pixel, expected_static) <= 10 for pixel in pressed_image)
            and delta(pressed_image[0], pressed_image[1]) <= 4,
            "Reduce Motion did not retain one uniform 10% pressed state")
    sizes["reduced_baseline"] = baseline_size
    sizes["reduced_pressed"] = pressed_size

    return {
        "report_sha256": digest(report_path),
        "palette": {"fill": fill, "ink": ink},
        "canvas": canvas,
        "device_pixel_ratio": dpr,
        "face": face,
        "probes": probes,
        "samples": captured,
        "cancel_events": cancel_events,
        "actions_before_and_after_cancel": actions,
        "reduced_motion_pixels": {"baseline": baseline_image, "pressed": pressed_image},
        "original_png_sha256": {
            phase: digest(artifacts / f"{PREFIX}{phase}.png") for phase in PHASES
        },
        "device_sizes": sizes,
    }

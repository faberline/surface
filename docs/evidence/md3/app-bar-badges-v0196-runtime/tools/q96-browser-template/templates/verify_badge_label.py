"""Independently count the original Badge label and face pixels."""

from math import ceil, floor
from pathlib import Path

from PIL import Image

from evidence_common import data, digest, require

REPORT = "browser-material-badge-short-label.json"
PHASES = {
    "light": ("light", 960, False),
    "compact": ("dark-rtl-200", 320, True),
    "forced": ("forced-rtl-200", 320, True),
    "restored": ("restored-rtl-200", 320, True),
}


def scan(image, rect, scale, color):
    x, y, width, height = rect
    require(width > 0 and height > 0 and len(color) == 3, "empty Badge pixel probe")
    left, top = max(0, ceil(x * scale)), max(0, ceil(y * scale))
    right = min(image.width, floor((x + width) * scale))
    bottom = min(image.height, floor((y + height) * scale))
    require(left < right and top < bottom, "Badge probe is outside the original PNG")
    return sum(sum(abs(p - q) for p, q in zip(pixel, color)) <= 8
               for pixel in image.crop((left, top, right, bottom)).getdata())


def verify_badge_label(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = data(path)
    require(report["browser"] == browser and report["steps"] == ["M407", "M408"]
            and report["errors"] == [] and report["owner_focus_restored"] is True,
            "Badge label receipt or keyboard result differs")
    proofs = {}
    for phase, (suffix, width, rtl) in PHASES.items():
        result = report[phase]
        name = f"material-badge-short-label-{suffix}.png"
        require(result["file"] == name and result["label"] == "本週新訊"
                and result["accessible_name"] == "收件匣，本週新訊與提醒"
                and result["viewport"][0] == width and result["rtl"] is rtl,
                "Badge label, full owner name or viewport differs")
        face = result["face"]
        probe = result["ink_probe"]
        require(probe == [face[0] + face[3] / 2, face[1] + 1,
                          face[2] - face[3], face[3] - 2],
                "Badge ink probe differs from its face")
        original = artifacts / name
        with Image.open(original) as png:
            require(png.format == "PNG" and png.width == width * result["device_pixel_ratio"]
                    and png.height == result["viewport"][1] * result["device_pixel_ratio"],
                    "Badge original type or size differs")
            scale = png.width / width
            image = png.convert("RGB")
            fill = scan(image, face, scale, result["fill"])
            ink = scan(image, probe, scale, result["ink"])
        require(fill == result["fill_pixels"] and fill > 48 and
                ink == result["ink_pixels"] and ink > 12, "Badge original paint differs")
        proofs[phase] = {"sha256": digest(original), "fill_pixels": fill, "ink_pixels": ink}
    forced, compact, restored = report["forced"], report["compact"], report["restored"]
    require(forced["fill"] == report["system_canvas"]["foreground"][:3]
            and forced["ink"] == report["system_canvas"]["background"][:3]
            and (compact["fill"], compact["ink"]) == (restored["fill"], restored["ink"]),
            "system Canvas checks or authored round trip differ")
    return {"report_sha256": digest(path), "frames": proofs}

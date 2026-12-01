#!/usr/bin/env python3
"""Verify original Chrome Extended FAB PNGs and resolved system-role receipts."""
import argparse
import hashlib
import json
from pathlib import Path

from PIL import Image


def distance(first, second):
    return max(abs(a - b) for a, b in zip(first[:3], second[:3], strict=True))


def contrast(first, second):
    def luminance(rgb):
        normalized = [x / 255 for x in rgb[:3]]
        linear = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4
                  for x in normalized]
        return sum(value * weight for value, weight in zip(linear, (0.2126, 0.7152, 0.0722)))

    lo, hi = sorted((luminance(first), luminance(second)))
    return (hi + 0.05) / (lo + 0.05)


def screenshot(files, name, viewport, face, label, edge, focus=None, canvas=None):
    assert Path(name).name == name and name.endswith(".png")
    raw = files / name
    with Image.open(raw) as source:
        assert source.format == "PNG"
        image = source.convert("RGB")
    assert image.size == (viewport[0] * 2, (viewport[1] + 44) * 2), (name, image.size)

    def sample(x, y):
        return image.getpixel((round(x * 2), round((y + 44) * 2)))

    def count_at(x, y, color):
        return sum(distance(sample(x, y + step), color) <= 8 for step in range(-5, 6))

    x, y, width, height = face
    middle = y + height / 2
    assert x >= 8 and width >= 48 and height >= 48
    hits = {}
    if edge:
        hits["edge"] = max(count_at(x + extra, middle, edge) for extra in (0.5, 1, 1.5))
        assert hits["edge"] >= 8, (name, hits, "edge")
    if focus:
        hits["ring"] = max(count_at(x + extra, middle, focus) for extra in (-4.5, -4, -3.5, -3))
        assert hits["ring"] >= 8, (name, hits, "ring")
    if canvas:
        hits["gap_or_exterior"] = count_at(x - 1, middle, canvas)
        assert hits["gap_or_exterior"] >= 8, (name, hits, "gap")

    if label is not None and edge:
        label_x, label_y, label_w, label_h = label
        label_ink = sum(distance(image.getpixel((px, py)), edge) <= 8
                        for px in range(round(label_x * 2), round((label_x + label_w) * 2))
                        for py in range(round((label_y + 44) * 2), round((label_y + label_h + 44) * 2)))
        assert label_ink >= 15, (name, label_ink, "label")
        hits["label"] = label_ink
    return {"sha256": hashlib.sha256(raw.read_bytes()).hexdigest(),
            "size": image.size, "matching_probes": hits}


def check_profile(profile, scheme):
    css = profile["css_witness"]
    assert scheme in css["scheme"].split()
    assert profile["media_scheme"] == scheme
    system = profile["preference"]["system_colors"]
    button, canvas = system["button"], system["canvas"]
    assert [button["background"], button["foreground"]] == [profile["button_face"], profile["button_text"]]
    assert button == css["pairs"]["button"] and canvas == css["pairs"]["canvas"]
    assert contrast(button["background"], button["foreground"]) >= 4.5
    assert contrast(canvas["background"], canvas["foreground"]) >= 3
    coefficients = (2126, 7152, 722)
    background, foreground = (
        sum(channel * coefficient for channel, coefficient in zip(color[:3], coefficients, strict=True))
        for color in (canvas["background"], canvas["foreground"])
    )
    assert background != foreground and (background < foreground) == (scheme == "dark")
    return button, canvas


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("artifacts", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    files = args.artifacts
    report = json.loads((files / "browser-material-extended-fab-forced.json").read_text())
    assert report["passed"] is True and not report["errors"]
    result = report["forced_colors"]
    assert result["restored"] == "normal"
    wide, compact = result["wide"], result["compact"]
    wide_button, wide_canvas = check_profile(wide, "light")
    compact_button, compact_canvas = check_profile(compact, "dark")
    wide_geom, compact_geom = wide["geometry"], compact["geometry"]
    assert wide["canvas_text"] == wide_canvas["foreground"]
    assert wide["focus_ring"]["style"]["border_width"] == 3
    assert compact["focus_style"]["border_width"] == 3 and not compact["focus_after_disabled_activation"]
    assert compact["gray_text"] == compact["css_witness"]["disabled_text"]["rgba"]
    assert any(p["name"] == "disabled" and p["value"]["value"] is True
               for p in compact["accessibility"]["disabled"]["properties"])
    increased = result["increased_contrast"]
    assert increased["preference"]["mode"] == "increased"
    assert increased["ring"]["border_color"] == increased["preference"]["theme"]["on_surface"]
    records = {}
    for name, viewport, face, label, edge, focus, canvas in [
        (wide["capture"], (1100, 880), wide_geom["face"], wide_geom["label"],
         wide_button["foreground"], wide_canvas["foreground"], wide_canvas["background"]),
        (compact["captures"][0], (320, 640), compact_geom["enabled_face"], compact_geom["label"],
         compact_button["foreground"], compact_canvas["foreground"], compact_canvas["background"]),
        (compact["captures"][1], (320, 640), compact_geom["disabled_face"], compact_geom["label"],
         compact["gray_text"], None, compact_canvas["background"]),
        (increased["capture"], (320, 640), compact_geom["enabled_face"], None,
         None, increased["ring"]["border_color"], None),
    ]:
        records[name] = screenshot(files, name, viewport, face, label, edge, focus, canvas)
    proof = {"status": "PASS", "browser": report["browser"], "steps": ["M458", "M459"],
             "media_schemes": {"wide": wide["media_scheme"], "compact": compact["media_scheme"]},
             "screen_captures": records,
             "forced_button_contrast": [contrast(pair["background"], pair["foreground"])
                                        for pair in (wide_button, compact_button)]}
    with args.output.open("x") as stream:
        json.dump(proof, stream, indent=2)
        stream.write("\n")
    print(json.dumps(proof))


if __name__ == "__main__":
    main()

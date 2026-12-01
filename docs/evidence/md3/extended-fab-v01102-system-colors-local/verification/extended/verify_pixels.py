"""Read original Chrome WebGPU Tabs contrast PNGs and linked panel records."""
import hashlib
import json
from math import floor
from pathlib import Path
import sys

from PIL import Image

PROFILES = {"light": ("wide-light", [960, 800]), "dark": ("compact-dark-rtl-200", [320, 960])}


def luminance(rgb):
    def linear(value):
        channel = value / 255
        return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4
    return sum(linear(value) * weight for value, weight in zip(rgb, (0.2126, 0.7152, 0.0722)))


def ratio(ink, surface):
    low, high = sorted((luminance(ink), luminance(surface)))
    return (high + 0.05) / (low + 0.05)


def verify(root):
    report = json.loads((root / "material-tabs-increased-contrast.json").read_text())
    assert report["steps"] == ["M422"] and report["browser"].startswith("Chrome/")
    output = {"status": "PASS", "browser": report["browser"], "profiles": {}}
    for theme, (profile, canvas_size) in PROFILES.items():
        row = report[theme]
        viewport = row["viewport"]
        assert row["profile"] == profile and row["canvas"][2:] == canvas_size
        assert viewport == [row["canvas"][0] + canvas_size[0], row["canvas"][1] + canvas_size[1]]
        assert row["dpr"] == 2
        # Six links cover both named lists. Only selected panels have live content.
        links = row["links_at_increased"]
        assert len(links) == 6 and len({item["target"] for item in links}) == 6
        assert {item["live"] for item in links if not item["hidden"]} == {
            "tabs-demo-overview-panel", "tabs-demo-unread-panel",
        }
        assert all(item["source"] == item["label"] and item["role"] == "tabpanel"
                   and item["matches"] == 1 for item in links)
        assert row["activation"] == {
            "entered": ["tabs-demo-activity", 1],
            "blocked": ["tabs-demo-activity", 1],
            "clicked": ["tabs-demo-overview", 2],
        }
        result = {"captures": {}, "changes": {}}
        for mode in ("normal", "increased"):
            name = f"material-tabs-contrast-{mode}-{profile}.png"
            assert row[f"{mode}_file"] == name
            source = root / name
            with Image.open(source) as picture:
                picture = picture.convert("RGB")
                assert picture.size == tuple(size * 2 for size in viewport)
                result["captures"][mode] = hashlib.sha256(source.read_bytes()).hexdigest()
                for role in ("focus", "selection", "surface"):
                    x, y = row[role]["point"]
                    point = (floor((row["canvas"][0] + x) * 2),
                             floor((row["canvas"][1] + y) * 2))
                    assert list(picture.getpixel(point)) == row[role][mode], (profile, mode, role, point)
        for role in ("focus", "selection"):
            assert row[role]["normal"] != row[role]["increased"], (profile, role)
            ratios = {mode: ratio(row[role][mode], row["surface"][mode])
                      for mode in ("normal", "increased")}
            assert ratios["increased"] > ratios["normal"] and ratios["increased"] >= 3, (profile, role, ratios)
            result["changes"][role] = {"contrast_ratio": ratios,
                                       "colors": {mode: row[role][mode] for mode in ("normal", "increased")}}
        output["profiles"][profile] = result
    return output


if __name__ == "__main__":
    print(json.dumps(verify(Path(sys.argv[1])), ensure_ascii=False, indent=2))


"""Independently read the q111 Card artwork Chromium captures."""

from hashlib import sha256
from math import floor, isfinite
from pathlib import Path

from PIL import Image

from evidence_common import data, require


PROFILES = {
    "wide-light": {"width": 960, "height": 804, "canvas": [0, 44, 960, 760],
                   "rtl": False, "text_scale": 1.0},
    "compact-dark-rtl-200": {"width": 320, "height": 960, "canvas": [0, 44, 320, 960],
                             "rtl": True, "text_scale": 2.0},
}
CARDS = (
    ("card-artwork-filled", "card-artwork-filled-media", "card-artwork-filled-independent-action", "probe"),
    ("card-artwork-elevated", "card-artwork-elevated-media", "card-artwork-elevated",
     "ISS042-E-170757"),
    ("card-artwork-outlined", "card-artwork-outlined-media", "card-artwork-outlined",
     "AS17-148-22727"),
)
PROBE_YELLOW = [250, 205, 41]
CARD_NAMES = {
    "card-artwork-filled": "色彩測試，包含查看操作",
    "card-artwork-elevated": "紐西蘭上空，開啟地球影像",
    "card-artwork-outlined": "藍色彈珠，選取卡片",
}
INDEPENDENT_NAME = "查看色彩"


def rect(value, label):
    require(isinstance(value, list) and len(value) == 4
            and all(type(part) in (int, float) and isfinite(part) for part in value),
            f"invalid {label} bounds")
    require(value[2] > 0 and value[3] > 0, f"empty {label} bounds")
    return value


def rgb(value, label):
    require(isinstance(value, list) and len(value) == 3
            and all(type(channel) is int and 0 <= channel <= 255 for channel in value),
            f"invalid {label} RGB")
    return value


def distance(left, right):
    return sum(abs(a - b) for a, b in zip(left, right, strict=True))


def contains(outer, inner):
    x, y, w, h = outer
    cx, cy, cw, ch = inner
    return (cx >= x - 0.75 and cy >= y - 0.75
            and cx + cw <= x + w + 0.75 and cy + ch <= y + h + 0.75)


def ax_property(node, key, expected):
    properties = node.get("properties")
    require(isinstance(properties, list), "Chrome AX node has no properties")
    return any(item.get("name") == key and item.get("value", {}).get("value") in
               (expected, str(expected).lower()) for item in properties)


def ax_button(node, name, *, pressed=None, focused=None):
    require(isinstance(node, dict) and node.get("ignored") is False
            and node.get("role", {}).get("value") in ("button", "toggleButton")
            and node.get("name", {}).get("value") == name,
            f"Chrome AX button differs: {name}")
    if pressed is not None:
        require(ax_property(node, "pressed", pressed), f"Chrome AX pressed state differs: {name}")
    if focused is not None:
        require(ax_property(node, "focused", focused), f"Chrome AX focus state differs: {name}")


def verify(paths):
    directory = Path(paths).resolve(strict=True)
    report = data(directory / "browser-material-card-artwork.json")
    require(report.get("browser", "").startswith(("Chrome/", "HeadlessChrome/")),
            "missing Chrome version")
    require(report.get("steps") == ["M439", "M440"], "Card artwork step order differs")
    require(report.get("errors") == [], "Card artwork browser errors are present")
    profiles = report.get("profiles")
    require(isinstance(profiles, list)
            and [item.get("profile") for item in profiles] == list(PROFILES),
            "unexpected Card artwork profiles")

    digests = {}
    loaded = {}

    def original(record, label, profile_name):
        require(isinstance(record, dict), f"missing {label} raster record")
        filename = record.get("png")
        require(isinstance(filename, str) and Path(filename).name == filename
                and filename.endswith(".png"), f"unsafe {label} PNG path")
        profile = PROFILES[profile_name]
        require(record.get("canvas") == profile["canvas"], f"{label} canvas geometry differs")
        path = directory / filename
        if filename not in loaded:
            with Image.open(path) as source:
                require(source.format == "PNG", f"{filename} is not PNG")
                image = source.convert("RGB")
            canvas = profile["canvas"]
            expected_size = ((canvas[0] + canvas[2]) * 2, (canvas[1] + canvas[3]) * 2)
            require(image.size == expected_size, f"{filename} pixel size differs from its viewport")
            loaded[filename] = image
            digests[filename] = sha256(path.read_bytes()).hexdigest()
        image = loaded[filename]

        samples = record.get("samples")
        require(isinstance(samples, list) and samples, f"{label} contains no pixel samples")
        pixels = []
        for sample in samples:
            point = sample.get("point")
            reported = rgb(sample.get("rgb"), f"{label} reported pixel")
            require(isinstance(point, list) and len(point) == 2
                    and all(type(part) in (int, float) and isfinite(part) for part in point),
                    f"{label} pixel coordinate is invalid")
            px = floor((profile["canvas"][0] + point[0]) * 2)
            py = floor((profile["canvas"][1] + point[1]) * 2)
            require(0 <= px < image.width and 0 <= py < image.height,
                    f"{label} sample is outside {filename}")
            actual = list(image.getpixel((px, py)))
            require(actual == reported, f"{filename} differs from the report at {point}")
            pixels.append(actual)
        return pixels

    results = {}
    for item in profiles:
        name = item["profile"]
        profile = PROFILES[name]
        require(item.get("dpr") == 2.0, f"{name} is not DPR 2")
        clip = rect(item.get("clip"), f"{name} displayed clip")
        require(contains([0.0, 0.0, profile["width"], profile["height"]], clip),
                f"{name} scroll clip is outside its logical viewport")
        pictures = item.get("pictures")
        require(isinstance(pictures, list) and len(pictures) == len(CARDS),
                f"{name} does not show all three Card variants")
        page_background = None
        card_results = {}
        for picture, (card_id, media_id, action_id, asset) in zip(pictures, CARDS, strict=True):
            require(picture.get("card") == card_id, f"{name} Card order differs")
            before_scroll = rect(picture.get("before_scroll"), f"{name} {card_id} pre-scroll")
            card = rect(picture.get("bounds"), f"{name} {card_id}")
            media = rect(picture.get("media_bounds"), f"{name} {media_id}")
            require(card[2] == 288.0, f"{name} {card_id} slot width differs")
            require(contains(clip, card), f"{name} {card_id} final bounds are not visible")
            if name == "compact-dark-rtl-200" and card_id == "card-artwork-outlined":
                require(not contains(clip, before_scroll),
                        "compact Outlined Card starts outside the scroll clip before reveal")
            require(abs(media[0] - card[0]) <= 1.
                    and media[0] + media[2] > card[0] + card[2] + 4.
                    and media[1] >= card[1] - 1.
                    and media[1] + media[3] <= card[1] + card[3],
                    f"{name} {media_id} no longer crosses the rounded edge")
            if card_id == "card-artwork-outlined":
                require(media[1] >= card[1] + 12.,
                        f"{name} Outlined artwork leaves room for its selected marker")
            else:
                require(media[1] <= card[1] + 1.,
                        f"{name} {card_id} artwork reaches the rounded top corner")
            require(clip[0] <= card[0] and clip[1] <= card[1]
                    and card[0] + card[2] <= clip[0] + clip[2]
                    and card[1] + card[3] <= clip[1] + clip[3],
                    f"{name} {card_id} escapes the visible scroll region")
            background = rgb(picture.get("background"), f"{name} page background")
            if page_background is None:
                page_background = background
            require(background == page_background, f"{name} cards report different page backgrounds")
            pixels = original(picture.get("raster"), f"{name} {card_id} rest", name)
            expected_card_png = f"material-card-artwork-{name}-{card_id}-rest.png"
            require(picture["raster"].get("png") == expected_card_png,
                    f"{name} {card_id} does not use its own post-scroll PNG")
            require(len(pixels) == 3, f"{name} {card_id} expected center, corner, exterior pixels")
            require(distance(pixels[0], background) >= 12, f"{name} {card_id} artwork is not visible")
            require(distance(pixels[1], background) <= 10
                    and distance(pixels[2], background) <= 10,
                    f"{name} {card_id} corner or exterior does not reveal the page")
            if card_id == "card-artwork-filled":
                require(distance(pixels[0], PROBE_YELLOW) <= 6,
                        f"{name} opaque yellow probe center differs")
            card_results[card_id] = {
                "bounds": card, "media_bounds": media, "asset": asset,
                "center": pixels[0], "top_right": pixels[1], "outside_right": pixels[2],
                "action_id": action_id,
            }

        pointer = item.get("pointer")
        require(isinstance(pointer, dict), f"{name} pointer feedback is missing")
        elevated_bounds = card_results["card-artwork-elevated"]["bounds"]
        pointer_bounds = rect(pointer.get("bounds"), f"{name} pointer card")
        require(pointer_bounds[0] == elevated_bounds[0]
                and pointer_bounds[2:] == elevated_bounds[2:]
                and contains(clip, pointer_bounds),
                f"{name} pointer evidence targets another or hidden Card")
        pointer_media = rect(pointer.get("media_bounds"), f"{name} pointer media")
        appearance_media = card_results["card-artwork-elevated"]["media_bounds"]
        require(all(abs((pointer_media[i] - pointer_bounds[i])
                        - (appearance_media[i] - elevated_bounds[i])) <= 0.75
                    for i in range(4)),
                f"{name} pointer artwork geometry differs after wheel reveal")
        media_x, media_y, media_w, media_h = pointer_media
        expected_points = [
            [media_x + media_w * column, media_y + media_h * row]
            for row in (0.28, 0.42, 0.57, 0.72)
            for column in (0.25, 0.40, 0.55, 0.70)
        ] + [[pointer_bounds[0] + pointer_bounds[2] - 1., pointer_bounds[1] + 1.]]
        pointer_states = {}
        for state in ("rest", "hover", "press"):
            record = pointer.get(state)
            require(isinstance(record, dict), f"{name} pointer {state} capture is missing")
            samples = record.get("samples")
            require(isinstance(samples, list) and len(samples) == len(expected_points),
                    f"{name} pointer {state} does not save its 16 probes and corner")
            for sample, expected in zip(samples, expected_points, strict=True):
                point = sample.get("point")
                require(isinstance(point, list) and len(point) == 2
                        and all(type(v) in (int, float) and isfinite(v) for v in point)
                        and all(abs(a - b) <= 0.01 for a, b in zip(point, expected, strict=True)),
                        f"{name} pointer {state} normalized probe geometry differs")
            pointer_states[state] = original(record, f"{name} pointer {state}", name)
            require(len(pointer_states[state]) == 17, f"{name} pointer grid differs")
        grid_changes = sum(
            distance(rest, hover) >= 4 and distance(hover, press) >= 4
            for rest, hover, press in zip(
                pointer_states["rest"][:16], pointer_states["hover"][:16],
                pointer_states["press"][:16], strict=True)
        )
        require(pointer.get("changed_artwork_samples") == grid_changes and grid_changes >= 8,
                f"{name} hover/press changes {grid_changes}/16 independent artwork probes")
        require(distance(pointer_states["rest"][16], pointer_states["press"][16]) <= 4,
                f"{name} press keeps the rounded corner open")

        keyboard = item.get("keyboard")
        require(isinstance(keyboard, dict), f"{name} keyboard and AX evidence is missing")
        initial_ax = keyboard.get("initial_ax")
        require(isinstance(initial_ax, list) and len(initial_ax) == 3, f"{name} initial Chrome AX nodes missing")
        outlined_ax, elevated_ax, independent_ax = initial_ax
        ax_button(outlined_ax, CARD_NAMES["card-artwork-outlined"], pressed=True)
        ax_button(elevated_ax, CARD_NAMES["card-artwork-elevated"])
        ax_button(independent_ax, INDEPENDENT_NAME)
        focused_ax = keyboard.get("focused_ax")
        ax_button(focused_ax, CARD_NAMES["card-artwork-outlined"], pressed=True, focused=True)

        before = original(keyboard.get("before"), f"{name} pre-focus", name)
        focus = original(keyboard.get("focus"), f"{name} focused", name)
        require(len(before) == len(focus) == 10, f"{name} focus scan size differs")
        require([sample["point"] for sample in keyboard["before"]["samples"]]
                == [sample["point"] for sample in keyboard["focus"]["samples"]],
                f"{name} focus scan coordinates differ")
        focus_changes = sum(distance(a, b) >= 20 for a, b in zip(before, focus, strict=True))
        require(focus_changes >= 1, f"{name} focus does not visibly alter the card edge")

        end = keyboard.get("end")
        require(isinstance(end, dict)
                and end.get("rtl") is profile["rtl"]
                and end.get("text_scale") == profile["text_scale"]
                and end.get("outlined_selected") is False
                and end.get("filled_actions") == 1
                and end.get("elevated_actions") == 1,
                f"{name} final card actions or responsive profile differs")
        state_cards = end.get("cards")
        require(isinstance(state_cards, list)
                and [(entry.get("id"), entry.get("media_id"), entry.get("action_id"))
                     for entry in state_cards] == [(card[0], card[1], card[2]) for card in CARDS],
                f"{name} stable card, media, or action IDs differ")

        expected_files = {
            *(f"material-card-artwork-{name}-{card[0]}-rest.png" for card in CARDS),
            f"material-card-artwork-{name}-state-rest.png",
            f"material-card-artwork-{name}-state-hover.png",
            f"material-card-artwork-{name}-state-press.png",
            f"material-card-artwork-{name}-before-focus.png",
            f"material-card-artwork-{name}-focus.png",
        }
        require(expected_files <= set(loaded), f"{name} original screenshot set is incomplete")
        results[name] = {
            "cards": card_results, "page_background": page_background,
            "pointer_changed_artwork_samples": grid_changes,
            "focus_changed_samples": focus_changes, "chrome_ax": True,
            "rtl": profile["rtl"], "text_scale": profile["text_scale"],
        }

    expected_pngs = {
        f"material-card-artwork-{name}-{phase}.png"
        for name in PROFILES
        for phase in (
            *(f"{card[0]}-rest" for card in CARDS),
            "state-rest", "state-hover", "state-press", "before-focus", "focus",
        )
    }
    require(set(loaded) == expected_pngs, "missing or unexpected Card artwork PNGs")
    return {"status": "PASS", "browser": report["browser"], "steps": report["steps"],
            "profiles": results, "png_sha256": digests}


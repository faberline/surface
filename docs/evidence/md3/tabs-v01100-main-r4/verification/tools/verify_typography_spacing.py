"""Recompute q112 letter-spacing evidence from its original Chrome PNGs."""

from collections import Counter
from hashlib import sha256
import math
from pathlib import Path

from PIL import Image

from evidence_common import data, require


REPORT = "browser-material-typography-letter-spacing.json"
PROFILES = {
    "wide": {"capture": "material-typography-letter-spacing-wide-light.png",
             "viewport": [960, 1400], "canvas": [0, 44, 960, 1400], "dark": False},
    "compact": {"capture": "material-typography-letter-spacing-compact-dark-320-200.png",
                "viewport": [320, 1600], "canvas": [0, 44, 320, 1600], "dark": True},
}
SAMPLES = {
    "body-zero": ("typography-letter-spacing-body-large-zero", 0.0,
                  "Office cafe\u0301 繁體中文閱讀排版"),
    "body-tracked": ("typography-letter-spacing-body-large-tracked", 0.5,
                     "Office cafe\u0301 繁體中文閱讀排版"),
    "display-zero": ("typography-letter-spacing-display-large-zero", 0.0, "Optical spacing"),
    "display-tracked": ("typography-letter-spacing-display-large-tracked", -0.2,
                         "Optical spacing"),
}
WRAP = {
    "zero": ("typography-letter-spacing-wrap-zero", 0.0),
    "tracked": ("typography-letter-spacing-wrap-tracked", 0.5),
}
EDITOR_FILES = (
    "material-typography-letter-spacing-compact-editor-before-selection.png",
    "material-typography-letter-spacing-compact-editor-selection.png",
    "material-typography-letter-spacing-compact-editor-caret.png",
)


def rect(value, label):
    require(isinstance(value, list) and len(value) == 4
            and all(type(n) in (int, float) and math.isfinite(n) for n in value),
            f"invalid {label} bounds")
    require(value[2] > 0 and value[3] > 0, f"empty {label} bounds")
    return value


def rgb_color(image, region, dark, canvas):
    x, y, w, h = region
    cx, cy, _, _ = canvas
    crop = image.crop((math.floor((cx + x) * 2 + 0.5), math.floor((cy + y) * 2 + 0.5),
                       math.floor((cx + x + w) * 2 + 0.5), math.floor((cy + y + h) * 2 + 0.5))).convert("RGB")

    def luminance(color):
        r, g, b = (channel / 255 for channel in color)
        return 0.2126 * r + 0.7152 * g + 0.0722 * b

    threshold = 0.62 if dark else 0.30
    choices = Counter(color for color in crop.getdata()
                      if (luminance(color) >= threshold if dark else luminance(color) <= threshold))
    require(choices, "no high-contrast text ink appears inside the reported node bounds")
    return max(choices, key=choices.get) if dark else min(choices, key=choices.get)


def ink_extent(image, rect, color, canvas):
    x, y, w, h = rect
    cx, cy, _, _ = canvas
    left = math.floor((cx + x) * 2 + 0.5)
    top = math.floor((cy + y) * 2 + 0.5)
    right = math.floor((cx + x + w) * 2 + 0.5)
    bottom = math.floor((cy + y + h) * 2 + 0.5)
    require(0 <= left < right <= image.width and 0 <= top < bottom <= image.height,
            "reported node bounds leave the original PNG")
    found = []
    pix = image.load()
    for py in range(top, bottom):
        for px in range(left, right):
            sample = pix[px, py][:3]
            if all(abs(a - b) <= 8 for a, b in zip(sample, color, strict=True)):
                found.append((px, py))
    require(found, "no foreground ink appears in the original PNG region")
    xs = [p[0] for p in found]
    ys = [p[1] for p in found]
    return {"left_px": min(xs), "top_px": min(ys), "right_px": max(xs),
            "bottom_px": max(ys), "width_px": max(xs) - min(xs) + 1,
            "height_px": max(ys) - min(ys) + 1, "pixels": len(found)}


def load_png(directory, filename, profile, digests, loaded):
    require(isinstance(filename, str) and Path(filename).name == filename
            and filename.endswith(".png"), "unsafe typography capture name")
    path = directory / filename
    require(path.is_file(), f"missing original screenshot {filename}")
    if filename not in loaded:
        with Image.open(path) as source:
            require(source.format == "PNG", f"capture is not PNG: {filename}")
            image = source.convert("RGB")
        width, height = profile["viewport"]
        canvas = profile["canvas"]
        require(image.size == ((canvas[0] + width) * 2, (canvas[1] + height) * 2),
                f"{filename} dimensions do not match its 2x viewport")
        loaded[filename] = image
        digests[filename] = sha256(path.read_bytes()).hexdigest()
    return loaded[filename]


def diff_pixels(left, right):
    require(left.size == right.size, "paired editor screenshots have different sizes")
    return sum(a != b for a, b in zip(left.getdata(), right.getdata(), strict=True))


def verify(paths):
    directory = Path(paths).resolve(strict=True)
    report = data(directory / REPORT)
    require(report.get("browser", "").startswith(("Chrome/", "HeadlessChrome/")),
            "missing Chrome build identity")
    require(report.get("steps") == ["M441", "M442"], "letter-spacing Material steps differ")
    digests = {}
    loaded = {}

    light = report.get("light")
    require(isinstance(light, dict) and light.get("dpr") == 2.0,
            "wide light profile DPR differs")
    require(light.get("capture") == PROFILES["wide"]["capture"], "wide capture name differs")
    light_png = load_png(directory, light["capture"], PROFILES["wide"], digests, loaded)
    samples = light.get("samples")
    require(isinstance(samples, dict) and set(samples) == set(SAMPLES),
            "wide sample set differs")
    computed = {}
    for name, (stable_id, expected_spacing, expected_text) in SAMPLES.items():
        item = samples[name]
        require(item.get("id") == stable_id and item.get("text") == expected_text,
                f"{name} identity or matched sample text differs")
        require(item.get("letter_spacing") == expected_spacing,
                f"{name} tracking value differs")
        bounds = rect(item.get("bounds"), f"wide {name}")
        require(bounds[0] >= 0 and bounds[1] >= 0
                and bounds[0] + bounds[2] <= 960 and bounds[1] + bounds[3] <= 1400,
                f"wide {name} is outside the 960dp source viewport")
        color = item.get("foreground")
        require(isinstance(color, list) and len(color) == 3 and all(type(c) is int and 0 <= c <= 76 for c in color), f"{name} foreground is not dark")
        actual = ink_extent(light_png, bounds, color, PROFILES["wide"]["canvas"])
        require(item.get("ink") == actual, f"{name} report ink extents differ from original PNG")
        computed[name] = actual
    require(light.get("body_wider") is True and light.get("display_narrower") is True,
            "wide report omitted positive/negative ink width conclusions")
    require(computed["body-tracked"]["width_px"] > computed["body-zero"]["width_px"] + 1,
            "original PNG does not show wider +0.5 Body Large ink")
    require(computed["display-tracked"]["width_px"] + 1 < computed["display-zero"]["width_px"],
            "original PNG does not show narrower -0.2 Display Large ink")

    compact = report.get("compact_dark")
    require(isinstance(compact, dict), "compact dark profile is missing")
    wrap = compact.get("wrap")
    require(isinstance(wrap, dict) and set(wrap) == {"zero", "tracked", "tracked_has_more_rows"},
            "compact wrap records differ")
    compact_png = load_png(directory, compact.get("capture"), PROFILES["compact"], digests, loaded)
    background, color = compact.get("background"), compact.get("foreground")
    require(isinstance(background, list) and len(background) == 4 and background[3] == 255 and all(type(c) is int and 0 <= c <= 40 for c in background[:3]), "compact surface is not dark")
    require(isinstance(color, list) and len(color) == 3 and all(type(c) is int and 0 <= c <= 255 for c in color), "invalid compact foreground")
    def luminance(rgb):
        channels = [v / 255 for v in rgb[:3]]
        linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
        return sum(a * b for a, b in zip(linear, (0.2126, 0.7152, 0.0722)))
    require((luminance(color) + 0.05) / (luminance(background) + 0.05) >= 4.5, "compact foreground lacks contrast")
    surface_pixel = compact_png.getpixel((4, 92))[:3]
    require(all(abs(a-b) <= 2 for a,b in zip(surface_pixel, background[:3])), "compact PNG surface differs from DOM")
    wrap_results = {}
    for name, (stable_id, expected_spacing) in WRAP.items():
        item = wrap[name]
        bounds = rect(item.get("bounds"), f"compact wrap {name}")
        require(item.get("letter_spacing", expected_spacing) == expected_spacing,
                f"compact wrap {name} spacing differs")
        require(item.get("text", "Spacing sets lines") == "Spacing sets lines",
                f"compact wrap {name} text differs")
        require(item.get("id", stable_id) == stable_id, f"compact wrap {name} ID differs")
        require(bounds[2] == 272. and bounds[0] >= 0 and bounds[0] + bounds[2] <= 320,
                f"compact wrap {name} width or horizontal placement differs")
        require(bounds[1] >= 0 and bounds[1] + bounds[3] <= 1600,
                f"compact wrap {name} is outside the 200% screenshot viewport")
        actual = ink_extent(compact_png, bounds, color, PROFILES["compact"]["canvas"])
        require(item.get("ink_height_px") == actual["height_px"]
                and item.get("ink_pixels") == actual["pixels"],
                f"compact wrap {name} report differs from original PNG")
        wrap_results[name] = actual
    require(wrap.get("tracked_has_more_rows") is True
            and wrap_results["tracked"]["height_px"] > wrap_results["zero"]["height_px"] + 2,
            "original compact PNG does not show the tracked text on more rows")

    editor = compact.get("editor")
    require(isinstance(editor, dict)
            and editor.get("id") == "typography-letter-spacing-editor"
            and editor.get("label") == "可編輯混合文字範例"
            and editor.get("value") == "Office cafe\u0301 繁體中文",
            "focused editor identity or mixed-script value differs")
    require(editor.get("utf16_selection") == [10, 12]
            and editor.get("utf8_selection_bytes") == [10, 13]
            and editor.get("runtime_selection") == [13, 10],
            "grapheme selection offsets differ")
    ax = editor.get("chrome_ax")
    require(isinstance(ax, dict) and ax.get("ignored") is False
            and ax.get("role", {}).get("value") == "textbox"
            and ax.get("name", {}).get("value") == editor["label"],
            "Chrome did not report the focused text editor")
    props = ax.get("properties", [])
    require(any(p.get("name") == "focused" and p.get("value", {}).get("value") is True
                for p in props), "Chrome AX node is not focused")
    captures = editor.get("captures")
    require(captures == list(EDITOR_FILES), "editor screenshot order or names differ")
    editor_images = [load_png(directory, name, PROFILES["compact"], digests, loaded)
                     for name in EDITOR_FILES]
    full_selection = diff_pixels(editor_images[0], editor_images[1])
    full_caret = diff_pixels(editor_images[1], editor_images[2])
    require(type(editor.get("selection_changed_pixels")) is int
            and editor["selection_changed_pixels"] > 8
            and editor["selection_changed_pixels"] <= full_selection,
            "reported selection pixels are not present in the original screenshots")
    require(type(editor.get("caret_changed_pixels")) is int
            and editor["caret_changed_pixels"] > 2
            and editor["caret_changed_pixels"] <= full_caret,
            "reported caret pixels are not present in the original screenshots")
    require(set(loaded) == {PROFILES["wide"]["capture"], PROFILES["compact"]["capture"],
                            *EDITOR_FILES}, "unexpected letter-spacing screenshot set")
    return {"status": "PASS", "browser": report["browser"], "steps": report["steps"],
            "wide_ink": computed, "compact_wrap": wrap_results,
            "selection_full_frame_changed_pixels": full_selection,
            "caret_full_frame_changed_pixels": full_caret, "chrome_ax_focused": True,
            "png_sha256": digests}

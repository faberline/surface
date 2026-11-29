"""Check Tooltip motion in the original Browser report and six PNGs."""
import json
from math import floor
from pathlib import Path
from PIL import Image

from evidence_common import digest, require

REPORT = "browser-material-tooltip-motion.json"
PREFIX = "material-tooltip-motion-"
PLAIN = "tooltip-demo-plain"
RICH = "tooltip-demo-rich"
PHASES = {
    "baseline": "baseline",
    "entering": "plain-entering",
    "shown": "plain-shown",
    "leaving": "plain-leaving",
    "cleared": "plain-cleared",
}


def original(artifacts, name, size):
    path = artifacts / name
    with Image.open(path) as png:
        require(png.format == "PNG" and png.size == size, f"wrong original dimensions: {path}")
        return png.convert("RGB")


def sample(image, canvas, logical_width, x, y):
    scale = image.width / logical_width
    point = (floor((canvas[0] + x) * scale), floor((canvas[1] + y) * scale))
    require(0 <= point[0] < image.width and 0 <= point[1] < image.height,
            f"tooltip pixel outside image: {point}")
    return image.getpixel(point)


def enclosed(popup, canvas):
    x, y, width, height = popup
    return width > 0 and height > 0 and x >= -0.75 and y >= -0.75 and (
        x + width <= canvas[2] + 0.75 and y + height <= canvas[3] + 0.75
    )


def transitional(state):
    return 0.8 < state["motion_scale"] < 1 and 0 < state["motion_opacity"] < 1


def verify_tooltip(artifacts, browser):
    artifacts = Path(artifacts)
    path = artifacts / REPORT
    report = json.loads(path.read_text())
    require(report["steps"] == ["M397", "M398"] and report["browser"] == browser
            and report["errors"] == [], "Tooltip step, Browser, or error report differs")
    plain, rich, reduced = (report[key] for key in ("plain", "rich", "reduced"))
    require(enclosed(plain["area"], plain["canvas"]), "plain tooltip lies outside its canvas")
    require(isinstance(plain["stable_ax_id"], str) and plain["stable_ax_id"]
            and transitional(plain["entry"]) and plain["entry"]["motion_owner"] == PLAIN
            and transitional(plain["retired"]) and plain["retired"]["exiting"]
            and plain["retired"]["retiring_owner"] == PLAIN,
            "plain tooltip entry, retirement, or projected AX identity differs")
    expected = {key: PREFIX + value + ".png" for key, value in PHASES.items()}
    require(plain["screenshots"] == expected, "unexpected tooltip phase PNG names")
    frames = {phase: original(artifacts, name, (1920, 1608)) for phase, name in expected.items()}
    x, y, width, height = plain["area"]
    row = y + height / 2

    def strip(frame):
        return [sample(frame, plain["canvas"], 960, x + offset + 0.5, row)
                for offset in range(floor(width))]

    baseline = strip(frames["baseline"])
    changed = {phase: sum(any(abs(a - b) > 4 for a, b in zip(previous, current))
                          for previous, current in zip(baseline, strip(frame)))
               for phase, frame in frames.items() if phase != "baseline"}
    require(changed == plain["changed_spans"] and 8 < changed["entering"] < changed["shown"]
            and changed["leaving"] > 8 and changed["cleared"] == 0,
            f"tooltip paint phase differs: {changed}")
    closing, reopened, updated = (rich[key] for key in ("closing", "reopened", "updated"))
    close_opacity = closing["motion_opacity"]
    reopen_opacity = reopened["motion_opacity"]
    require(closing["exiting"] and closing["retiring_owner"] == RICH
            and reopened["motion_owner"] == RICH and 0 < reopen_opacity < 1
            and abs(close_opacity - reopen_opacity) < 0.05
            and updated["motion_opacity"] > reopen_opacity and rich["focus_restored_to"] == RICH,
            "rich tooltip reversal or focus receipt differs")
    compact_name = PREFIX + "dark-rtl-reduced.png"
    require(reduced["screenshot"] == compact_name and reduced["viewport"] == [320, 580]
            and reduced["focus_restored_to"] == RICH and reduced["snapped"] is True
            and enclosed(reduced["popup"], reduced["canvas"]), "compact Tooltip receipt differs")
    compact = original(artifacts, compact_name, (640, 1248))
    x, y, width, _ = reduced["popup"]
    swatch = sample(compact, reduced["canvas"], 320, x + width / 2, y + 2)
    require(list(swatch) == reduced["surface"], "compact dark surface differs from its original PNG")
    images = {name: digest(artifacts / name) for name in (*expected.values(), compact_name)}
    return {"report_sha256": digest(path), "paint_spans": changed, "compact_rgb": list(swatch),
            "rich_focus_restored_to": RICH, "images": images}

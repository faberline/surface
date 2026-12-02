#!/usr/bin/env python3
"""Independently read archived Icon Button Browser reports and original PNGs."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from png_reader import read_png


NORMAL_REPORT = "material-icon-buttons.json"
FORCED_REPORT = "material-icon-buttons-forced.json"
NORMAL_PNGS = (
    "material-icon-buttons-wide-light.png",
    "material-icon-buttons-selected-focus.png",
    "material-icon-buttons-pressed.png",
    "material-icon-buttons-compact-dark-rtl-200.png",
)
FORCED_PNGS = (
    "material-icon-buttons-forced-light-off.png",
    "material-icon-buttons-forced-light-on.png",
    "material-icon-buttons-forced-dark-off.png",
    "material-icon-buttons-forced-dark-on.png",
)
REPORTS = (NORMAL_REPORT, FORCED_REPORT)
ORIGINALS = REPORTS + NORMAL_PNGS + FORCED_PNGS
NAMES = ("儲存", "加星號", "鎖定", "搜尋", "更多選項", "收件匣")
EXPECTED_IDS = (
    "icon-button-demo-command", "icon-button-demo-toggle", "icon-button-demo-disabled",
    "icon-button-demo-medium", "icon-button-demo-large", "icon-button-demo-extra-large",
)
HEADER_HEIGHT = 44
HEADER_CSS = "header{height:44px;"
HEADER_TEMPLATE_SHA256 = "cfe715b3c29ea45e3ee482578f99d40685052d9297c9168a7adae31e06b9ad15"
WIDE = (960, 800)
COMPACT = (320, 760)


def need(value, message):
    if not value:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def safe_file(folder, name):
    path = folder / name
    need(path.is_file() and not path.is_symlink(), "missing or unsafe original: " + name)
    return path


def validate_adapter(adapter, mode):
    need(isinstance(adapter, dict), "WebGPU adapter record is missing")
    vendor = str(adapter.get("vendor", "")).lower()
    architecture = str(adapter.get("architecture", "")).lower()
    fallback = adapter.get("isFallbackAdapter")
    if mode == "metal":
        need(vendor == "apple" and architecture.startswith("metal") and fallback is False,
             "requested Apple Metal adapter was not recorded")
    else:
        need("swiftshader" in vendor + " " + architecture and fallback is True,
             "requested SwiftShader fallback adapter was not recorded")
    return {"vendor": adapter.get("vendor"), "architecture": adapter.get("architecture"),
            "isFallbackAdapter": fallback}


def verify_header_template(path):
    if path is None:
        return {"sha256": HEADER_TEMPLATE_SHA256, "height_px": HEADER_HEIGHT,
                "source": "pinned candidate HTML template"}
    need(not path.is_symlink() and path.is_file(), "HTML template is missing or unsafe")
    content = path.read_text()
    need(sha(path) == HEADER_TEMPLATE_SHA256, "HTML template does not match the exact Icon Buttons source pin")
    match = re.search(r"header\{height:(\d+)px;", content)
    need(match is not None and int(match.group(1)) == HEADER_HEIGHT and HEADER_CSS in content,
         "Gallery header does not match the pinned 44 px template")
    return {"sha256": HEADER_TEMPLATE_SHA256, "height_px": HEADER_HEIGHT,
            "source": "pinned candidate HTML template"}


class Pixels:
    def __init__(self, path, viewport, header_height):
        data = path.read_bytes()
        self.width, self.height, self.rows = read_png(data)
        self.sha256 = hashlib.sha256(data).hexdigest()
        expected = (viewport[0] * 2, (viewport[1] + header_height) * 2)
        need((self.width, self.height) == expected,
             "original PNG dimensions differ: " + path.name)
        need(all(len(row) == self.width * 4 for row in self.rows),
             "original PNG must decode to RGBA rows: " + path.name)
        self.header_height = header_height

    def at(self, x, y):
        x = int(x * 2)
        y = int((y + self.header_height) * 2)
        need(0 <= x < self.width and 0 <= y < self.height, "pixel is outside original PNG")
        return tuple(self.rows[y][4 * x:4 * x + 3])

    def mask(self, rect, color):
        x, y, width, height = (int(value * 2) for value in rect)
        need(0 <= x < x + width <= self.width and 0 <= y < y + height <= self.height,
             "pixel mask is outside original PNG")
        return {(i - x, j - y) for j in range(y, y + height)
                for i in range(x, x + width) if self.at(i / 2, j / 2) == color}

    def face(self, rect):
        x, y, width, _ = rect
        return self.at(x + width / 2, y + 3)


def blend(base, ink, actual):
    return all(abs(value - (start * 229 + end * 26) / 255) <= 2
               for start, end, value in zip(base, ink, actual))


def normal_only(artifacts, mode, header_height=HEADER_HEIGHT):
    """Check the unchanged four normal Icon Button captures, without M464 claims."""
    for name in (NORMAL_REPORT,) + NORMAL_PNGS:
        safe_file(artifacts, name)
    report = json.loads((artifacts / NORMAL_REPORT).read_text())
    adapter = validate_adapter(report.get("adapter"), mode)
    need(report.get("page_errors") == [], "normal Browser report contains page errors")
    wide, keyboard, pointer, compact = (report[key] for key in ("wide", "keyboard", "pointer", "compact"))
    need(wide.get("viewport") == list(WIDE) and compact.get("viewport") == list(COMPACT),
         "normal Icon Button viewport differs")
    need(wide.get("capture") == NORMAL_PNGS[0]
         and keyboard.get("capture") == NORMAL_PNGS[1]
         and pointer.get("capture") == NORMAL_PNGS[2]
         and compact.get("capture") == NORMAL_PNGS[3],
         "normal original capture names differ")
    geometry = wide.get("geometry", [])
    need([item.get("id") for item in geometry] == list(EXPECTED_IDS),
         "normal Icon Button geometry set differs")
    nodes = wide.get("ax", [])
    need([item.get("id") for item in nodes] == list(EXPECTED_IDS),
         "normal accessibility node set differs")
    for index, (item, name) in enumerate(zip(nodes, NAMES)):
        need(item.get("role") == "button" and item.get("name") == name
             and item.get("disabled") is (index == 2),
             "normal Icon Button role, name, or disabled state differs")
    need(nodes[1].get("pressed") == "false" and nodes[2].get("pressed") is None,
         "normal toggle or disabled state differs")
    for item in geometry:
        hit = item.get("hit", [])
        need(len(hit) == 4 and hit[2] >= 48 and hit[3] >= 48,
             "normal Icon Button target is smaller than 48 dp")
    need(keyboard.get("focus_path") == [EXPECTED_IDS[0], EXPECTED_IDS[1], EXPECTED_IDS[3], EXPECTED_IDS[1]]
         and keyboard.get("requests") == [1, 2, 3]
         and keyboard.get("checked_ax", {}).get("pressed") == "true"
         and keyboard.get("unchecked_ax", {}).get("pressed") == "false"
         and keyboard.get("focus_pixels", 0) > 0,
         "normal keyboard toggle or focus evidence differs")
    need(pointer.get("normal_times_ms") == [0, 28, 240, 480]
         and pointer.get("requests_after_cancel") == 0
         and pointer.get("requests_after_hit") == 1
         and pointer.get("reduced_corner_pixels", 0) > 0,
         "normal pointer cancellation or reduced-motion record differs")
    need(compact.get("rtl") is True and compact.get("text_scale") == 2.0
         and compact.get("tooltip") == [156.0, 190.0, 164.0, 40.0]
         and compact.get("description") == "儲存目前對話"
         and compact["tooltip"][0] + compact["tooltip"][2] <= COMPACT[0],
         "normal compact RTL tooltip or description differs")

    pngs = {
        name: Pixels(artifacts / name,
                     COMPACT if name == NORMAL_PNGS[3] else WIDE,
                     header_height)
        for name in NORMAL_PNGS
    }
    palette = wide.get("palette", {})
    command_fill = tuple(wide.get("command_fill", []))
    need(command_fill == tuple(palette.get("primary", [])[:3])
         and pngs[NORMAL_PNGS[0]].face(geometry[0]["face"]) == command_fill,
         "normal command fill differs in the original wide PNG")
    need(tuple(wide.get("toggle_off_fill", [])) == tuple(palette.get("secondary_container", [])[:3])
         and tuple(wide.get("toggle_off_corner", [])) == tuple(palette.get("background", [])[:3]),
         "normal toggle palette differs")
    need(pngs[NORMAL_PNGS[1]].face(geometry[1]["face"])
         == tuple(keyboard.get("selected_fill", []))
         == tuple(keyboard.get("toggle_on_corner", [])),
         "normal selected toggle fill differs in the original focused PNG")
    compact_geometry = compact.get("geometry", [])
    need([item.get("id") for item in compact_geometry] == list(EXPECTED_IDS)
         and compact_geometry[0]["hit"][0] > compact_geometry[1]["hit"][0]
         and pngs[NORMAL_PNGS[3]].face(compact_geometry[0]["face"])
         == tuple(compact.get("command_fill", [])),
         "normal compact RTL geometry or paint differs")
    return {
        "status": "PASS_NORMAL_ONLY",
        "adapter": adapter,
        "profiles": ["wide-light", "compact-dark-rtl-200"],
        "captures": len(NORMAL_PNGS),
        "source_originals_sha256": {name: sha(safe_file(artifacts, name))
                                     for name in (NORMAL_REPORT,) + NORMAL_PNGS},
        "limits": [
            "This proves the unchanged M294-M297 normal artifact subset only.",
            "It does not prove forced-color output, M464, or complete Icon Button release scope.",
        ],
    }


def profile(artifacts, record, mode, size, header_height):
    need(record.get("scheme") == mode
         and record.get("focus_after_back") == "icon-button-demo-show",
         "forced-color scheme or Back focus differs")
    pairs = record["css"]["pairs"]
    canvas = tuple(pairs["canvas"]["background"][:3])
    canvas_text = tuple(pairs["canvas"]["foreground"][:3])
    button_face = tuple(pairs["button"]["background"][:3])
    button_text = tuple(pairs["button"]["foreground"][:3])
    gray = tuple(record["css"]["disabled_text"]["rgba"][:3])
    need(len(gray) == 3 and gray != canvas_text and gray != canvas,
         "CSS GrayText is not distinct")
    need(record["appearance"]["mode"] == "forced"
         and record["appearance"]["system_colors"]["disabled_text"]
         == record["css"]["disabled_text"]["rgba"],
         "forced appearance differs from its CSS witness")
    command, toggle, disabled, outlined, standard = record["geometry"]
    need([item["id"] for item in record["geometry"]]
         == ["icon-button-demo-" + tail for tail in
             ("command", "toggle", "disabled", "medium", "large")],
         "forced specimen geometry differs")
    need((command["hit"][0] > toggle["hit"][0]) is (mode == "dark"),
         "forced command and toggle do not match the requested direction")
    names = [f"material-icon-buttons-forced-{mode}-{phase}.png" for phase in ("off", "on")]
    need(record.get("captures") == names, "forced capture labels differ")
    off, on = [Pixels(artifacts / name, size, header_height) for name in names]
    need(off.face(command["face"]) == canvas_text
         and len(off.mask(command["icon"], canvas)) > 30,
         "forced filled command pixels differ")
    need(blend(button_face, button_text, off.face(toggle["face"]))
         and blend(canvas_text, canvas, on.face(toggle["face"])),
         "forced tonal focus overlay differs")
    masks = [off.mask(toggle["icon"], button_text), on.mask(toggle["icon"], canvas)]
    need(all(len(mask) > 12 for mask in masks) and masks[0] != masks[1],
         "forced selected and unselected icon pixels are missing or identical")
    gray_pixels = len(off.mask(disabled["icon"], gray))
    ring = len(on.mask(toggle["focus"], canvas_text)) - len(on.mask(toggle["face"], canvas_text))
    need(gray_pixels == record["disabled_gray_pixels"] and gray_pixels > 12,
         "forced disabled GrayText pixels differ")
    need(ring == record["focus_ring_pixels"] and ring > 40,
         "forced external CanvasText outline differs")
    edge = outlined["face"]
    need(off.at(edge[0] + .5, edge[1] + edge[3] / 2) == canvas_text,
         "forced outlined edge paint differs")
    need(off.face(standard["face"]) == canvas,
         "forced standard face does not retain Canvas")
    off_nodes, on_nodes = record.get("ax_off", []), record.get("ax_on", {})
    need(len(off_nodes) >= 3 and off_nodes[1].get("name") == on_nodes.get("name") == "加星號"
         and off_nodes[1].get("pressed") == "false" and on_nodes.get("pressed") == "true"
         and off_nodes[2].get("disabled") is True,
         "forced accessibility state differs")
    return {"mode": mode, "gray_pixels": gray_pixels, "focus_ring_pixels": ring,
            "art_pixels": [len(mask) for mask in masks],
            "png_sha256": {name: sha(safe_file(artifacts, name)) for name in names}}


def audit_full(artifacts, mode, header_height=HEADER_HEIGHT):
    for name in ORIGINALS:
        safe_file(artifacts, name)
    normal = json.loads((artifacts / NORMAL_REPORT).read_text())
    forced = json.loads((artifacts / FORCED_REPORT).read_text())
    normal_result = normal_only(artifacts, mode, header_height)
    adapter = normal_result["adapter"]
    need(normal.get("browser") == forced.get("browser"),
         "normal and forced reports name different browser builds")
    wide_result = profile(artifacts, forced["wide"], "light", WIDE, header_height)
    compact_result = profile(artifacts, forced["compact"], "dark", COMPACT, header_height)
    source_hashes = {name: sha(safe_file(artifacts, name)) for name in ORIGINALS}
    return {
        "status": "PASS_COMPONENT_ARTIFACTS",
        "adapter_mode": mode,
        "adapter": adapter,
        "browser": normal["browser"],
        "gallery_header_template_sha256": HEADER_TEMPLATE_SHA256,
        "gallery_header_height_px": header_height,
        "normal": {"profiles": normal_result["profiles"], "captures": len(NORMAL_PNGS)},
        "forced": {"profiles": [wide_result, compact_result]},
        "source_originals_sha256": source_hashes,
        "limits": [
            "This checks component reports and PNGs; it does not prove the full 456-step Browser run.",
            "M464 hosted execution requires the separate exact 456-step headless observation.",
            "Forced CSS system colors are browser emulation, not live operating-system delivery.",
            "Browser reports do not prove physical input or spoken screen-reader output.",
        ],
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=Path, required=True)
    parser.add_argument("--adapter", choices=("metal", "swiftshader"), required=True)
    parser.add_argument("--web-index", type=Path,
                        help="optional HTML template to verify against the embedded source pin")
    args = parser.parse_args()
    need(not args.artifacts.is_symlink() and args.artifacts.is_dir(),
         "artifact root must be a real directory")
    header = verify_header_template(args.web_index)
    report = audit_full(args.artifacts, args.adapter, header["height_px"])
    report["gallery_header_template"] = header
    print(json.dumps(report, indent=2, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        print("FAIL: archived Icon Button Browser evidence did not match the requested adapter and source captures.",
              file=sys.stderr)
        raise SystemExit(1)

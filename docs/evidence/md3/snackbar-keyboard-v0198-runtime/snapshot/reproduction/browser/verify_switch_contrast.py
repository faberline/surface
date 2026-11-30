"""Check the original Switch PNGs and the captured browser accessibility tree."""

import json
import math
from pathlib import Path

from evidence_common import digest, require
from verify_checkbox_contrast import ax_property, crop, image, pixel, rect, rgb

REPORT = "browser-material-switch-forced.json"
NORMAL = "material-switch-contrast-normal.png"
FORCED = "material-switch-forced.png"
RESTORED = "material-switch-contrast-restored.png"
IDS = ["switch-demo-" + part for part in ("plain","selected-icon","both-icons","disabled-off","disabled-on")]
NAMES = ["通知", "相機", "行動網路同步", "位置存取", "自動備份"]
INITIAL = ["false","true","false","false","true"]
TOGGLED = ["true","true","false","false","true"]


def probe(image, canvas, bounds, x_offset, y_offset):
    x, y, _, _ = rect(bounds, "switch track")
    scale = image.width / canvas[2]
    return list(image.getpixel((math.floor((canvas[0]+x+x_offset)*scale),
                                math.floor((canvas[1]+y+y_offset)*scale))))


def count(image, canvas, bounds, paint):
    return sum(value == tuple(paint) for value in crop(image, canvas, bounds).getdata())


def nodes(entries, checked):
    require(len(entries) == len(IDS), "wrong switch AX count")
    for index, (node, name, state) in enumerate(zip(entries, NAMES, checked)):
        require(node["role"]["value"] == "switch" and node["name"]["value"] == name
                and ax_property(node, "checked") == state
                and (ax_property(node, "disabled") is True) == (index >= 3),
                f"wrong switch semantics for {IDS[index]}")
    require(ax_property(entries[0], "focused") is True, "the first switch lost focus")


def verify_switch(artifacts, browser):
    artifacts = Path(artifacts)
    report = json.loads((artifacts / REPORT).read_text())
    require(report["browser"] == browser and report["passed"] is True and not report["errors"],
            "the forced-colors Switch journey did not pass")
    proof = report["forced_colors"]
    normal, forced, restored = (proof[name] for name in ("normal","forced","restored"))
    require([view["capture"] for view in (normal, forced, restored)] == [NORMAL, FORCED, RESTORED],
            "unexpected Switch image names")
    require([view["preference"]["mode"] for view in (normal, forced, restored)]
            == ["normal","forced","normal"], "forced mode did not restore")
    n, f, r = (image(artifacts / name) for name in (NORMAL, FORCED, RESTORED))
    canvas = rect(forced["canvas"], "screen canvas")
    require(canvas[2:] == [960,800] and n.size == f.size == r.size, "capture geometry differs")
    for frame, expectation in ((n,normal),(r,restored)):
        track = expectation["layout"]["track"]
        primary = rgb(expectation["preference"]["theme"]["primary"], "Primary")
        require(probe(frame, canvas, track, 10, track[3]/2) == primary, "normal paint differs")
    require(normal["layout"]["track"] == forced["paint"][1]["layout"]["track"],
            "live preference changed the switch track geometry")
    system = forced["preference"]["system_colors"]
    canvas_pair, pair = system["canvas"], system["selected_item"]
    witness = forced["css_witness"]
    require(witness["pairs"]["canvas"] == canvas_pair and witness["selected_item"] == pair
            and witness["disabled_text"]["rgba"] == system["disabled_text"],
            "independent CSS colors differ from the applied palette")
    require((pair is not None) is forced["selected_pair_present"], "selected pair presence differs")
    canvas_foreground = rgb(canvas_pair["foreground"], "CanvasText")
    disabled = rgb(system["disabled_text"], "GrayText") if system["disabled_text"] else canvas_foreground
    ring = forced["focus_ring"]
    require(pixel(f, canvas, ring, 1.5) == forced["focus_ink"] == canvas_foreground,
            "visible focus ring does not use CanvasText")
    require([entry["id"] for entry in forced["paint"]] == IDS, "wrong painted switch inventory")
    for index, entry in enumerate(forced["paint"]):
        on, is_disabled = INITIAL[index] == "true", index >= 3
        palette = (pair or canvas_pair) if on else canvas_pair
        background = rgb(palette["background"], "track face")
        has_selected_pair = on and pair is not None
        handle = (disabled if is_disabled and not has_selected_pair else rgb(palette["foreground"], "handle"))
        track = entry["layout"]["track"]
        sx = 10 if on else 42
        require(probe(f, canvas, track, sx, track[3]/2) == entry["track"] == background,
                f"{entry['id']} track paint differs")
        require(entry["handle"] == handle
                and count(f, canvas, entry["layout"]["handle"], handle) == entry["handle_pixels"]
                and entry["handle_pixels"] > 100, f"{entry['id']} handle paint differs")
        if entry["layout"]["icon"]:
            require(count(f, canvas, entry["layout"]["icon"], background) == entry["icon_pixels"]
                    and entry["icon_pixels"] > 12, f"{entry['id']} icon paint differs")
        if is_disabled:
            require(count(f, canvas, entry["layout"]["label"], disabled) == entry["disabled_label_pixels"]
                    and entry["disabled_label_pixels"] > 12, f"{entry['id']} disabled label differs")
            if not has_selected_pair:
                require(probe(f, canvas, track, track[2]/2, .75) == disabled,
                        f"{entry['id']} disabled outline differs")
    nodes(forced["nodes"], INITIAL)
    activation = proof["activation"]
    nodes(activation["nodes"], TOGGLED)
    require(activation["state"]["changes"] == 1 and activation["focused"] == restored["focused"] == IDS[0],
            "the keyboard did not toggle once and retain focus through the contrast change")
    return {"report_sha256":digest(artifacts / REPORT),
            "screenshots":{name:digest(artifacts / name) for name in (NORMAL, FORCED, RESTORED)},
            "selected_pair":pair,"disabled_ink":disabled,"focus_ring":canvas_foreground,
            "handle_pixels":{entry["id"]:entry["handle_pixels"] for entry in forced["paint"]},
            "accessibility_nodes":len(forced["nodes"]), "keyboard_changes":1}

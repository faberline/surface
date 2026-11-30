"""Read the captured Switch drag interactions and the original compact PNG."""

from collections import Counter
import json
from pathlib import Path

from evidence_common import digest, require
from verify_checkbox_contrast import ax_property, crop, image, rect
from verify_switch_contrast import NAMES

REPORT = "browser-material-switch-thumb-drag.json"
PNG = "material-switch-thumb-drag-compact-dark-rtl-200.png"
INITIAL = [False, True, False, False, True]
LTR_ON = [True, True, False, False, True]
RTL_ON = [False, True, True, False, True]


def center(bounds):
    x, y, width, height = rect(bounds, "Switch")
    return x + width / 2, y + height / 2


def checked_nodes(entries, expected):
    require(len(entries) == len(NAMES), "wrong Switch accessibility node count")
    for index, (node, name, checked) in enumerate(zip(entries, NAMES, expected)):
        require(node["role"]["value"] == "switch" and node["name"]["value"] == name
                and ax_property(node, "checked") == str(checked).lower()
                and (ax_property(node, "disabled") is True) == (index >= 3),
                f"unexpected accessibility state at {name}")


def trusted(trace, device, expected):
    items = iter(item["kind"] for item in trace
                 if item["device"] == device and item["trusted"] is True)
    require(all(any(item == step for item in items) for step in expected),
            f"trusted {device} contact sequence differs")


def luminance(color):
    linear = []
    for channel in color:
        value = channel / 255
        linear.append(value / 12.92 if value <= .04045 else ((value+.055)/1.055)**2.4)
    return sum(weight * value for weight, value in zip((.2126,.7152,.0722), linear))


def verify_drag(artifacts, browser):
    artifacts = Path(artifacts)
    report_path = artifacts / REPORT
    report = json.loads(report_path.read_text())
    require(report["browser"] == browser and report["steps"] == ["M398"]
            and report["errors"] == [] and not report.get("failure"),
            "the Switch drag journey failed")
    ltr, rtl = report["ltr"], report["rtl"]
    require(ltr["initial"] == ltr["touch_committed"] == INITIAL
            and ltr["committed"] == LTR_ON
            and ltr["vertical_motion"] == ltr["same_on_side"] == ltr["disabled"] == "unchanged"
            and ltr["changes"] == 1 and ltr["changes_after_touch"] == 2
            and ltr["states"]["mouse"]["checked"] == LTR_ON
            and ltr["states"]["touch"]["checked"] == INITIAL
            and ltr["states"]["touch"]["changes"] == 2, "controlled LTR changes differ")
    before, after = (ltr["geometries"][name] for name in ("ltr_off","ltr_on"))
    mid = center(before["track"])[0]
    require(after["track"] == before["track"]
            and center(before["handle"])[0] < ltr["same_side"][0] < mid
            and ltr["preview"][0] > mid
            and ltr["touch_cancel_preview"][0] < mid
            and center(ltr["touch_cancel_return"]["handle"])[0] == center(after["handle"])[0]
            and ltr["touch_preview"][0] < mid
            and center(ltr["geometries"]["touch_off"]["handle"])[0] == center(before["handle"])[0],
            "LTR drag preview, cancellation or endpoints differ")
    checked_nodes(ltr["preview_nodes"], INITIAL)
    trusted(ltr["mouse_trace"], "mouse", ("pointerdown","pointermove","pointerup"))
    trusted(ltr["touch_trace"], "touch", ("pointerdown","pointermove","pointercancel",
                                       "pointerdown","pointermove","pointerup"))
    require(rtl["viewport"] == [320,640] and rtl["dark"] is True and rtl["text_scale"] == 2
            and rtl["committed"] == rtl["state"]["checked"] == RTL_ON
            and rtl["changes"] == rtl["state"]["changes"] == 3
            and rtl["focus"] == "switch-demo-both-icons" and isinstance(rtl["active_element"], str)
            and rtl["capture"] == PNG, "controlled RTL mode, focus or change differs")
    checked_nodes(rtl["preview_nodes"], INITIAL)
    require(center(rtl["selected"]["handle"])[0] < center(rtl["before"]["track"])[0]
            < center(rtl["before"]["handle"])[0]
            and rtl["preview"][0] < center(rtl["before"]["track"])[0],
            "RTL preview or selected handle did not move toward logical end")
    trusted(rtl["touch_trace"], "touch", ("pointerdown","pointermove","pointerup",
                                        "pointerdown","pointermove","pointerup"))

    png = artifacts / PNG
    screen = image(png)
    canvas = rect(rtl["canvas"], "RTL canvas")
    require(canvas[2:] == rtl["viewport"], "original compact canvas differs")
    pixels = crop(screen, canvas, rtl["selected"]["label"])
    counts = Counter(pixels.getdata())
    background = counts.most_common(1)[0][0]
    bg = luminance(background)
    readable = sum(count for color,count in counts.items()
                   if (max(luminance(color),bg)+.05) / (min(luminance(color),bg)+.05) >= 4.5)
    require(readable == rtl["readable_label_pixels"] and readable >= 32,
            "the original compact PNG does not reproduce the readable label")
    return {"report_sha256":digest(report_path),"screenshot_sha256":digest(png),
            "readable_label_pixels":readable,"changes":rtl["changes"],
            "checked":RTL_ON,"focus":rtl["focus"],"viewport":rtl["viewport"]}

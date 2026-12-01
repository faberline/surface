"""Independently read the original clipped-Tab navigation proof."""

import json
from pathlib import Path
import sys

from evidence_common import data, require
from verify_label_fitting import verify_label_fitting

STEPS = ["M417", "M418"]
REPORT = "browser-material-tab-label-fitting.json"


def contains(outer, inner):
    x, y, w, h = outer
    left, top, width, height = inner
    return (width > 0 and height > 0
            and x - .75 <= left and y - .75 <= top
            and left + width <= x + w + .75 and top + height <= y + h + .75)


def clipped(outer, inner):
    x, _, width, _ = outer
    left, _, extent, _ = inner
    return extent > 0 and (left + extent <= x + .75 or left >= x + width - .75)


def verify(directory):
    root = Path(directory).resolve(strict=True)
    report = data(root / REPORT)
    require(report["steps"] == STEPS and report["errors"] == [], "wrong Tab Browser steps or page errors")
    identity = report["offscreen_relation"]
    name = "tabs-demo-overview"
    tab_id = "surface-accessibility-tab-" + name.encode().hex()
    panel_id = "surface-accessibility-tabpanel-" + (name + "-panel").encode().hex()
    require(identity == {"role": "tab", "id": tab_id, "panel": panel_id, "reverse": tab_id},
            "offscreen Tab and panel do not reference one another")
    focus = report["offscreen_navigation"]
    viewport = focus["viewport"]
    require(len(viewport) == 4 and viewport[0] == 16 and viewport[2] == 288 and viewport[3] > 0,
            "the compact RTL strip does not fit the 320 dp viewport")
    for trigger in ("focus", "press"):
        before, after = (focus[f"{moment}_{trigger}"] for moment in ("before", "after"))
        require(clipped(viewport, before) and contains(viewport, after) and before[2:] == after[2:],
                f"{trigger} does not reveal the whole unchanged offscreen tab")
    require(focus["disabled_proxy"] == {"disabled": "true", "tabindex": None, "action": None},
            "disabled offscreen tab gains focus or an action")
    require(focus["final_selected"] == "tabs-demo-history" and focus["final_requests"] == 3,
            "revealed tab selection did not stay controlled")
    labels = verify_label_fitting(root, report["browser"])
    return {"status": "PASS", "browser": report["browser"], "steps": STEPS,
            "offscreen_relation": identity, "offscreen_navigation": focus, "labels": labels}


if __name__ == "__main__":
    print(json.dumps(verify(sys.argv[1]), indent=2, sort_keys=True))

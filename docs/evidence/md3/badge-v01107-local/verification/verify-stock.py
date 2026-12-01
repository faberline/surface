#!/usr/bin/env python3
"""Read the original stock Badge transport PNGs and visible label ink."""

import argparse
import hashlib
from io import BytesIO
import json
import math
from pathlib import Path

from PIL import Image


PROFILES = {
    "wide-light": ((960, 1000), (186, 26, 26)),
    "compact-dark-rtl-200": ((320, 1000), (255, 180, 171)),
}
OWNER = "badge-inbox"
ANCHOR = "badge-anchor-surface"
LABELS = {
    "count-999": ("999", "收件匣，999 則未讀"),
    "count-overflow": ("999+", "收件匣，1000 則未讀"),
    "short-label": ("本週新訊", "收件匣，本週新訊與提醒"),
}
SHOTS = {"hidden", "dot", "short-label-cleared", *LABELS}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_images(folder, shot, viewport):
    captures = shot["transport_pngs"]
    require(set(captures) == {"Page.screenshot", "CLI", "MCP"}, "transport inventory differs")
    require(len({item["name"] for item in captures.values()}) == 3, "expected three saved transport files")
    files = {}
    for route, item in captures.items():
        path = folder / item["name"]
        require(path.parent == folder and path.is_file() and not path.is_symlink(), "missing original transport")
        files[route] = path.read_bytes()
        require(digest(files[route]) == item["sha256"] == shot["sha256"], f"{route} digest differs")
    require(files["Page.screenshot"] == files["CLI"] == files["MCP"], "transport bytes differ")
    with Image.open(BytesIO(files["CLI"])) as image:
        require(image.size == viewport and image.format == "PNG", "stock Gallery PNG shape differs")
        return image.convert("RGB")


def crop(image, box):
    x, y, width, height = (box[key] for key in ("x", "y", "width", "height"))
    left, top = max(0, math.ceil(x)), max(0, math.ceil(y))
    right, bottom = min(image.width, math.floor(x + width)), min(image.height, math.floor(y + height))
    require(left < right and top < bottom, "Badge paint probe has no visible bounds")
    return image.crop((left, top, right, bottom))


def descendant(nodes, index, root):
    while index is not None:
        if index == root:
            return True
        index = nodes[index]["parent"]
    return False


def visible_label_ink(frame, image, label):
    nodes = frame["dom"]["nodes"]
    anchor, = (i for i, node in enumerate(nodes) if node.get("stable_id") == ANCHOR)
    selected, = (i for i, node in enumerate(nodes)
                 if node.get("text") == label and descendant(nodes, i, anchor))
    bound = frame["layout"]["nodes"][selected]["bounds"]
    foreground = nodes[selected]["style"]["foreground"]
    require(foreground[3] == 255, "expected opaque token")
    probe = crop(image, bound)
    count = sum(sum(abs(a - b) for a, b in zip(pixel, foreground[:3])) <= 8
                for pixel in probe.get_flattened_data())
    require(count >= 4, f"no readable native {label} ink")
    return count


def verify_case(root, case):
    profile = case["profile"]
    viewport, error = PROFILES[profile]
    require(tuple(case["viewport"]) == viewport, "profile viewport differs")
    require(case["window_samples"] and not any(case["window_samples"]) and not case["window_errors"],
            "window guard differs")
    folder = root / profile
    for stable_id in ("badge-standalone-dot", "badge-standalone-label"):
        require(case["standalone"][stable_id]["name"], f"standalone {stable_id} name missing")
    read_images(folder, case["standalone_shot"], viewport)
    records = case["records"]
    require(set(records) == SHOTS, "stock Badge scene inventory differs")
    pictures = {scene: read_images(folder, record["shot"], viewport) for scene, record in records.items()}
    hidden = crop(pictures["hidden"], records["hidden"]["anchor"]["bounds"])
    dot = crop(pictures["dot"], records["dot"]["anchor"]["bounds"])
    require(hidden.size == dot.size, "dot and hidden crop size differ")
    pairs = list(zip(hidden.get_flattened_data(), dot.get_flattened_data()))
    changed = sum(a != b for a, b in pairs)
    error_pixels = sum(a != error and b == error for a, b in pairs)
    require(changed == case["dot_anchor_changed_pixels"] and error_pixels == case["dot_error_color_pixels"]
            and error_pixels >= 8, "independent dot pixels differ")
    ink = {}
    for scene, (label, name) in LABELS.items():
        record = records[scene]
        require(record["owner"]["name"] == name, "recorded Badge owner differs")
        frame_path = folder / record["frame"]
        require(frame_path.parent == folder and frame_path.is_file(), "saved DOM frame missing")
        frame = json.loads(frame_path.read_text())
        ink[scene] = visible_label_ink(frame, pictures[scene], label)
    cleared = records["short-label-cleared"]
    require(cleared["focus"] == OWNER and cleared["owner"]["name"] == "收件匣", "recorded cleared owner differs")
    require(records["count-overflow"]["focus"] == OWNER, "recorded overflow focus differs")
    return {"profile": profile, "error_color_pixels": error_pixels, "label_ink_pixels": ink,
            "matching_transport_scenes": len(records) + 1}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, required=True)
    root = parser.parse_args().out.resolve(strict=True)
    report = json.loads((root / "report.json").read_text())
    cases = report["cases"]
    require({row["profile"] for row in cases} == set(PROFILES) and len(cases) == 2,
            "stock Native profile inventory differs")
    results = [verify_case(root, case) for case in cases]
    print(json.dumps({"status": "PASS", "source_commit": report["pins"]["commit"], "profiles": results,
                      "recorded_runtime_only": ["input events", "focus", "owner names"],
                      "limit": "glyph samples prove visible ink inside the saved text bounds"},
                     ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()

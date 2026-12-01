#!/usr/bin/env python3
"""Capture q111 rounded Card artwork and action behavior on native Gallery."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import subprocess
from types import SimpleNamespace

from PIL import Image
from gallery_transport import require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import activate, capture, focused, layout, node, settle
from window_check import onscreen_windows

SECTION = "section-3"
OPEN = "card-artwork-fixture-toggle"
SCROLL = "card-artwork-demo-scroll"
PAGE = "card-artwork-demo-page"
THEME = "card-artwork-theme"
DIRECTION = "card-artwork-direction"
LARGE = "card-artwork-large-text"
CARDS = "card-artwork-fixture-cards"
FILLED = "card-artwork-filled"
ELEVATED = "card-artwork-elevated"
OUTLINED = "card-artwork-outlined"
SPECS = {
    FILLED: {"media": f"{FILLED}-media", "kind": "filled",
             "action": "card-artwork-filled-independent-action", "asset": "probe"},
    ELEVATED: {"media": f"{ELEVATED}-media", "kind": "elevated",
               "action": ELEVATED, "asset": "poster"},
    OUTLINED: {"media": f"{OUTLINED}-media", "kind": "outlined",
               "action": OUTLINED, "asset": "earth"},
}
PROFILES = {
    "wide-light-ltr": {"size": (960, 804), "dark": False, "rtl": False,
                       "large": False},
    "compact-dark-rtl-200": {"size": (320, 960), "dark": True, "rtl": True,
                             "large": True},
}


def check(condition, message):
    if not condition:
        raise SystemExit(message)


def config_inputs(path, config_sha):
    path = Path(path).resolve(strict=True)
    require(digest(path) == config_sha, "config digest differs")
    config = json.loads(path.read_text())
    required = {
        "source", "source_commit", "source_tree", "source_parent", "source_files",
        "source_manifest", "source_manifest_sha256", "build", "build_complete_sha256",
        "stock_manifest", "stock_manifest_sha256", "binary_manifest",
        "binary_manifest_sha256", "binary_sha256", "required_source_markers",
    }
    require(set(config) == required, "config fields differ")
    source = Path(config["source"]).resolve(strict=True)

    def git(*args):
        return subprocess.check_output(
            ["git", "--no-optional-locks", "-C", str(source), *args], text=True
        ).strip()

    require(git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
            == [config["source_commit"], config["source_tree"], config["source_parent"]],
            "source revision differs")
    tracked = git("ls-tree", "-r", "--name-only", "HEAD").splitlines()
    require(len(tracked) == config["source_files"]
            and not git("status", "--porcelain", "--untracked-files=all"),
            "source inventory or clean status differs")
    manifest = Path(config["source_manifest"]).resolve(strict=True)
    rows = manifest.read_text().splitlines()
    require(digest(manifest) == config["source_manifest_sha256"]
            and len(rows) == config["source_files"], "source manifest differs")
    paths = []
    for row in rows:
        checksum, relative = row.split("  ", 1)
        require(len(checksum) == 64, "source manifest row is malformed")
        paths.append(relative)
    require(sorted(paths) == sorted(tracked), "manifest paths differ from source")
    for entry in config["required_source_markers"]:
        relative, separator, marker = entry.partition("::")
        require(separator and relative in tracked and marker
                and marker in (source / relative).read_text(),
                f"source feature marker differs: {relative}")

    build = Path(config["build"]).resolve(strict=True)
    complete = build / "BUILD-COMPLETE"
    stock = build / "stock.sha256"
    native = build / "native" / "SHA256SUMS"
    require(digest(complete) == config["build_complete_sha256"]
            and complete.read_text().splitlines()
            == [config["source_tree"], config["source_manifest_sha256"]],
            "stock build marker differs")
    require(stock == Path(config["stock_manifest"]).resolve(strict=True)
            and digest(stock) == config["stock_manifest_sha256"], "stock manifest differs")
    require(native == Path(config["binary_manifest"]).resolve(strict=True)
            and digest(native) == config["binary_manifest_sha256"], "native manifest differs")
    binaries = {}
    for row in native.read_text().splitlines():
        checksum, name = row.split("  ", 1)
        binary = native.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and binary.is_file() and not binary.is_symlink()
                and digest(binary) == checksum, f"native binary differs: {name}")
        binaries[name] = checksum
    require(binaries == config["binary_sha256"], "native binary hashes differ")
    fixture = (source / "examples/material-gallery/src/card_demo.rs").read_text()
    for marker in (OPEN, FILLED, ELEVATED, OUTLINED,
                   "card-artwork-filled-independent-action", "Asset::Probe",
                   "Asset::Poster", "Asset::Earth", "CardAction::Toggle"):
        require(marker in fixture, f"Gallery Card fixture marker is missing: {marker}")
    card = (source / "crates/surface-material/src/card.rs").read_text()
    require("clip_rounded_descendant_paint(shape::MEDIUM.top_left" in card,
            "Card medium-corner descendant paint clip marker is missing")
    return config, source


def bounds(frame, stable_id):
    measured = layout(frame, stable_id)
    return {"bounds": measured["bounds"], "clip": measured["clip"]}


def pixel(path, point):
    with Image.open(path) as image:
        x, y = (int(math.floor(value)) for value in point)
        require(0 <= x < image.width and 0 <= y < image.height,
                f"pixel is outside screenshot: {point}")
        return list(image.convert("RGBA").getpixel((x, y)))


def capture_state(app, plan, windows, name):
    frame = settle(app)
    geometry = {"viewport": frame["layout"]["viewport"],
                "page": bounds(frame, PAGE), "scroll": bounds(frame, SCROLL),
                "cards_group": bounds(frame, CARDS), "focused": frame["interaction"]["focused"]}
    for stable_id, spec in SPECS.items():
        card = bounds(frame, stable_id)
        media = bounds(frame, spec["media"])
        require(abs(card["bounds"]["width"] - 288.) <= 0.5,
                f"Card slot width differs for {stable_id}: {card}")
        require(card["bounds"]["width"] <= card["clip"]["width"] + 0.5
                and card["bounds"]["height"] <= card["clip"]["height"] + 0.5,
                f"Card is clipped in this state: {stable_id}: {card}")
        overlap_w = max(0., min(card["bounds"]["x"] + card["bounds"]["width"],
                                card["clip"]["x"] + card["clip"]["width"])
                        - max(card["bounds"]["x"], card["clip"]["x"]))
        overlap_h = max(0., min(card["bounds"]["y"] + card["bounds"]["height"],
                                card["clip"]["y"] + card["clip"]["height"])
                        - max(card["bounds"]["y"], card["clip"]["y"]))
        geometry[stable_id] = {"card": card, "media": media,
                               "visible_fraction": overlap_w * overlap_h /
                               (card["bounds"]["width"] * card["bounds"]["height"]),
                               "role": node(frame, stable_id).get("role"),
                               "name": node(frame, stable_id).get("name"),
                               "checked": node(frame, stable_id).get("checked"),
                               "description": node(frame, f"{stable_id}-description").get("text")}
    shot = capture(app, plan, name, frame=frame)
    require(app.proc.poll() is None, f"Gallery exited during {name}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"Gallery has a visible window during {name}")
    windows[name] = count
    (plan.out / f"{name}.geometry.json").write_text(json.dumps(
        geometry, ensure_ascii=False, indent=2, sort_keys=True) + "\n")
    return {"geometry": geometry, "capture": shot, "frame": frame}


def visible_probe(frame, state, image_path, profile_name, target_ids=None):
    background = pixel(image_path, (2., 2.))
    result = {}
    for stable_id, spec in SPECS.items():
        if target_ids is not None and stable_id not in target_ids:
            continue
        measured = state["geometry"][stable_id]
        card = measured["card"]["bounds"]
        media = measured["media"]["bounds"]
        center = (media["x"] + media["width"] * 0.5,
                  media["y"] + media["height"] * 0.5)
        center_pixel = pixel(image_path, center)
        require(center_pixel != background,
                f"media center is hidden for {stable_id}: {center_pixel}")
        corner = (card["x"] + card["width"] - 1., card["y"] + 1.)
        outside = (card["x"] + card["width"] + 4., media["y"] + 1.)
        for label, point in (("media center", center), ("rounded corner", corner),
                             ("outside clip", outside)):
            require(0. <= point[0] < image_width(image_path)
                    and 0. <= point[1] < image_height(image_path),
                    f"{label} for {stable_id} is outside screenshot: {point}")
        rounded_pixel = pixel(image_path, corner)
        overflow_pixel = pixel(image_path, outside)
        require(rounded_pixel == background,
                f"rounded top-right card corner shows raster for {stable_id}: {rounded_pixel}, {background}")
        require(overflow_pixel == background,
                f"raster overflow escapes card clip for {stable_id}: {overflow_pixel}, {background}")
        asset_probe = None
        if spec["asset"] == "probe":
            # The sample lies well inside the probe's opaque yellow quadrant.
            yellow_point = (media["x"] + media["width"] * 0.625,
                            media["y"] + media["height"] * 0.75)
            yellow_pixel = pixel(image_path, yellow_point)
            require(yellow_pixel[:3] == [250, 205, 41],
                    f"synthetic probe yellow differs: {yellow_pixel}")
            orange_point = (card["x"] + card["width"] - 10., card["y"] + 10.)
            orange_pixel = pixel(image_path, orange_point)
            require(orange_pixel[:3] == [255, 167, 16],
                    f"probe did not paint at rounded corner before clipping: {orange_pixel}")
            asset_probe = {"yellow": yellow_pixel, "rounded_source": orange_pixel}
        result[stable_id] = {"media_center": center, "media_center_rgba": center_pixel,
                             "card_corner": corner, "card_corner_rgba": rounded_pixel,
                             "outside_clip": outside, "outside_clip_rgba": overflow_pixel,
                             "page_background_rgba": background, "probe": asset_probe}
    return result


def image_width(path):
    with Image.open(path) as image:
        return image.width


def image_height(path):
    with Image.open(path) as image:
        return image.height


def diff_pixels(before_path, after_path, rect):
    with Image.open(before_path) as before_image, Image.open(after_path) as after_image:
        before, after = before_image.convert("RGBA"), after_image.convert("RGBA")
        require(before.size == after.size, "state screenshots have different sizes")
        left = max(0, int(math.floor(rect["x"])))
        top = max(0, int(math.floor(rect["y"])))
        right = min(before.width, int(math.ceil(rect["x"] + rect["width"])))
        bottom = min(before.height, int(math.ceil(rect["y"] + rect["height"])))
        return sum(before.getpixel((x, y)) != after.getpixel((x, y))
                   for y in range(top, bottom) for x in range(left, right))


def run_profile(config, profile_name, repeat, output):
    profile = PROFILES[profile_name]
    width, height = profile["size"]
    folder = output / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder,
                           logs=output / "logs")
    windows = {}
    with launch(plan, f"q111-{repeat}-{profile_name}", width, height) as app:
        count = onscreen_windows(app.proc.pid)
        require(count == 0, "Gallery opened a visible window")
        windows["ready"] = count
        activate(app, SECTION)
        frame = activate(app, OPEN)
        for control, expected in ((THEME, profile["dark"]),
                                  (DIRECTION, profile["rtl"]),
                                  (LARGE, profile["large"])):
            item = node(frame, control)
            if item.get("selected", item.get("checked")) is not expected:
                frame = activate(app, control)
            item = node(frame, control)
            require(item.get("selected", item.get("checked")) is expected,
                    f"profile setting differs for {control}")

        focus_trace = focus_by_tab(app, "card-artwork-filled-independent-action", limit=128)
        frame = settle(app)
        require(focused(frame) == "card-artwork-filled-independent-action",
                "Tab did not reveal the Filled independent action")
        states = {}
        initial = capture_state(app, plan, windows, "cards-initial")
        states["initial"] = initial
        initial["pixel_readback"] = visible_probe(
            initial["frame"], initial, folder / initial["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {FILLED},
        )
        initial["focus_trace"] = focus_trace
        if repeat == 1:
            checkpoint = {
                "source_commit": config["source_commit"],
                "source_tree": config["source_tree"],
                "source_parent": config["source_parent"],
                "profile": profile_name,
                "state": {key: value for key, value in initial.items() if key != "frame"},
                "window_samples": windows.copy(),
            }
            checkpoint_name = "first-capture.json" if profile["size"][0] > 320 else \
                "first-capture-compact.json"
            (output / checkpoint_name).write_text(json.dumps(
                checkpoint, ensure_ascii=False, indent=2, sort_keys=True) + "\n")
        require(initial["geometry"][OUTLINED]["checked"] is True,
                "Outlined card did not start selected")

        filled_name = node(initial["frame"], "card-artwork-filled-independent-action").get("name")
        require(filled_name == "查看色彩", f"Filled independent action name differs: {filled_name}")
        activate(app, "card-artwork-filled-independent-action")
        frame = settle(app)
        require(node(frame, "card-artwork-filled-independent-action").get("name") == "已查看",
                "Filled independent action did not update its accessible name")
        filled = capture_state(app, plan, windows, "filled-independent-action")
        filled["pixel_readback"] = visible_probe(
            filled["frame"], filled, folder / filled["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {FILLED},
        )
        require(diff_pixels(folder / initial["capture"]["name"],
                            folder / filled["capture"]["name"],
                            initial["geometry"][FILLED]["card"]["bounds"]) > 0,
                "Filled independent action did not change visible card pixels")
        states["filled_action"] = filled

        elevated_trace = focus_by_tab(app, ELEVATED, limit=128)
        frame = settle(app)
        require(focused(frame) == ELEVATED, "Tab did not reveal the Elevated card")
        elevated_rest = capture_state(app, plan, windows, "elevated-rest")
        elevated_rest["pixel_readback"] = visible_probe(
            elevated_rest["frame"], elevated_rest,
            folder / elevated_rest["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {ELEVATED},
        )
        elevated_rest["focus_trace"] = elevated_trace
        elevated_name = node(elevated_rest["frame"], ELEVATED).get("name")
        require(elevated_name == "紐西蘭上空，開啟地球影像",
                f"Elevated action name differs: {elevated_name}")
        require(node(elevated_rest["frame"], f"{ELEVATED}-description").get("text")
                == "紐西蘭上空 · NASA", "Elevated supporting text differs before action")
        activate(app, ELEVATED)
        frame = settle(app)
        require(node(frame, f"{ELEVATED}-description").get("text") == "已開啟紐西蘭影像",
                "Elevated action did not update the supporting text")
        elevated = capture_state(app, plan, windows, "elevated-action")
        elevated["pixel_readback"] = visible_probe(
            elevated["frame"], elevated, folder / elevated["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {ELEVATED},
        )
        require(diff_pixels(folder / elevated_rest["capture"]["name"],
                            folder / elevated["capture"]["name"],
                            elevated_rest["geometry"][ELEVATED]["card"]["bounds"]) > 0,
                "Elevated action did not change visible card pixels")
        states["elevated_action"] = elevated
        states["elevated_rest"] = elevated_rest
        require(elevated_rest["pixel_readback"][ELEVATED]["media_center_rgba"]
                == elevated["pixel_readback"][ELEVATED]["media_center_rgba"],
                "Elevated action changed the image center")

        outlined_trace = focus_by_tab(app, OUTLINED, limit=128)
        frame = settle(app)
        require(focused(frame) == OUTLINED, "Tab did not reveal the Outlined card")
        outlined_rest = capture_state(app, plan, windows, "outlined-rest")
        outlined_rest["pixel_readback"] = visible_probe(
            outlined_rest["frame"], outlined_rest,
            folder / outlined_rest["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {OUTLINED},
        )
        outlined_rest["focus_trace"] = outlined_trace
        outlined = outlined_rest["frame"]
        require(node(outlined, OUTLINED).get("name") == "藍色彈珠，選取卡片",
                "Outlined toggle name differs")
        require(node(outlined, OUTLINED).get("checked") is True,
                "Outlined toggle was not selected before activation")
        activate(app, OUTLINED)
        frame = settle(app)
        require(node(frame, OUTLINED).get("checked") is False,
                "Outlined toggle did not clear its selected state")
        require(node(frame, f"{OUTLINED}-description").get("text") == "藍色彈珠 · NASA",
                "Outlined toggle did not update its supporting text")
        if focused(frame) != OUTLINED:
            outline_return_trace = focus_by_tab(app, OUTLINED, limit=128)
            frame = settle(app)
            require(focused(frame) == OUTLINED,
                    "keyboard did not keep the Outlined card in view after toggle")
        else:
            outline_return_trace = []
        unselected = capture_state(app, plan, windows, "outlined-unselected")
        unselected["pixel_readback"] = visible_probe(
            unselected["frame"], unselected, folder / unselected["capture"]["name"], profile_name,
            target_ids=None if profile["size"][0] > 320 else {OUTLINED},
        )
        unselected["focus_trace"] = outline_return_trace
        require(diff_pixels(folder / outlined_rest["capture"]["name"],
                            folder / unselected["capture"]["name"],
                            outlined_rest["geometry"][OUTLINED]["card"]["bounds"]) > 0,
                "Outlined toggle state did not change visible card pixels")
        states["outlined_toggle_off"] = unselected
        states["outlined_rest"] = outlined_rest
        require(outlined_rest["pixel_readback"][OUTLINED]["media_center_rgba"]
                == unselected["pixel_readback"][OUTLINED]["media_center_rgba"],
                "Outlined toggle changed the image center")

        require(initial["pixel_readback"][FILLED]["media_center_rgba"]
                == filled["pixel_readback"][FILLED]["media_center_rgba"],
                "Filled independent action changed the image center")
        require(app.proc.poll() is None, "Gallery exited before completion")
        windows["complete"] = onscreen_windows(app.proc.pid)
        require(windows["complete"] == 0, "Gallery opened a visible window before exit")
    return {"profile": profile_name, "viewport": [width, height],
            "dark": profile["dark"], "rtl": profile["rtl"],
            "text_scale": 2 if profile["large"] else 1,
            "window_samples": windows,
            "states": {name: {key: value for key, value in state.items() if key != "frame"}
                       for name, state in states.items()}}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    parser.add_argument("config_sha")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    config, _ = config_inputs(args.config, args.config_sha)
    output = args.output.resolve()
    require(output.is_relative_to(Path("/tmp").resolve()) and not output.exists(),
            "choose a fresh output directory under /tmp")
    output.mkdir(mode=0o700)
    (output / "logs").mkdir()
    runs = {str(repeat): {name: run_profile(config, name, repeat, output)
                          for name in PROFILES} for repeat in (1, 2)}
    report = {key: config[key] for key in (
        "source_commit", "source_tree", "source_parent", "source_manifest_sha256",
        "binary_manifest_sha256",
    )}
    report["runs"] = runs
    (output / "report.json").write_text(json.dumps(report, ensure_ascii=False,
                                                     indent=2, sort_keys=True) + "\n")
    (output / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(output).as_posix()}\n"
        for path in sorted(output.rglob("*")) if path.is_file()))
    print(digest(output / "SHA256SUMS"))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Capture rounded Carousel artwork and native Gallery behavior."""
import argparse
import json
import math
from pathlib import Path
import subprocess
import time
from types import SimpleNamespace

from PIL import Image
from gallery_transport import require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import activate, capture, find, focused, key, layout, node, settle
from window_check import onscreen_windows

SECTION = "section-1"
SHOW = "carousel-demo-show"
ARTWORK_TOGGLE = "carousel-artwork-toggle"
PAGINATION_TOGGLE = "carousel-show-pagination"
NEXT = "carousel-hero-next"
CARD = "carousel-card-{}"
ART = "carousel-artwork-{}"
CORNER_LABEL = "carousel-artwork-corner-{}"
POSITION = "carousel-position"
STATUS = "carousel-selection"
TRACK = "carousel-track"
SCROLL = "carousel-demo-scroll"
HERO = "carousel-hero-center"
FULL = "carousel-full-screen"
UNCONTAINED = "carousel-uncontained"
COUNT = 12
PROFILES = {
    "wide-light-hero-center": {
        "size": (960, 804), "dark": False, "rtl": False, "large": False,
        "variant": HERO,
    },
    "compact-dark-rtl-200-full-screen": {
        "size": (320, 960), "dark": True, "rtl": True, "large": True,
        "variant": FULL,
    },
}
TRANSPORTS = {"Page.screenshot", "CLI", "MCP"}


def check_source(config):
    source = Path(config["source"]).resolve(strict=True)

    def git(*args):
        return subprocess.check_output(
            ["git", "--no-optional-locks", "-C", str(source), *args],
            text=True,
        ).strip()

    require(git("rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
            == [config["source_commit"], config["source_tree"], config["source_parent"]],
            "source revision differs")
    require(len(git("ls-tree", "-r", "--name-only", "HEAD").splitlines())
            == config["source_files"] and not git("status", "--porcelain", "--untracked-files=all"),
            "source inventory or clean status differs")
    demo = (source / "examples/material-gallery/src/carousel_demo.rs").read_text()
    material = (source / "crates/surface-material/src/carousel.rs").read_text()
    require(all(marker in demo for marker in (
        '"carousel-artwork-toggle"', "carousel-artwork-corner-", "Asset::Probe",
        "Asset::Earth", "Asset::Poster", "CarouselEvent::Artwork",
        '"carousel-position"', '"carousel-selection"',
    )), "Gallery artwork fixtures or stable IDs differ")
    require(all(marker in material for marker in (
        ".clip_rounded_paint(shape::EXTRA_LARGE.top_left)",
        "kind != CarouselKind::FullScreen", ".focus_outline_from_parent()",
        ".focus_color(self.colors.primary)",
    )), "rounded artwork, square Full Screen, or focus overlay source differs")
    return source


def config_inputs(path, config_sha):
    path = Path(path).resolve(strict=True)
    require(digest(path) == config_sha, "config digest differs")
    config = json.loads(path.read_text())
    required = {
        "source", "source_commit", "source_tree", "source_parent", "source_files",
        "source_manifest", "source_manifest_sha256", "build", "build_complete_sha256",
        "stock_manifest", "stock_manifest_sha256", "binary_manifest",
        "binary_manifest_sha256", "binary_sha256",
    }
    require(set(config) == required, "config fields differ")
    source_manifest = Path(config["source_manifest"]).resolve(strict=True)
    require(digest(source_manifest) == config["source_manifest_sha256"]
            and len(source_manifest.read_text().splitlines()) == config["source_files"],
            "source manifest differs")
    build = Path(config["build"]).resolve(strict=True)
    marker = build / "BUILD-COMPLETE"
    require(digest(marker) == config["build_complete_sha256"]
            and marker.read_text().splitlines()
            == [config["source_tree"], config["source_manifest_sha256"]],
            "BUILD-COMPLETE differs")
    stock = Path(config["stock_manifest"]).resolve(strict=True)
    require(stock == build / "stock.sha256"
            and digest(stock) == config["stock_manifest_sha256"],
            "stock manifest differs")
    binary_manifest = Path(config["binary_manifest"]).resolve(strict=True)
    require(binary_manifest == build / "native" / "SHA256SUMS"
            and digest(binary_manifest) == config["binary_manifest_sha256"],
            "native manifest differs")
    binaries = {}
    for row in binary_manifest.read_text().splitlines():
        checksum, name = row.split("  ", 1)
        binary = binary_manifest.parent / name
        require(name in {"surface-material-gallery", "surface-devtools"}
                and binary.is_file() and not binary.is_symlink()
                and digest(binary) == checksum, f"binary differs: {name}")
        binaries[name] = checksum
    require(binaries == config["binary_sha256"], "binary hashes differ from config")
    source = check_source(config)
    return config, source


def wait_windows(app, windows, tag):
    require(app.proc.poll() is None, f"Gallery exited during {tag}")
    count = onscreen_windows(app.proc.pid)
    require(count == 0, f"Gallery has a visible window during {tag}")
    windows[tag] = count


def bounds(frame, stable_id):
    result = layout(frame, stable_id)
    return {"bounds": result["bounds"], "clip": result["clip"]}


def intersection_fraction(box):
    b, c = box["bounds"], box["clip"]
    left, top = max(b["x"], c["x"]), max(b["y"], c["y"])
    right = min(b["x"] + b["width"], c["x"] + c["width"])
    bottom = min(b["y"] + b["height"], c["y"] + c["height"])
    area = max(0., right - left) * max(0., bottom - top)
    full = b["width"] * b["height"]
    return area / full if full else 0.


def screenshot_rgb(path, point):
    with Image.open(path) as image:
        x, y = (int(math.floor(value)) for value in point)
        require(0 <= x < image.width and 0 <= y < image.height,
                f"pixel point outside screenshot: {point}")
        return list(image.convert("RGBA").getpixel((x, y)))


def perimeter_change_counts(before_path, after_path, box, band=3):
    """Count changed pixels in the centered perimeter bands of a card."""
    with Image.open(before_path) as before_image, Image.open(after_path) as after_image:
        before = before_image.convert("RGBA")
        after = after_image.convert("RGBA")
        require(before.size == after.size, "focus frames have different screenshot sizes")
        width, height = before.size
        x0 = max(0, int(math.floor(box["x"])))
        y0 = max(0, int(math.floor(box["y"])))
        x1 = min(width, int(math.ceil(box["x"] + box["width"])))
        y1 = min(height, int(math.ceil(box["y"] + box["height"])))
        inset_x = max(1, int((x1 - x0) * 0.25))
        inset_y = max(1, int((y1 - y0) * 0.25))
        strips = {
            "top": (x0 + inset_x, y0, x1 - inset_x, min(y1, y0 + band)),
            "right": (max(x0, x1 - band), y0 + inset_y, x1, y1 - inset_y),
            "bottom": (x0 + inset_x, max(y0, y1 - band), x1 - inset_x, y1),
            "left": (x0, y0 + inset_y, min(x1, x0 + band), y1 - inset_y),
        }
        counts = {}
        for edge, (left, top, right, bottom) in strips.items():
            changed = sum(
                before.getpixel((x, y)) != after.getpixel((x, y))
                for y in range(top, bottom) for x in range(left, right)
            )
            counts[edge] = {"changed_pixels": changed,
                            "sampled_pixels": max(0, right - left) * max(0, bottom - top)}
        return counts


def scene_geometry(frame, index=0):
    card_id, art_id = CARD.format(index), ART.format(index)
    track_id = "carousel-track-with-controls" if find(frame, "carousel-hero-prev")[1] else TRACK
    scroll = layout(frame, SCROLL)
    style = node(frame, SCROLL).get("style", {})
    return {
        "viewport": frame["layout"]["viewport"],
        "track_id": track_id,
        "track": bounds(frame, track_id),
        "scroll_root": scroll,
        "scroll_offsets": {axis: style.get(axis) for axis in ("scroll_x", "scroll_y")},
        "card": bounds(frame, card_id),
        "artwork": bounds(frame, art_id) if any(
            item.get("stable_id") == art_id for item in frame["dom"]["nodes"]
        ) else None,
        "focused": focused(frame),
    }


def card_name(frame, index):
    result = node(frame, CARD.format(index))
    require(result.get("role", "").lower() == "button",
            f"card {index} is not a button")
    require(result.get("name"), f"card {index} has no accessible name")
    return result["name"]


def capture_state(app, plan, windows, name, index=0):
    frame = settle(app)
    geometry = scene_geometry(frame, index)
    shot = capture(app, plan, name, frame=frame)
    wait_windows(app, windows, name)
    return {"geometry": geometry, "capture": shot}


def art_probe(frame, image_path, profile_name):
    art = layout(frame, ART.format(0))["bounds"]
    card = layout(frame, CARD.format(0))["bounds"]
    ratio = art["width"] / art["height"]
    visible_source_width = min(96., 48. * ratio)
    source_left = (96. - visible_source_width) / 2.
    crop_confirmed = source_left > 23. and source_left + visible_source_width < 72.
    if profile_name == "compact-dark-rtl-200-full-screen":
        require(crop_confirmed,
                f"Full Screen did not center-crop the probe edge bands: {art}")
    source_points = ((36., 12.), (60., 12.), (36., 36.), (60., 36.))
    names = ("green_top_left", "blue_top_right", "red_alpha_bottom_left",
             "yellow_bottom_right")
    points = {
        name: (art["x"] + ((sx - source_left) / visible_source_width) * art["width"],
               art["y"] + sy / 48. * art["height"])
        for name, (sx, sy) in zip(names, source_points)
    }
    pixels = {name: screenshot_rgb(image_path, point) for name, point in points.items()}
    require(pixels["green_top_left"][:3] == [19, 190, 82],
            f"center crop did not expose green quadrant: {pixels}")
    require(pixels["blue_top_right"][:3] == [27, 91, 238],
            f"center crop did not expose blue quadrant: {pixels}")
    require(pixels["yellow_bottom_right"][:3] == [250, 205, 41],
            f"center crop did not expose yellow quadrant: {pixels}")
    surface = node(frame, ART.format(0))["style"].get("background")
    require(isinstance(surface, list) and len(surface) == 4,
            "probe background surface color is unavailable")
    red = [239, 23, 64]
    alpha_pixel = pixels["red_alpha_bottom_left"]
    require(alpha_pixel[3] == 255
            and all(min(src, bg) <= actual <= max(src, bg)
                    for src, bg, actual in zip(red, surface[:3], alpha_pixel[:3]))
            and alpha_pixel[:3] not in (red, surface[:3]),
            "translucent red patch did not blend with its raster background")
    return {"artwork_bounds": art, "card_bounds": card, "ratio": ratio,
            "source_crop_x": [source_left, source_left + visible_source_width],
            "crop_confirmed": crop_confirmed, "surface_rgba": surface,
            "points": points,
            "pixels": pixels, "discarded_source_bands": [[231, 32, 176], [255, 167, 16]]}


def run_profile(config, profile_name, repeat, root):
    profile = PROFILES[profile_name]
    width, height = profile["size"]
    folder = root / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder,
                           logs=root / "logs")
    windows = {}
    with launch(plan, f"q110-{repeat}-{profile_name}", width, height) as app:
        wait_windows(app, windows, "ready")
        activate(app, SECTION)
        activate(app, SHOW)
        frame = settle(app)
        frame = activate(app, profile["variant"])
        for control, expected in (("carousel-theme", profile["dark"]),
                                  ("carousel-direction", profile["rtl"]),
                                  ("carousel-large-text", profile["large"])):
            item = node(frame, control)
            if item.get("selected", item.get("checked")) is not expected:
                frame = activate(app, control)
            item = node(frame, control)
            require(item.get("selected", item.get("checked")) is expected,
                    f"profile option did not match: {control}")
        frame = activate(app, PAGINATION_TOGGLE)
        require(node(frame, PAGINATION_TOGGLE).get("selected",
                node(frame, PAGINATION_TOGGLE).get("checked")) is True,
                "pagination fixture did not expose all 12 artwork items")
        require(node(frame, profile["variant"]).get("selected",
                node(frame, profile["variant"]).get("checked")) is True,
                "requested Carousel layout did not select")
        require(node(frame, POSITION).get("text") == "1 / 12",
                "Carousel did not start on item 1")

        scene = capture_state(app, plan, windows, "scene-no-photo")
        activate(app, ARTWORK_TOGGLE)
        frame = settle(app)
        require(node(frame, ARTWORK_TOGGLE).get("selected",
                node(frame, ARTWORK_TOGGLE).get("checked")) is True,
                "photo control did not turn on")
        require(node(frame, ART.format(0)).get("role", "").lower() == "group",
                "photo artwork node is missing")
        probe = capture_state(app, plan, windows, "photo-probe")
        probe["crop_alpha"] = art_probe(
            frame, folder / probe["capture"]["name"], profile_name
        )

        if profile["variant"] == HERO:
            # Rounded-corner parity uses relative coordinates in each frame.
            scene_box = scene["geometry"]["card"]["bounds"]
            photo_box = probe["geometry"]["card"]["bounds"]
            corner_names = ("top_right", "bottom_left", "bottom_right")
            fractions = {"top_right": (0.98, 0.02),
                         "bottom_left": (0.02, 0.98),
                         "bottom_right": (0.98, 0.98)}
            corner_pixels = {}
            for corner, (fx, fy) in fractions.items():
                scene_point = (scene_box["x"] + fx * scene_box["width"],
                               scene_box["y"] + fy * scene_box["height"])
                photo_point = (photo_box["x"] + fx * photo_box["width"],
                               photo_box["y"] + fy * photo_box["height"])
                scene_pixel = screenshot_rgb(folder / scene["capture"]["name"], scene_point)
                photo_pixel = screenshot_rgb(folder / probe["capture"]["name"], photo_point)
                require(photo_pixel == scene_pixel,
                        f"rounded Hero Center corner changed under photo: {corner}")
                corner_pixels[corner] = {"scene": scene_pixel, "photo": photo_pixel}
            probe["rounded_corner_parity"] = corner_pixels

            action_name = card_name(frame, 0)
            require(action_name == "山野，第 1 張，共 12 張",
                    f"item 0 action name differs: {action_name}")
            activate(app, CARD.format(0))
            frame = settle(app)
            require(node(frame, STATUS).get("text") == "已選取山野",
                    "named card action did not update Gallery status")
            action = capture_state(app, plan, windows, "card-0-activated")
            action["action"] = {"stable_id": CARD.format(0), "name": action_name,
                                "role": "button", "status": "已選取山野"}

            photo_items = {}
            focus = None
            for index, expected_name in ((1, "海灣，第 2 張，共 12 張"),
                                         (2, "森林，第 3 張，共 12 張")):
                frame = activate(app, NEXT)
                require(node(frame, POSITION).get("text") == f"{index + 1} / 12",
                        f"Hero next did not reach photo item {index}")
                name = card_name(frame, index)
                require(name == expected_name, f"photo item {index} accessible name differs")
                require(node(frame, ART.format(index)).get("role", "").lower() == "group",
                        f"photo item {index} artwork node is missing")
                photo = capture_state(app, plan, windows, f"photo-index-{index}", index)
                photo_items[str(index)] = {"name": name, "state": photo}
                if index == 1:
                    # Blue Marble has no corner label, so every edge midpoint
                    # can test the real focus stroke over opaque photo pixels.
                    neutral_trace = focus_by_tab(app, NEXT, limit=128)
                    frame = settle(app)
                    require(focused(frame) == NEXT,
                            "could not move the resting focus away from photo card 1")
                    photo_rest = capture_state(app, plan, windows,
                                               "photo-index-1-unfocused", 1)
                    focus_trace = focus_by_tab(app, CARD.format(1), limit=128)
                    frame = settle(app)
                    require(focused(frame) == CARD.format(1),
                            "keyboard did not focus photo card 1")
                    require(node(frame, POSITION).get("text") == "2 / 12",
                            "focus changed the active photo item")
                    focus = capture_state(app, plan, windows,
                                          "photo-index-1-focused", 1)
                    focus_box = focus["geometry"]["card"]["bounds"]
                    base_box = photo_rest["geometry"]["card"]["bounds"]
                    require(base_box == focus_box,
                            "photo focus moved the card bounds")
                    changed_edges = perimeter_change_counts(
                        folder / photo_rest["capture"]["name"],
                        folder / focus["capture"]["name"], base_box,
                    )
                    require(all(edge["changed_pixels"] >= 100
                                for edge in changed_edges.values()),
                            f"photo focus stroke is not visible on all four edge bands: {changed_edges}")
                    before_center = screenshot_rgb(
                        folder / photo_rest["capture"]["name"],
                        (base_box["x"] + 0.5 * base_box["width"],
                         base_box["y"] + 0.5 * base_box["height"]),
                    )
                    after_center = screenshot_rgb(
                        folder / focus["capture"]["name"],
                        (focus_box["x"] + 0.5 * focus_box["width"],
                         focus_box["y"] + 0.5 * focus_box["height"]),
                    )
                    require(before_center == after_center,
                            "focus overlay changed center photo pixels")
                    focus["neutral_focus_trace"] = neutral_trace
                    focus["focus_trace"] = focus_trace
                    focus["edge_deltas"] = changed_edges
                    focus["center_before"] = before_center
                    focus["center_after"] = after_center
                    photo_items[str(index)]["focus"] = focus
            action["other_photo_assets"] = photo_items
            action["focus_over_photo"] = focus
            frame = activate(app, UNCONTAINED)
            card = bounds(frame, CARD.format(1))
            fraction = intersection_fraction(card)
            if 0. < fraction < 1.:
                optional = {"status": "observed", "card": card,
                            "visible_fraction": fraction,
                            "track_clip": bounds(frame, TRACK)["clip"]}
            else:
                optional = {"status": "not-observed", "card": card,
                            "visible_fraction": fraction,
                            "track_clip": bounds(frame, TRACK)["clip"]}
            action["uncontained_geometry"] = optional
        else:
            # Full Screen has square corners. Avoid the photo label at top-left.
            scene_box = scene["geometry"]["card"]["clip"]
            box = probe["geometry"]["card"]["clip"]
            require(scene_box == box,
                    "Full Screen visible clip changed after enabling artwork")
            corners = ((0.98, 0.02), (0.02, 0.98), (0.98, 0.98))
            pixels = []
            scene_clip = scene_box
            photo_clip = box
            for fx, fy in corners:
                scene_point = (scene_box["x"] + fx * scene_box["width"],
                               scene_box["y"] + fy * scene_box["height"])
                photo_point = (box["x"] + fx * box["width"],
                               box["y"] + fy * box["height"])
                for point, clip in ((scene_point, scene_clip), (photo_point, photo_clip)):
                    require(clip["x"] <= point[0] < clip["x"] + clip["width"]
                            and clip["y"] <= point[1] < clip["y"] + clip["height"],
                            f"Full Screen corner {point} is outside visible clip {clip}; "
                            f"card={box}, scene_clip={scene_clip}")
                before = screenshot_rgb(folder / scene["capture"]["name"], scene_point)
                pixel = screenshot_rgb(folder / probe["capture"]["name"], photo_point)
                require(pixel != before,
                        "Full Screen photo did not reach its square corner")
                pixels.append({"fraction": [fx, fy], "scene_rgba": before,
                               "photo_rgba": pixel})
            probe["square_corner_pixels"] = pixels
            action_name = card_name(frame, 0)
            require(action_name == "山野，第 1 張，共 12 張",
                    f"item 0 action name differs: {action_name}")
            activate(app, CARD.format(0))
            frame = settle(app)
            require(node(frame, STATUS).get("text") == "已選取山野",
                    "named card action did not update Gallery status")
            action = capture_state(app, plan, windows, "card-0-activated")
            action["action"] = {"stable_id": CARD.format(0), "name": action_name,
                                "role": "button", "status": "已選取山野"}
        wait_windows(app, windows, "complete")
    require(app.proc.returncode is not None, "Gallery process did not exit")
    return {"profile": profile_name, "viewport": [width, height], "dark": profile["dark"],
            "rtl": profile["rtl"], "text_scale": 2 if profile["large"] else 1,
            "window_samples": windows,
            "states": {"scene": scene, "probe": probe, "action": action,
                       **({"focus": focus} if profile["variant"] == HERO else {})}}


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
    report = {"source_commit": config["source_commit"], "source_tree": config["source_tree"],
              "source_parent": config["source_parent"],
              "source_manifest_sha256": config["source_manifest_sha256"],
              "binary_manifest_sha256": config["binary_manifest_sha256"],
              "runs": runs}
    (output / "report.json").write_text(json.dumps(report, ensure_ascii=False,
                                                     indent=2, sort_keys=True) + "\n")
    (output / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(output).as_posix()}\n"
        for path in sorted(output.rglob("*")) if path.is_file()))
    print(digest(output / "SHA256SUMS"))


if __name__ == "__main__":
    main()

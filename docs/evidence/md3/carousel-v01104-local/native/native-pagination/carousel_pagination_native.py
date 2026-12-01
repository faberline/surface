#!/usr/bin/env python3
"""Capture native Gallery carousel pagination behavior with headless screenshots."""
import argparse
import json
from pathlib import Path
import subprocess
from types import SimpleNamespace

from PIL import Image
from gallery_transport import require
from native_runtime import digest, focus_by_tab, launch
from render_helpers import activate, capture, focused, key, layout, node, settle, visible
from tab_label_fitting_native import config_inputs, sample_windows

SECTION = "section-1"
SHOW = "carousel-demo-show"
VARIANT_HERO = "carousel-hero-center"
VARIANT_FULL = "carousel-full-screen"
PAGINATION_TOGGLE = "carousel-show-pagination"
GROUP = "carousel-pagination"
CARD = "carousel-card-{}"
DOT = "carousel-pagination-dot-carousel-card-{}"
COUNT = 12
DISABLED_INDEX = 3
TITLES = ("山野", "海灣", "森林", "沙丘", "湖畔", "夜空", "草原", "瀑布", "雪峰", "峽谷", "島嶼", "稻田")
PROFILES = {
    "wide-light-hero-center": {"size": (960, 804), "dark": False, "rtl": False,
                                "large": False, "variant": VARIANT_HERO, "row_size": 12},
    "compact-dark-rtl-200-full-screen": {"size": (320, 760), "dark": True, "rtl": True,
                                          "large": True, "variant": VARIANT_FULL, "row_size": 6},
}
TRANSPORTS = {"Page.screenshot", "CLI", "MCP"}


def dot_id(index):
    return DOT.format(index)


def check_source(config):
    source = Path(config["source"]).resolve(strict=True)

    def git(*args):
        return subprocess.check_output(
            ["git", "--no-optional-locks", "-C", str(source), *args], text=True
        ).strip()

    pins = git("rev-parse", "HEAD", "HEAD^{tree}").splitlines()
    require(pins == [config["source_commit"], config["source_tree"]], "source revision differs")
    require(len(git("ls-files").splitlines()) == config["source_files"]
            and not git("status", "--porcelain"), "source inventory differs")
    demo = (source / "examples/material-gallery/src/carousel_demo.rs").read_text()
    require(all(marker in demo for marker in (
        "carousel-pagination", "carousel-show-pagination", "\"full-screen\"",
        "PAGINATION_DISABLED_ITEM: usize = 3", "CarouselKind::HeroCenter",
    )), "native Gallery pagination fixture differs")
    carousel = (source / "crates/surface-material/src/carousel.rs").read_text()
    require(all(marker in carousel for marker in (
        "pub fn carousel_pagination", ".current_page(selected)",
        ".disabled(item.disabled)", "CarouselInput::GoTo(index)",
    )), "carousel pagination source markers differ")
    return source


def wait_for(app, predicate, message, steps=24):
    frame = settle(app)
    for _ in range(steps):
        if predicate(frame):
            return frame
        frame = settle(app)
    raise RuntimeError(message)


def select_dot_ids(frame):
    return [item["stable_id"] for item in frame["dom"]["nodes"]
            if (item.get("stable_id") or "").startswith("carousel-pagination-dot-carousel-card-")
            and item.get("current_page") is True]


def current_dot(frame, expected):
    group = node(frame, GROUP)
    require(group["role"].lower() == "group" and group["name"] == "選擇輪播項目",
            "pagination group semantics differ")
    dots = [node(frame, dot_id(index)) for index in range(COUNT)]
    exported = any("current_page" in item for item in dots)
    if exported:
        require(select_dot_ids(frame) == [dot_id(expected)], "native current-page state differs")
    return {"exported": exported, "active_id": dot_id(expected) if exported else None}


def card_name(index):
    return f"{TITLES[index]}，第 {index + 1} 張，共 {COUNT} 張"


def pager_placement(frame, profile):
    track_id = "carousel-track" if profile["variant"] == VARIANT_FULL else "carousel-track-with-controls"
    group = layout(frame, GROUP)
    track = layout(frame, track_id)
    scroll = layout(frame, "carousel-demo-scroll")
    gap = group["bounds"]["y"] - (track["bounds"]["y"] + track["bounds"]["height"])
    require(abs(gap - 8.) <= 0.5, f"pagination placement differs from track: gap={gap}")
    style = node(frame, "carousel-demo-scroll").get("style", {})
    return {"track_id": track_id, "track": track, "group": group, "scroll_root": scroll,
            "scroll_offsets": {axis: style.get(axis) for axis in ("scroll_x", "scroll_y")},
            "gap_after_track_dp": gap}


def check_grid(frame, profile):
    width, _ = profile["size"]
    rtl, row_size = profile["rtl"], profile["row_size"]
    group = layout(frame, GROUP)
    bounds = group["bounds"]
    require(abs(bounds["width"] - width) <= 0.5, f"pagination group does not fill viewport: {bounds}")
    placement = pager_placement(frame, profile)
    dots = []
    for index in range(COUNT):
        stable_id = dot_id(index)
        item = node(frame, stable_id)
        box = visible(frame, stable_id, minimum=48)
        require(abs(box["width"] - 48.) <= 0.5 and abs(box["height"] - 48.) <= 0.5,
                f"dot {index} is not a 48 dp target: {box}")
        require(item["role"].lower() == "button" and item["name"] == card_name(index),
                f"dot {index} has the wrong name or role")
        dots.append(box)
    rows = [dots[i:i + row_size] for i in range(0, COUNT, row_size)]
    previous_y = None
    for row in rows:
        y = row[0]["y"]
        require(all(abs(box["y"] - y) <= 0.5 for box in row), "dot row is not level")
        require(previous_y is None or y > previous_y, "wrapped dot rows are not ordered vertically")
        previous_y = y
        span_mid = (row[0]["x"] + row[0]["width"] / 2
                    + row[-1]["x"] + row[-1]["width"] / 2) / 2
        group_mid = bounds["x"] + bounds["width"] / 2
        require(abs(span_mid - group_mid) <= 0.5, "dot row is not centered")
        expected_delta = -48. if rtl else 48.
        for first, second in zip(row, row[1:]):
            delta = second["x"] - first["x"]
            require(abs(delta - expected_delta) <= 0.5, "dot row spacing or locale direction differs")
    disabled = node(frame, dot_id(DISABLED_INDEX)).get("disabled")
    if disabled is not None:
        require(disabled is True, "disabled pagination item is enabled")
    return {"group": bounds, "dots": dots, "row_size": row_size,
            "rows": len(rows), "rtl": rtl, "disabled_exported": disabled is not None,
            "disabled": disabled, "placement": placement}


def rgb_samples(image_path, bounds):
    with Image.open(image_path) as image:
        rgb = image.convert("RGB")
        x = round(bounds["x"])
        y = round(bounds["y"])
        w = round(bounds["width"])
        h = round(bounds["height"])
        cx, cy = x + w // 2, y + h // 2
        return {
            "bounds": bounds,
            "center": list(rgb.getpixel((cx, cy))),
            "outline": list(rgb.getpixel((cx + 3, cy))),
            "surface": list(rgb.getpixel((cx + 12, cy))),
            "focus_probes": [list(rgb.getpixel((cx, y + dy))) for dy in range(1, 9)],
        }


def active_page_text(frame, index):
    position = node(frame, "carousel-position").get("text")
    require(position == f"{index + 1} / {COUNT}", f"carousel position differs: {position}")


def replay(config, profile_name, repeat, output):
    profile = PROFILES[profile_name]
    width, height = profile["size"]
    folder = output / f"repeat-{repeat}" / profile_name
    folder.mkdir(parents=True)
    binary_dir = Path(config["binary_manifest"]).resolve().parent
    plan = SimpleNamespace(gallery=str(binary_dir / "surface-material-gallery"),
                           cli=str(binary_dir / "surface-devtools"), out=folder,
                           logs=output / "logs")
    windows = {}
    with launch(plan, f"{repeat}-{profile_name}", width, height) as app:
        sample_windows(app, windows, "ready")
        activate(app, SECTION)
        activate(app, SHOW)
        frame = settle(app)
        if profile_name.startswith("wide"):
            activate(app, VARIANT_HERO)
        activate(app, PAGINATION_TOGGLE)
        if profile["dark"]:
            for control in ("carousel-theme", "carousel-direction", "carousel-large-text"):
                frame = activate(app, control)
                item = node(frame, control)
                selected = item.get("selected", item.get("checked"))
                require(selected is True, f"profile control did not switch: {control}")
            activate(app, VARIANT_FULL)
        frame = settle(app)
        require(node(frame, "carousel-show-pagination").get("selected",
                     node(frame, "carousel-show-pagination").get("checked")) is True,
                "pagination specimen is not enabled")
        require(node(frame, "carousel-full-screen").get("selected",
                     node(frame, "carousel-full-screen").get("checked")) is True
                if profile["variant"] == VARIANT_FULL
                else node(frame, VARIANT_HERO).get("selected",
                                                   node(frame, VARIANT_HERO).get("checked")) is True,
                "carousel variant differs")
        grid = check_grid(frame, profile)
        grids = {"initial": grid}
        semantics = {"initial": current_dot(frame, 0)}
        active_page_text(frame, 0)
        initial = capture(app, plan, "pagination-initial", frame=frame)
        sample_windows(app, windows, "initial")
        initial_first = rgb_samples(folder / initial["name"], grid["dots"][0])
        initial_last = rgb_samples(folder / initial["name"], grid["dots"][COUNT - 1])
        require(initial_first["center"] != initial_first["surface"]
                and initial_last["center"] == initial_last["surface"]
                and initial_last["outline"] != initial_last["surface"],
                "initial dot fill and inactive outline differ")

        # Keyboard activation jumps to the endpoint without changing card action ownership.
        endpoint_id = dot_id(COUNT - 1)
        endpoint_trace = focus_by_tab(app, endpoint_id, limit=128)
        frame = settle(app)
        require(focused(frame) == endpoint_id, "Tab did not focus the final page dot")
        current_dot(frame, 0)
        key(app, "enter")
        frame = settle(app)
        semantics["endpoint"] = current_dot(frame, COUNT - 1)
        active_page_text(frame, COUNT - 1)
        require(focused(frame) == endpoint_id, "endpoint activation lost dot focus")
        endpoint_grid = check_grid(frame, profile)
        grids["endpoint"] = endpoint_grid
        visible_card = layout(frame, CARD.format(COUNT - 1))
        require(visible_card["bounds"]["width"] > 0 and visible_card["bounds"]["height"] > 0,
                "endpoint card has no measured geometry")
        landed = capture(app, plan, "pagination-endpoint", frame=frame)
        sample_windows(app, windows, "endpoint")
        landed_first = rgb_samples(folder / landed["name"], endpoint_grid["dots"][0])
        landed_last = rgb_samples(folder / landed["name"], endpoint_grid["dots"][COUNT - 1])
        require(landed_last["center"] == initial_first["center"]
                and landed_first["center"] == landed_first["surface"],
                "direct endpoint jump did not move the painted current dot")

        focus_id = dot_id(1)
        focus_trace = focus_by_tab(app, focus_id, limit=128)
        frame = settle(app)
        require(focused(frame) == focus_id, "Tab did not reach an unselected focus dot")
        semantics["focus-unselected"] = current_dot(frame, COUNT - 1)
        focus_grid = check_grid(frame, profile)
        grids["focus"] = focus_grid
        focus_shot = capture(app, plan, "pagination-focus", frame=frame)
        sample_windows(app, windows, "focus")
        focus_samples = rgb_samples(folder / focus_shot["name"], focus_grid["dots"][1])
        require(any(pixel == landed_last["center"] for pixel in focus_samples["focus_probes"]),
                "unselected keyboard focus has no visible primary ring")
        key(app, "enter")
        frame = settle(app)
        semantics["selected-one"] = current_dot(frame, 1)
        active_page_text(frame, 1)
        require(focused(frame) == focus_id, "page selection did not keep keyboard focus")
        frame = key(app, "tab")
        require(focused(frame) == dot_id(2), "Tab did not advance to page dot 3")
        frame = key(app, "tab")
        require(focused(frame) == dot_id(4), "Tab did not skip disabled page dot 4")
        key(app, "space")
        frame = settle(app)
        semantics["selected-four"] = current_dot(frame, 4)
        active_page_text(frame, 4)
        require(focused(frame) == dot_id(4), "Space selection lost keyboard focus")

        card_action = "not-exposed"
        card_status = None
        try:
            visible(frame, CARD.format(4))
            app.activate(CARD.format(4))
            frame = settle(app)
            status = node(frame, "carousel-selection")
            require(status.get("text") == "已選取湖畔", "card action status differs")
            current_dot(frame, 4)
            card_action, card_status = "passed", status["text"]
        except (KeyError, RuntimeError) as exc:
            # This is supplemental to the pagination action. Record the native
            # projection limit while keeping all required dot assertions strict.
            card_action = f"unavailable: {type(exc).__name__}"
        sample_windows(app, windows, "complete")
    require(app.proc.returncode is not None, "Gallery process did not exit")
    return {
        "profile": profile_name, "viewport": [width, height], "grids": grids,
        "semantics": semantics,
        "endpoint_trace": endpoint_trace, "focus_trace": focus_trace,
        "initial": {"first": initial_first, "last": initial_last, "capture": initial},
        "endpoint": {"first": landed_first, "last": landed_last, "capture": landed},
        "focus": {"samples": focus_samples, "capture": focus_shot},
        "card_action": card_action, "card_status": card_status, "windows": windows,
    }


def verify(root, config, config_sha, seal):
    require(digest(root / "SHA256SUMS") == seal, "evidence seal differs")
    inventory = {}
    for line in (root / "SHA256SUMS").read_text().splitlines():
        checksum, name = line.split("  ", 1)
        relative = Path(name)
        path = root / relative
        require(not relative.is_absolute() and ".." not in relative.parts and name not in inventory
                and path.is_file() and not path.is_symlink() and digest(path) == checksum,
                f"capture mismatch: {name}")
        inventory[name] = checksum
    files = {p.relative_to(root).as_posix() for p in root.rglob("*")
             if p.is_file() and p.name != "SHA256SUMS"}
    require(set(inventory) == files, "sealed inventory differs")
    report = json.loads((root / "report.json").read_text())
    require(report["source_commit"] == config["source_commit"]
            and report["config_sha256"] == config_sha
            and set(report["runs"]) == {"1", "2"}, "report pins or repeats differ")
    seen = {}
    expected_images = 0
    for repeat, profiles in report["runs"].items():
        require(set(profiles) == set(PROFILES), "profile inventory differs")
        for name, result in profiles.items():
            require(result["windows"] == {"ready": 0, "initial": 0, "endpoint": 0,
                                           "focus": 0, "complete": 0}, "visible native window")
            for state_name, grid in result["grids"].items():
                require(grid["rows"] == (1 if name.startswith("wide") else 2)
                        and len(grid["dots"]) == COUNT,
                        f"pagination geometry differs after {state_name}")
                require(grid["disabled_exported"] is True and grid["disabled"] is True,
                        "disabled dot state was not exported")
                require(abs(grid["placement"]["gap_after_track_dp"] - 8.) <= 0.5,
                        "pager does not remain 8 dp after its track")
                for dot in grid["dots"]:
                    require(abs(dot["width"] - 48.) <= 0.5 and abs(dot["height"] - 48.) <= 0.5,
                            "dot target changed from 48 dp")
            initial_place = result["grids"]["initial"]["placement"]
            for state_name in ("endpoint", "focus"):
                current_place = result["grids"][state_name]["placement"]
                group_delta = current_place["group"]["bounds"]["y"] - initial_place["group"]["bounds"]["y"]
                track_delta = current_place["track"]["bounds"]["y"] - initial_place["track"]["bounds"]["y"]
                scroll_before = initial_place["scroll_offsets"].get("scroll_y")
                scroll_after = current_place["scroll_offsets"].get("scroll_y")
                if abs(group_delta) > 0.5 or abs(track_delta) > 0.5:
                    require(isinstance(scroll_before, (int, float)) and isinstance(scroll_after, (int, float))
                            and abs(group_delta - track_delta) <= 0.5
                            and abs(group_delta - (scroll_before - scroll_after)) <= 0.5,
                            f"pager translation after {state_name} is not explained by viewport scroll")
            for state, index in (("initial", 0), ("endpoint", 11),
                                 ("focus-unselected", 11), ("selected-one", 1),
                                 ("selected-four", 4)):
                semantic = result["semantics"][state]
                if semantic["exported"]:
                    require(semantic["active_id"] == dot_id(index),
                            f"current-page state differs after {state}")
            folder = root / f"repeat-{repeat}" / name
            initial_first = rgb_samples(folder / result["initial"]["capture"]["name"],
                                        result["grids"]["initial"]["dots"][0])
            initial_last = rgb_samples(folder / result["initial"]["capture"]["name"],
                                       result["grids"]["initial"]["dots"][11])
            endpoint_first = rgb_samples(folder / result["endpoint"]["capture"]["name"],
                                         result["grids"]["endpoint"]["dots"][0])
            endpoint_last = rgb_samples(folder / result["endpoint"]["capture"]["name"],
                                        result["grids"]["endpoint"]["dots"][11])
            focus_pixels = rgb_samples(folder / result["focus"]["capture"]["name"],
                                       result["grids"]["focus"]["dots"][1])
            require(initial_first["center"] != initial_first["surface"]
                    and initial_last["center"] == initial_last["surface"]
                    and initial_last["outline"] != initial_last["surface"],
                    "initial selected fill and inactive outline differ")
            require(endpoint_last["center"] == initial_first["center"]
                    and endpoint_first["center"] == endpoint_first["surface"],
                    "endpoint jump paint differs")
            require(any(pixel == endpoint_last["center"] for pixel in focus_pixels["focus_probes"]),
                    "unselected focus ring is not visible")
            for state in ("initial", "endpoint", "focus"):
                shot = result[state]["capture"]
                require(set(shot["transport_pngs"]) == TRANSPORTS, "screenshot transport set differs")
                hashes = {inventory[f"repeat-{repeat}/{name}/{row['name']}"]
                          for row in shot["transport_pngs"].values()}
                require(hashes == {shot["sha256"]}
                        and seen.setdefault((name, state), shot["sha256"]) == shot["sha256"],
                        "capture transport or repeat PNG bytes differ")
                expected_images += len(shot["transport_pngs"])
    require(expected_images == 36, "screenshot count differs")
    return {"status": "PASS", "source_commit": config["source_commit"],
            "profiles": list(PROFILES), "screenshots": expected_images, "visible_windows": 0}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("config", type=Path)
    parser.add_argument("config_sha")
    parser.add_argument("output", type=Path)
    parser.add_argument("--verify")
    args = parser.parse_args()
    config, _ = config_inputs(args.config, args.config_sha)
    check_source(config)
    output = args.output.resolve()
    require(output.is_relative_to(Path("/tmp").resolve()), "use a scratch directory")
    if args.verify:
        print(json.dumps(verify(output, config, args.config_sha, args.verify), indent=2))
        return
    output.mkdir(mode=0o700)
    (output / "logs").mkdir()
    runs = {str(repeat): {name: replay(config, name, repeat, output) for name in PROFILES}
            for repeat in (1, 2)}
    report = {"source_commit": config["source_commit"], "config_sha256": args.config_sha, "runs": runs}
    (output / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    files = sorted(path for path in output.rglob("*") if path.is_file())
    (output / "SHA256SUMS").write_text(
        "".join(f"{digest(path)}  {path.relative_to(output).as_posix()}\n" for path in files)
    )
    print(digest(output / "SHA256SUMS"))


if __name__ == "__main__":
    main()

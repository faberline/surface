#!/usr/bin/env python3
"""Exact-pin, guarded native Carousel Gallery matrix. This script does not build."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / "tools"))
from gallery_transport import read_png, require
from native_runtime import digest, launch, same_box
from render_helpers import capture, layout, node, settle

SECTION = "section-1"
SHOW = "carousel-demo-show"
VARIANTS = {
    "multi-browse": "carousel-multi-browse",
    "uncontained": "carousel-uncontained",
    "mixed-aspect": "carousel-mixed",
    "hero-start": "carousel-hero-start",
    "hero-center": "carousel-hero-center",
    "full-screen-vertical": "carousel-full-screen",
}
PROFILES = {
    "wide-light": {"size": (960, 804), "dark": False, "rtl": False, "large": False},
    "compact-dark-rtl-200": {"size": (320, 960), "dark": True, "rtl": True, "large": True},
}


def git(source, *args):
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(source), *args], text=True).strip()


def check_pins(args):
    require(re.fullmatch(r"[0-9a-f]{40}", args.commit) and re.fullmatch(r"[0-9a-f]{40}", args.tree)
            and re.fullmatch(r"[0-9a-f]{40}", args.parent), "full source pins required")
    require(git(args.source, "rev-parse", "HEAD", "HEAD^{tree}", "HEAD^").splitlines()
            == [args.commit, args.tree, args.parent], "source commit/tree/parent mismatch")
    require(not git(args.source, "status", "--porcelain", "--untracked-files=all"), "source is dirty")
    require(digest(args.source_manifest) == args.manifest_sha256, "manifest digest mismatch")
    rows = {}
    for line in args.source_manifest.read_text().splitlines():
        sha, name = line.split("  ", 1)
        path = Path(name)
        require(re.fullmatch(r"[0-9a-f]{64}", sha) and not path.is_absolute() and ".." not in path.parts
                and name not in rows, "unsafe manifest row")
        rows[name] = sha
    tracked = [name for name in git(args.source, "ls-files", "-z").split("\0") if name]
    require(sorted(rows) == sorted(tracked), "manifest does not cover tracked files")
    for name, sha in rows.items():
        path = args.source / name
        require(path.is_file() and not path.is_symlink() and digest(path) == sha, "source file mismatch: " + name)
    require(digest(args.gallery) == args.gallery_sha256 and digest(args.cli) == args.cli_sha256,
            "binary hash mismatch")
    return {"commit": args.commit, "tree": args.tree, "parent": args.parent,
            "source_manifest_sha256": args.manifest_sha256, "source_files": len(rows),
            "gallery_sha256": args.gallery_sha256, "cli_sha256": args.cli_sha256}


def selected(frame, stable_id):
    item = node(frame, stable_id)
    for key in ("selected", "checked"):
        if isinstance(item.get(key), bool):
            return item[key]
    raise RuntimeError("missing selection state: " + stable_id)


def choose(app, frame, stable_id, value):
    if selected(frame, stable_id) != value:
        app.activate(stable_id)
        frame = settle(app)
    require(selected(frame, stable_id) == value, "control state mismatch: " + stable_id)
    return frame


def pixel(rows, x, y):
    return list(rows[int(y)][int(x) * 4:int(x) * 4 + 4])


def overlap(bounds, clip):
    left, top = max(bounds["x"], clip["x"]), max(bounds["y"], clip["y"])
    right = min(bounds["x"] + bounds["width"], clip["x"] + clip["width"])
    bottom = min(bounds["y"] + bounds["height"], clip["y"] + clip["height"])
    area = max(0., right - left) * max(0., bottom - top)
    total = bounds["width"] * bounds["height"]
    return area / total if total else 0.


def run_case(args, pins, output, profile_name, arrangement):
    profile = PROFILES[profile_name]
    width, height = profile["size"]
    name = profile_name + "-" + arrangement
    folder = output / name
    folder.mkdir()
    (folder / "logs").mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder, logs=folder / "logs")
    variant_id = VARIANTS[arrangement]
    with launch(plan, name, width, height) as app:
        app.activate(SECTION)
        frame = settle(app)
        app.activate(SHOW)
        frame = settle(app)
        for stable_id, value in (("carousel-theme", profile["dark"]),
                                 ("carousel-direction", profile["rtl"]),
                                 ("carousel-large-text", profile["large"])):
            frame = choose(app, frame, stable_id, value)
        frame = choose(app, frame, variant_id, True)
        for stable_id, value in (("carousel-show-pagination", False), ("carousel-artwork-toggle", False)):
            frame = choose(app, frame, stable_id, value)

        selected_variant = selected(frame, variant_id)
        require(selected_variant, "arrangement did not select")
        items = []
        for index in range(6):
            stable_id = f"carousel-card-{index}"
            item = node(frame, stable_id)
            require(item.get("role", "").lower() == "button" and item.get("name"),
                    "card is missing button semantics: " + stable_id)
            measured = layout(frame, stable_id)
            visible_fraction = overlap(measured["bounds"], measured["clip"])
            if visible_fraction > 0:
                items.append({"id": stable_id, "name": item["name"], "bounds": measured["bounds"],
                              "clip": measured["clip"], "visible_fraction": visible_fraction})
        if arrangement == "full-screen-vertical":
            require(len(items) == 1 and items[0]["id"] == "carousel-card-0"
                    and items[0]["visible_fraction"] >= 0.99,
                    "Full Screen must show one complete starting card")
        else:
            require(len(items) >= 2, "fewer than two visible cards")

        track_id = "carousel-track-with-controls" if arrangement in ("hero-start", "hero-center") else "carousel-track"
        track = layout(frame, track_id)
        require(same_box(track["clip"], track["bounds"]) or arrangement == "uncontained",
                "unexpected track clipping")
        base_path = folder / "scene.png"
        base_capture = capture(app, plan, "scene", frame=frame)
        base_rows = read_png(base_path.read_bytes())[2]

        frame = choose(app, frame, "carousel-artwork-toggle", True)
        art = node(frame, "carousel-artwork-0")
        require(art.get("role", "").lower() == "group", "artwork group missing")
        art_capture = capture(app, plan, "artwork", frame=frame)
        art_rows = read_png((folder / art_capture["name"]).read_bytes())[2]
        card = layout(frame, "carousel-card-0")
        art_box = layout(frame, "carousel-artwork-0")["bounds"]
        require(overlap(art_box, card["clip"]) > 0, "artwork is outside visible card clip")
        x0, y0 = art_box["x"], art_box["y"]
        x1, y1 = x0 + art_box["width"], y0 + art_box["height"]
        probes = {"center": ((x0 + x1) / 2, (y0 + y1) / 2),
                  "top_right": (x1 - 2, y0 + 2), "bottom_left": (x0 + 2, y1 - 2),
                  "bottom_right": (x1 - 2, y1 - 2)}
        pixels = {label: {"scene": pixel(base_rows, *point), "artwork": pixel(art_rows, *point)}
                  for label, point in probes.items()}
        require(pixels["center"]["scene"] != pixels["center"]["artwork"],
                "artwork did not change center pixels")
        if arrangement == "full-screen-vertical":
            require(all(value["scene"] != value["artwork"] for key, value in pixels.items() if key != "center"),
                    "square Full Screen artwork did not reach its corners")
        else:
            require(all(value["scene"] == value["artwork"] for key, value in pixels.items() if key != "center"),
                    "rounded artwork exposed pixels at corner probes")

        optional = {}
        if arrangement in ("hero-start", "hero-center"):
            for control in ("carousel-hero-prev", "carousel-hero-next"):
                item = node(frame, control)
                optional[control] = {key: item.get(key) for key in ("role", "name", "disabled", "tab_index")}
                require(item.get("role", "").lower() == "button" and item.get("name"),
                        "Hero control semantics missing: " + control)
            require(node(frame, "carousel-hero-prev").get("disabled") is True,
                    "Previous must be disabled at the first item")
            require(node(frame, "carousel-hero-next").get("disabled") is False,
                    "Next must be enabled at the first item")
            app.activate("carousel-hero-next")
            frame = settle(app)
            require(node(frame, "carousel-position").get("text") == "2 / 6",
                    "Next did not move Hero to the second item")
            app.activate("carousel-hero-prev")
            frame = settle(app)
            require(node(frame, "carousel-position").get("text") == "1 / 6",
                    "Previous did not return Hero to the first item")
        require(app.proc.returncode is None, "Gallery exited during capture")
        return {"profile": profile_name, "arrangement": arrangement, "viewport": [width, height],
                "dark": profile["dark"], "rtl": profile["rtl"], "text_scale": 2 if profile["large"] else 1,
                "visible_cards": items, "track": track, "scenes": {"scene": base_capture, "artwork": art_capture},
                "artwork_pixels": pixels, "hero_controls": optional,
                "window_samples": plan.window_samples, "window_errors": plan.window_errors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("source", "source-manifest", "gallery", "cli", "out"):
        parser.add_argument("--" + key, type=Path, required=True)
    for key in ("commit", "tree", "parent", "manifest-sha256", "gallery-sha256", "cli-sha256"):
        parser.add_argument("--" + key, required=True)
    args = parser.parse_args()
    for key in ("source", "source_manifest", "gallery", "cli"):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    args.out = args.out.resolve()
    pins = check_pins(args)
    require(not args.out.exists(), "output path already exists")
    args.out.mkdir(parents=False, mode=0o700)
    results = []
    for profile_name in PROFILES:
        for arrangement in VARIANTS:
            results.append(run_case(args, pins, args.out, profile_name, arrangement))
            print("CAPTURED", profile_name, arrangement, flush=True)
    require(check_pins(args) == pins, "source or binary changed during run")
    report = {"pins": pins, "cases": results,
              "limits": ["full-screen horizontal is not exposed by the Gallery; this harness covers its vertical Full Screen only",
                         "screenshots do not prove live touch hardware or live screen-reader speech",
                         "source and binary hashes do not by themselves prove build provenance; retain a build receipt",
                         "corner probes sample the current artwork fixture and do not prove every raster edge"]}
    (args.out / "report.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    (args.out / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(args.out).as_posix()}\n"
        for path in sorted(args.out.rglob("*")) if path.is_file() and path.name != "SHA256SUMS"))


if __name__ == "__main__":
    main()

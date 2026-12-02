#!/usr/bin/env python3
"""Replay Radio Forced Colors with the Gallery's injected field-pair palette.

This is a windowless rendering check. It does not change host settings and it
does not prove operating-system palette delivery or spoken screen-reader output.
"""
import argparse
from collections import Counter
import importlib.util
import json
import math
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import read_png, require
from native_runtime import digest, focused, launch
from render_helpers import capture, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

SHOW = 'radio-demo-show'
THEME = 'radio-demo-theme'
RTL = 'radio-demo-rtl'
LARGE = 'radio-demo-large-text'
GROUP = 'radio-demo-frequency'
LOCKED = 'radio-demo-locked'
WEEKLY = 'radio-demo-weekly'
MONTHLY = 'radio-demo-monthly'
WIDE = (960, 804)
COMPACT = (320, 640)

# Mirrors examples/material-gallery/src/main.rs field_pair_preview().
PALETTE = {
    'canvas': {'background': [248, 247, 250, 255], 'foreground': [28, 23, 38, 255]},
    'button': {'background': [92, 35, 45, 255], 'foreground': [255, 232, 216, 255]},
    'selected_item': {'background': [63, 24, 97, 255], 'foreground': [237, 239, 254, 255]},
    'disabled_text': [119, 56, 71, 255],
    'field': {'background': [19, 45, 47, 255], 'foreground': [249, 220, 126, 255]},
    'radio_selected_item': {'background': [106, 50, 142, 255],
                             'foreground': [255, 250, 255, 255]},
}
NAMES = {
    'radio-demo-daily': '每天',
    LOCKED: '即時通知',
    WEEKLY: '每週一通知',
    MONTHLY: '每月',
}


def checked(frame, stable_id):
    item = node(frame, stable_id)
    value = item.get('checked')
    require(type(value) is bool, 'radio checked state missing: ' + stable_id)
    return value


def set_control(app, frame, stable_id, wanted):
    item = node(frame, stable_id)
    value = item.get('selected')
    require(type(value) is bool, 'setting state missing: ' + stable_id)
    if value is not wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(node(frame, stable_id).get('selected') is wanted,
            'setting did not reach requested state: ' + stable_id)
    return frame


def verify_semantics(frame, selected_id):
    group = node(frame, GROUP)
    require(group.get('role', '').lower() == 'radiogroup'
            and group.get('name') == '通知頻率', 'named radio group differs')
    options = {}
    for stable_id in NAMES:
        item = node(frame, stable_id)
        require(item.get('role', '').lower() == 'radio', 'radio role differs: ' + stable_id)
        require(item.get('name') == NAMES[stable_id], 'radio name differs: ' + stable_id)
        require(checked(frame, stable_id) is (stable_id == selected_id),
                'radio checked state differs: ' + stable_id)
        require(item.get('disabled') is (stable_id == LOCKED),
                'radio disabled state differs: ' + stable_id)
        options[stable_id] = {
            'role': item['role'], 'name': item['name'], 'checked': item['checked'],
            'disabled': item['disabled'],
            'bounds': layout(frame, stable_id)['bounds'],
        }
    return {'id': GROUP, 'role': group['role'], 'name': group['name'], 'options': options}


def focus_radio(app, stable_id):
    trace = []
    for _ in range(48):
        frame = app.dom()
        if focused(frame) == stable_id:
            return frame, trace
        app.wire('Action.key', {'key': 'tab'})
        trace.append(focused(app.dom()))
    raise RuntimeError('Tab did not focus ' + stable_id + ': ' + repr(trace))


def pixel(rows, x, y):
    x, y = int(x), int(y)
    require(0 <= y < len(rows) and 0 <= x < len(rows[y]) // 4,
            'pixel sample is outside the screenshot')
    start = x * 4
    return list(rows[y][start:start + 4])


def color_region(rows, bounds, expected, *, kind, stroke_width=0., inner_radius=0.):
    """Count exact pixels in a circle's stroke or annular fill, away from AA edges."""
    x, y, width, height = (bounds[k] for k in ('x', 'y', 'width', 'height'))
    cx, cy = x + width / 2, y + height / 2
    outer = min(width, height) / 2
    if kind == 'stroke':
        radius = outer - stroke_width / 2
    elif kind == 'fill':
        radius = inner_radius
    else:
        raise RuntimeError('unknown color region: ' + kind)
    band = 0.85
    top = max(0, math.floor(y))
    bottom = min(len(rows), math.ceil(y + height))
    left = max(0, math.floor(x))
    right = min(len(rows[0]) // 4, math.ceil(x + width))
    pixels, matches = [], []
    colors = Counter()
    for py in range(top, bottom):
        for px in range(left, right):
            distance = math.hypot(px + .5 - cx, py + .5 - cy)
            in_region = (abs(distance - radius) <= band if kind == 'stroke'
                         else inner_radius - band <= distance <= inner_radius + band)
            if not in_region:
                continue
            actual = pixel(rows, px, py)
            pixels.append((px, py))
            colors[tuple(actual)] += 1
            if actual == expected:
                matches.append((px, py))
    return {
        'kind': kind, 'bounds': bounds, 'expected_rgba': expected,
        'region_pixels': len(pixels), 'matching_pixels': len(matches),
        'sample_points': [list(point) for point in matches[:8]],
        'dominant_rgba': [{'rgba': list(color), 'pixels': count}
                          for color, count in colors.most_common(6)],
    }


def paint_diagnostics(frame, rows, variant):
    selected_background = (PALETTE['canvas']['foreground'] if variant == 'field-pair'
                           else PALETTE['radio_selected_item']['background'])
    selected_foreground = (PALETTE['canvas']['foreground'] if variant == 'field-pair'
                           else PALETTE['radio_selected_item']['foreground'])
    selected_ring = layout(frame, WEEKLY + '-ring')['bounds']
    selected_dot = layout(frame, WEEKLY + '-dot')['bounds']
    disabled_ring = layout(frame, LOCKED + '-ring')['bounds']
    focus_ring = layout(frame, WEEKLY + '-focus-ring')['bounds']
    selected_ring_style = node(frame, WEEKLY + '-ring')['style']
    selected_dot_style = node(frame, WEEKLY + '-dot')['style']
    disabled_ring_style = node(frame, LOCKED + '-ring')['style']
    disabled_label = node(frame, LOCKED + '-label')['style']['foreground']
    focus_style = node(frame, WEEKLY + '-focus-ring')['style']

    # The circle is 20 dp. Its 2 dp border sits outside the 10 dp dot; radius 6.5
    # samples the filled annulus, while radius 9 samples the border away from AA.
    selected_fill_radius = 6.5
    selected = {
        'ring_background': selected_ring_style['background'],
        'ring_border': selected_ring_style['border_color'],
        'dot_background': selected_dot_style['background'],
        'ring_fill_pixels': color_region(rows, selected_ring, selected_background,
                                         kind='fill', inner_radius=selected_fill_radius),
        'ring_stroke_pixels': color_region(
            rows, selected_ring, selected_background, kind='stroke',
            stroke_width=selected_ring_style['border_width']),
        'dot_center_rgba': pixel(rows, selected_dot['x'] + selected_dot['width'] / 2,
                                 selected_dot['y'] + selected_dot['height'] / 2),
        'dot_center_bounds': selected_dot,
        'expected_background_rgba': selected_background,
        'expected_dot_rgba': selected_foreground,
    }
    selected['dot_center_matches'] = selected['dot_center_rgba'] == selected_foreground
    selected['ring_background_matches'] = (
        selected['ring_background'] == selected_background
        if variant == 'radio-selected-pair'
        else selected['ring_background'][3] == 0)

    disabled = {
        'ring_background': disabled_ring_style['background'],
        'ring_border': disabled_ring_style['border_color'],
        'label_rgba': disabled_label,
        'ring_stroke_pixels': color_region(
            rows, disabled_ring, PALETTE['disabled_text'], kind='stroke',
            stroke_width=disabled_ring_style['border_width']),
    }
    focus = {
        'bounds': focus_ring,
        'border_rgba': focus_style['border_color'],
        'border_width': focus_style['border_width'],
        'stroke_pixels': color_region(rows, focus_ring, PALETTE['canvas']['foreground'],
                                      kind='stroke',
                                      stroke_width=focus_style['border_width']),
    }
    return {'variant': variant, 'selected': selected, 'disabled': disabled, 'focus': focus}


def case(args, name, viewport, compact, variant):
    folder = args.out / name
    folder.mkdir()
    (folder / 'logs').mkdir()
    plan = SimpleNamespace(gallery=str(args.gallery), cli=str(args.cli), out=folder,
                           logs=folder / 'logs',
                           native_args=('--forced-colors', variant))
    with launch(plan, name, *viewport) as app:
        frame = settle(app)
        require(node(frame, SHOW), 'Radio Gallery entry is missing')
        app.activate(SHOW)
        frame = settle(app)
        require(node(frame, GROUP), 'Radio group did not render')
        if compact:
            for stable_id, wanted in ((THEME, True), (RTL, True), (LARGE, True)):
                frame = set_control(app, frame, stable_id, wanted)
        frame, trace = focus_radio(app, WEEKLY)
        frame_path = folder / 'raw-frame-before-assertions.json'
        frame_path.write_text(json.dumps(frame, indent=2, ensure_ascii=False) + '\n')
        title = ('compact-dark-rtl-200-weekly-focused' if compact else 'wide-weekly-focused')
        screenshot = capture(app, plan, title, frame=frame)
        shot_path = folder / screenshot['name']
        width, height, rows = read_png(shot_path.read_bytes())
        diagnostics = paint_diagnostics(frame, rows, variant)
        (folder / 'raw-paint-diagnostics-before-assertions.json').write_text(
            json.dumps(diagnostics, indent=2, ensure_ascii=False) + '\n')

        require(focused(frame) == WEEKLY, 'checked Weekly radio did not receive focus')
        semantics = verify_semantics(frame, WEEKLY)
        require((width, height) == viewport, 'PNG dimensions differ from logical viewport')
        selected = diagnostics['selected']
        disabled = diagnostics['disabled']
        focus = diagnostics['focus']
        require(selected['ring_border'] == selected['expected_background_rgba'],
                'selected ring border does not use the expected system color')
        require(selected['ring_background_matches'],
                'selected ring fill differs from the expected palette variant')
        fill_matches = selected['ring_fill_pixels']['matching_pixels']
        require((variant == 'field-pair' or fill_matches >= 8)
                and selected['ring_stroke_pixels']['matching_pixels'] >= 8,
                'selected ring has too few exact palette pixels in its fill/stroke')
        require(selected['dot_background'] == selected['expected_dot_rgba']
                and selected['dot_center_matches'],
                'selected dot does not use the expected system color')
        require(disabled['ring_border'] == PALETTE['disabled_text']
                and disabled['label_rgba'] == PALETTE['disabled_text']
                and disabled['ring_stroke_pixels']['matching_pixels'] >= 8,
                'disabled ring or label does not use injected GrayText')
        require(focus['border_width'] >= 3
                and focus['border_rgba'] == PALETTE['canvas']['foreground']
                and focus['stroke_pixels']['matching_pixels'] >= 8,
                'focus stroke is missing or not distinct paint around the radio')
        require(app.proc.poll() is None, 'Gallery exited during replay')
    require(app.proc.poll() is not None, 'headless Gallery survived cleanup')
    require(not plan.window_errors, 'window observer failed')
    require(all(not sample for sample in plan.window_samples),
            'headless process created a visible window')
    return {
        'profile': name, 'viewport': list(viewport),
        'requested_compact_theme_rtl_200': compact,
        'injected_palette': 'Gallery --forced-colors ' + variant,
        'semantics': semantics, 'focus_tab_trace': trace, 'focus': focused(frame),
        'paint': diagnostics,
        'raw_frame': frame_path.name,
        'raw_diagnostics': 'raw-paint-diagnostics-before-assertions.json',
        'capture': screenshot, 'process_exited': True,
        'window_samples': plan.window_samples, 'window_errors': plan.window_errors,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('source', 'source-manifest', 'gallery', 'cli', 'out'):
        parser.add_argument('--' + key, type=Path, required=True)
    for key in ('commit', 'tree', 'parent', 'manifest-sha256', 'gallery-sha256', 'cli-sha256'):
        parser.add_argument('--' + key, required=True)
    args = parser.parse_args()
    for key in ('source', 'source_manifest', 'gallery', 'cli'):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    args.out = args.out.resolve()
    require(not args.out.exists(), 'output already exists')
    pins = reference.check_pins(args)
    args.out.mkdir(mode=0o700, parents=False)
    cases = []
    for variant in ('field-pair', 'radio-selected-pair'):
        cases.append(case(args, 'wide-light-' + variant, WIDE, False, variant))
        cases.append(case(args, 'compact-dark-rtl-200-' + variant, COMPACT, True, variant))
    require(reference.check_pins(args) == pins, 'source or stock binary changed during replay')
    report = {
        'status': 'PASS', 'pins': pins, 'profiles': cases,
        'palette': PALETTE,
        'scope': 'Native headless rendering of an explicitly injected synthetic Forced Colors palette.',
        'limits': [
            'This does not prove that an operating system supplies the palette or sends setting changes.',
            'This does not prove spoken screen-reader output or physical pointer input.',
            'Browser M391 Forced Colors evidence is separate and remains the Web host proof.',
            'Bind this replay to a separate exact stock build receipt before qualification.',
            'The field-pair variant intentionally omits SelectedItem and checks the Canvas foreground fallback.',
            'The radio-selected-pair variant adds SelectedItem RGB(106,50,142)/RGB(255,250,255).',
        ],
    }
    (args.out / 'report.json').write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n')
    (args.out / 'SHA256SUMS').write_text(''.join(
        f'{digest(path)}  {path.relative_to(args.out).as_posix()}\n'
        for path in sorted(args.out.rglob('*')) if path.is_file() and path.name != 'SHA256SUMS'))
    print(json.dumps({'status': 'PASS', 'profiles': len(cases)}))


if __name__ == '__main__':
    main()

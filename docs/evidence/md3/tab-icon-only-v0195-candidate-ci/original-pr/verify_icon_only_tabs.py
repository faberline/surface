#!/usr/bin/env python3
"""Verify q95 icon-only Tab receipts and original Chrome screenshots offline."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path
from PIL import Image

REPORT = 'browser-material-tab-icon-only.json'
PNG_FILES = ('material-tabs-icon-only-fixed-light.png',
             'material-tabs-icon-only-scroll-dark-rtl-200.png')


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def vector(value, count, label):
    require(isinstance(value, list) and len(value) == count
            and all(type(x) in (int, float) and math.isfinite(x) for x in value), label)
    return value


def rect(value, label):
    result = vector(value, 4, label)
    require(result[2] > 0 and result[3] > 0, label)
    return result


def contains(outer, inner):
    x, y, w, h = outer
    a, b, c, d = inner
    # Match the producer's intersection and 0.75 dp tolerance.
    overlap = [max(x, a), max(y, b), min(x+w, a+c)-max(x, a),
               min(y+h, b+d)-max(y, b)]
    return all(abs(left-right) <= 0.75 for left, right in zip(overlap, inner))


def color(value, label):
    require(isinstance(value, list) and len(value) == 3
            and all(type(x) is int and 0 <= x <= 255 for x in value), label)
    return tuple(value)


def links(receipts):
    require(isinstance(receipts, list) and len(receipts) == 6, 'six fixed ARIA links required')
    sources, targets = set(), set()
    for index, row in enumerate(receipts):
        require(isinstance(row, dict), 'invalid ARIA link')
        source, target = row.get('source'), row.get('target')
        require(isinstance(source, str) and bool(source) and isinstance(target, str) and bool(target)
                and source not in sources and target not in targets, 'ARIA IDs are missing or duplicated')
        sources.add(source); targets.add(target)
        active = index in (2, 5)
        require(row.get('role') == 'tabpanel' and row.get('label') == source
                and row.get('matches') == 1 and row.get('hidden') is (not active),
                'ARIA panel link, uniqueness or visibility differs')
        if active:
            require(row.get('live') == ('tabs-demo-activity-panel' if index == 2
                                        else 'tabs-demo-unread-panel'), 'active panel identity differs')
        else:
            require(row.get('empty') is True, 'inactive reference is not empty')
    return {'count': len(receipts), 'sources': sorted(sources), 'targets': sorted(targets)}


def frame(root, item, filename, viewport, canvas_size, selected):
    require(isinstance(item, dict) and item.get('file') == filename, 'wrong PNG name')
    require(item.get('viewport') == viewport and item.get('dpr') == 2, 'viewport or DPR differs')
    canvas = rect(item.get('canvas'), 'invalid canvas')
    require(abs(canvas[2] - canvas_size[0]) <= .75 and abs(canvas[3] - canvas_size[1]) <= .75
            and canvas[0] >= 0 and canvas[1] >= 0
            and canvas[0] + canvas[2] <= viewport[0] + .75
            and canvas[1] + canvas[3] <= viewport[1] + .75,
            'canvas geometry differs')
    cell = rect(item.get('cell'), 'invalid cell')
    icon = rect(item.get('icon'), 'invalid icon')
    require(cell[2] >= 47.25 and cell[3] >= 47.25 and contains(cell, icon)
            and abs(icon[2] - 24) <= .75 and abs(icon[3] - 24) <= .75,
            'icon or action geometry differs')
    require(item.get('selected') == [selected, 'tabs-demo-unread']
            and item.get('panels') == [selected + '-panel', 'tabs-demo-unread-panel']
            and item.get('requests') == [1, 0], 'selected panels or request counts differ')
    primary = color(item.get('primary'), 'invalid primary RGB')
    focus = color(item.get('focus_ink'), 'invalid focus RGB')
    path = root / filename
    with Image.open(path) as original:
        require(original.format == 'PNG' and original.mode in ('RGB', 'RGBA')
                and original.size == (viewport[0] * 2, viewport[1] * 2), 'PNG dimensions or format differ')
        image = original.convert('RGB')
    scale = image.width / viewport[0]  # same calculation as Rust Raster
    require(scale == item['dpr'] and image.height / viewport[1] == scale, 'actual PNG scale differs')
    x, y, w, h = icon
    box = tuple(math.floor(v * scale + .5) for v in
                (canvas[0]+x, canvas[1]+y, canvas[0]+x+w, canvas[1]+y+h))
    require(0 <= box[0] < box[2] <= image.width and 0 <= box[1] < box[3] <= image.height,
            'icon probe outside PNG')
    count = sum(pixel == primary for pixel in image.crop(box).getdata())
    require(type(item.get('icon_pixels')) is int and count == item['icon_pixels'] and count > 20,
            'original selected icon pixels differ')
    def sample(name, expected):
        x, y = vector(item.get(name), 2, f'invalid {name} point')
        px, py = math.floor((canvas[0]+x)*scale), math.floor((canvas[1]+y)*scale)
        require(0 <= px < image.width and 0 <= py < image.height, f'{name} outside PNG')
        require(image.getpixel((px, py)) == expected, f'{name} original pixel differs')
    sample('indicator', primary)
    sample('focus', focus)
    return {'png_sha256': digest(path), 'png_size': list(image.size), 'scale': scale,
            'icon_pixels': count, 'icon_probe_px': list(box)}


def verify_icon_only_tabs(artifacts, browser=None):
    root = Path(artifacts)
    path = root / REPORT
    report = json.loads(path.read_text(encoding='utf-8'))
    actual = report.get('browser')
    require(isinstance(actual, str) and re.fullmatch(r'Chrome/\d+(?:\.\d+){3}', actual)
            and (browser is None or actual == browser), 'Chrome identity differs')
    require(report.get('steps') == ['M413', 'M414'] and report.get('errors') == [[], []],
            'steps or Chrome errors differ')
    fixed = frame(root, report.get('fixed'), PNG_FILES[0], [960, 844], [960, 800], 'tabs-demo-activity')
    scroll = frame(root, report.get('scroll'), PNG_FILES[1], [320, 1004], [320, 960], 'tabs-demo-history')
    viewport = rect(report.get('rtl_clip'), 'invalid RTL viewport')
    first = rect(report.get('rtl_first'), 'invalid first tab')
    clipped = rect(report.get('rtl_clipped'), 'invalid clipped tab')
    revealed = rect(report.get('rtl_revealed'), 'invalid revealed tab')
    require(contains(viewport, first) and not contains(viewport, clipped)
            and contains(viewport, revealed), 'RTL initial focus, clip or reveal differs')
    require(all(abs(a-b) <= .75 for a,b in zip(revealed, report['scroll']['cell'])),
            'revealed tab does not match screenshot cell')
    return {'scope': 'Offline receipt and original PNG probes; no browser execution or independent AX replay.',
            'browser': actual, 'report_sha256': digest(path), 'fixed_links': links(report.get('fixed_links')),
            'fixed': fixed, 'scroll': scroll, 'rtl_clip': viewport, 'rtl_first': first,
            'rtl_clipped': clipped, 'rtl_revealed': revealed}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('artifacts', type=Path)
    parser.add_argument('--browser', help='Optional exact Chrome identity from separately verified log')
    args = parser.parse_args()
    print(json.dumps(verify_icon_only_tabs(args.artifacts, args.browser), indent=2, ensure_ascii=False))

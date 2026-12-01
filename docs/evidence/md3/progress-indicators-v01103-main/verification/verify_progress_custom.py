#!/usr/bin/env python3
"""Read original q104 custom Progress PNGs and receipt without running Chrome."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path
from PIL import Image

REPORT = 'browser-material-progress-custom-colors.json'
FILES = ('material-progress-custom-light-known.png', 'material-progress-custom-dark-rtl-unknown.png')
COLORS = {'active': [0, 96, 80], 'track': [178, 223, 219]}
NAME = '自訂色線形進度'


def need(ok, message):
    if not ok:
        raise ValueError(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def nums(value, length, label):
    need(isinstance(value, list) and len(value) == length and
         all(type(x) in (int, float) and math.isfinite(x) for x in value), label)
    return value


def box(value, label):
    need(isinstance(value, dict), label)
    r = nums([value.get(k) for k in ('x', 'y', 'width', 'height')], 4, label)
    need(r[2] > 0 and r[3] > 0, label)
    return r


def semantic(value, known):
    need(isinstance(value, dict) and value.get('id') == 'progress-linear-custom'
         and value.get('name') == NAME and value.get('dom_role') == 'Progress'
         and value.get('dom_tab_index') is None and value.get('chrome_role') == 'progressbar'
         and value.get('chrome_name') == NAME and value.get('chrome_focusable') is not True
         and value.get('chrome_value') == (0.25 if known else None),
         'custom progress identity or Chrome value differs')
    projection = value.get('projected')
    need(isinstance(projection, dict) and projection.get('count') == 1
         and projection.get('label') == NAME and projection.get('tab') is None
         and projection.get('action') is None and projection.get('controls') == 0, 'read-only projected semantics differ')
    authored = value.get('authored_range')
    if known:
        need(isinstance(authored, dict) and authored.get('min') == 0 and authored.get('max') == 1
             and authored.get('value') == .25 and projection.get('min') == '0'
             and projection.get('max') == '1' and projection.get('now') is not None
             and float(projection['now']) == .25 and value.get('chrome_min') == 0
             and value.get('chrome_max') == 1, 'known range differs')
    else:
        need(authored is None and all(projection.get(k) is None for k in ('now', 'min', 'max')),
             'unknown progress has a stale range')


def frame(root, item, name, viewport, known):
    need(isinstance(item, dict) and item.get('file') == name and item.get('errors') == [], 'frame receipt differs')
    need(item.get('viewport') == viewport and item.get('dpr') == 2
         and item.get('png_size') == [2 * viewport[0], 2 * viewport[1]], 'viewport or PNG receipt differs')
    canvas = nums(item.get('canvas'), 4, 'canvas differs')
    need(canvas == [0, 44, viewport[0], viewport[1] - 44], 'canvas geometry differs')
    layout = item.get('layout')
    need(isinstance(layout, dict), 'layout missing')
    bounds, clip = box(layout.get('bounds'), 'invalid layout bounds'), box(layout.get('clip'), 'invalid clip')
    x, y, w, h = bounds
    cx, cy, cw, ch = clip
    need(w > 0 and abs(h - 10) < .01 and x >= cx - .5 and y >= cy - .5
         and x + w <= cx + cw + .5 and y + h <= cy + ch + .5, 'wavy bar bounds or clip differ')
    area = nums(item.get('absolute_bounds'), 4, 'absolute bounds differ')
    need(all(abs(a-b) < .001 for a,b in zip(area, [x+canvas[0], y+canvas[1], w, h])),
         'absolute and canvas-local bounds differ')
    observed = item.get('observed')
    need(isinstance(observed, dict) and observed.get('dark') is (not known)
         and observed.get('rtl') is (not known) and observed.get('text_scale') == (1 if known else 2)
         and observed.get('reduced_motion') is (not known) and observed.get('running') is False
         and observed.get('known') is known and observed.get('value') == .25, 'observed profile differs')
    semantic(item.get('ax'), known)
    path = root/name
    with Image.open(path) as image:
        need(image.format == 'PNG' and image.mode in ('RGB','RGBA') and list(image.size) == item['png_size'],
             'original PNG format or dimensions differ')
        image = image.convert('RGB')
    px = [math.ceil(area[0]*2), math.ceil(area[1]*2), math.floor((area[0]+w)*2), math.floor((area[1]+h)*2)]
    need(0 <= px[0] < px[2] <= image.width and 0 <= px[1] < px[3] <= image.height,
         'pixel bounds outside screenshot')
    receipt = item.get('pixels')
    need(isinstance(receipt, dict) and receipt.get('bounds_px') == px
         and receipt.get('tolerance_rgb_distance') == 12, 'pixel probe geometry differs')
    results = {}
    wave_centers = []
    for key, rgb in COLORS.items():
        expected = receipt.get(key)
        need(isinstance(expected, dict) and expected.get('rgb') == rgb and type(expected.get('count')) is int,
             f'{key} receipt differs')
        hits=[]
        for py in range(px[1],px[3]):
            for x in range(px[0],px[2]):
                color=image.getpixel((x,py))
                if sum(abs(a-b) for a,b in zip(color,rgb)) <= 12:
                    hits.append((x,py,color))
        need(len(hits) == expected['count'] and len(hits) > 20, f'{key} pixel count differs')
        if known and key == 'active':
            columns = {}
            for x, py, _ in hits:
                columns.setdefault(x, []).append(py)
            wave_centers = [sum(ys)/len(ys) for ys in columns.values() if len(ys) >= 2]
            need(len(wave_centers) >= 10 and max(wave_centers)-min(wave_centers) > 2,
                 'known active ink does not show a wavy contour')
        sample=expected.get('sample')
        need(isinstance(sample,dict) and sample.get('pixel') == list(hits[0][:2])
             and sample.get('rgb') == list(hits[0][2]), f'{key} first pixel differs')
        results[key]={'pixels':len(hits),'sample':sample}
    return {'png_sha256':digest(path),'png_size':list(image.size),'bounds_px':px,
            'layout_bounds':bounds,'clip':clip,'colors':results,
            'known_wave_vertical_spread_px': max(wave_centers)-min(wave_centers) if wave_centers else None}


def verify_progress_custom(artifacts, browser=None):
    root=Path(artifacts); path=root/REPORT; report=json.loads(path.read_text(encoding='utf-8'))
    actual=report.get('browser')
    need(isinstance(actual,str) and re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',actual)
         and (browser is None or actual==browser), 'Chrome identity differs')
    need(report.get('steps') == ['M425','M426'] and report.get('errors') == [[],[]], 'steps or errors differ')
    return {'scope':'Offline original PNG and recorded receipt; role and compact profile assertions depend on the Browser run.',
            'browser':actual, 'report_sha256':digest(path),
            'known':frame(root,report.get('known'),FILES[0],[960,844],True),
            'unknown':frame(root,report.get('unknown'),FILES[1],[320,724],False),
            'limits':['Receipt records observed roles and state but not the original Chrome accessibility tree or speech.',
                      'Unknown-state wave contour is not separately measured.']}


if __name__ == '__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('artifacts',type=Path); p.add_argument('--browser')
    a=p.parse_args()
    print(json.dumps(verify_progress_custom(a.artifacts,a.browser),indent=2,ensure_ascii=False))

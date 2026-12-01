#!/usr/bin/env python3
"""Read saved FAB reports and screenshots. Does not launch a browser."""
import argparse
import hashlib
import json
import math
from collections import Counter
from pathlib import Path
import re
from PIL import Image
import verify_baseline_fab


def need(ok, message):
    if not ok:
        raise ValueError(message)


def ax_value(node, key):
    return next((p['value'].get('value') for p in node.get('properties', []) if p['name'] == key), None)


def parse_css(raw):
    m = re.fullmatch(r'(rgba?|color)\(([^)]+)\)', raw.strip())
    need(m is not None, f'unsupported CSS color {raw!r}')
    parts = re.split(r'[\s,/]+', m[2].strip())
    scale = 255
    if m[1] == 'color':
        need(parts.pop(0) == 'srgb', f'not sRGB: {raw}')
        scale = 1
    need(len(parts) in (3, 4), f'bad color: {raw}')
    def byte(s, maximum):
        v = float(s[:-1]) / 100 if s.endswith('%') else float(s) / maximum
        need(0 <= v <= 1, f'bad CSS channel: {s}')
        return math.floor(v * 255 + 0.5)
    return [byte(v, scale) for v in parts[:3]] + ([byte(parts[3], 1)] if len(parts) == 4 else [255])


def ratio(a, b):
    def luminance(rgb):
        def channel(c):
            c /= 255
            return c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4
        return sum(w * channel(c) for w, c in zip((.2126, .7152, .0722), rgb))
    x, y = sorted((luminance(a), luminance(b)))
    return (y + .05) / (x + .05)


def open_png(path, viewport):
    with Image.open(path) as im:
        need(im.format == 'PNG', f'not PNG: {path}')
        need(im.size == (viewport[0] * 2, viewport[1] * 2), f'unexpected PNG size: {path} {im.size}')
        return im.convert('RGB')


def sample(im, canvas, pt):
    xy = tuple(math.floor((canvas[i] + pt[i]) * 2) for i in range(2))
    need(0 <= xy[0] < im.width and 0 <= xy[1] < im.height, f'outside PNG {xy}')
    return list(im.getpixel(xy))


def verify(directory, focused=False):
    directory = Path(directory).resolve(strict=True)
    base = None if focused else verify_baseline_fab.verify(directory)
    baseline = None if focused else json.loads((directory / 'browser-material-baseline-fab.json').read_text())
    report_path = directory / 'browser-material-fab-contrast.json'
    report = json.loads(report_path.read_text())
    need(report['browser'].startswith(('Chrome/', 'HeadlessChrome/')), 'Chrome version missing')
    if baseline is not None:
        need(report['browser'] == baseline['browser'], 'browser versions differ')
    output = {}
    for key, width, variant in [('wide', 1100, 'light'), ('compact', 320, 'dark')]:
        item = report[key]
        viewport = item['viewport']
        canvas = item['canvas']
        need(viewport == [width, 924] and item['device_scale'] == 2, f'{key}: contrast viewport or DPR')
        need(canvas == [0, 44, width, 880], f'{key}: canvas rectangle')
        if baseline is not None:
            profile = baseline[key]
            need(profile['viewport'] == viewport and profile['device_scale'] == item['device_scale'] and profile['rest']['canvas'] == canvas, f'{key}: baseline and contrast viewport differ')
        need(item['scheme'] == variant, f'{key}: selected color scheme')
        for label, mode, forced_active, more in [('normal', 'normal', False, False), ('increased', 'increased', False, True), ('forced', 'forced', True, False)]:
            media = item[f'{label}_media']
            need(media == {'forced':forced_active,'more':more,'light':variant == 'light','dark':variant == 'dark'}, f'{key}: {label} media')
            need(item[label]['mode'] == mode, f'{key}: {label} mode')
        need(item['normal']['theme']['is_dark'] == (variant == 'dark') and item['increased']['theme']['is_dark'] == (variant == 'dark'), f'{key}: authored theme polarity')
        need(item['normal']['system_colors'] is None and item['increased']['system_colors'] is None, f'{key}: unexpected forced palette')
        for prefix in ('increased_action', 'forced_action'):
            need(item[f'{prefix}_after'] == item[f'{prefix}_before'] + 1, f'{key}: {prefix} count')
        need(item['baseline_action_after'] == item['baseline_action_before'], f'{key}: disabled activation')
        b = item['bounds']
        need(len(b) == 4 and abs(b[2] - 56) < .75 and abs(b[3] - 56) < .75, f'{key}: FAB geometry')
        css = item['css']
        for pair in ('canvas', 'button', 'highlight'):
            for part in ('background', 'foreground'):
                need(parse_css(css['raw'][pair][part]) == css['pairs'][pair][part], f'{key}: CSS {pair}/{part} mismatch')
                if pair in ('canvas', 'button'):
                    need(css['pairs'][pair][part][3] == 255, f'{key}: translucent FAB system color')
        forced = item['forced']['system_colors']
        need(forced == {'canvas':css['pairs']['canvas'],'button':css['pairs']['button'],'highlight':css['pairs']['highlight'],'selected_item':css['selected_item'],'field':css['field'],'disabled_text':None if css['disabled_text'] is None else css['disabled_text']['rgba']}, f'{key}: browser CSS witness vs forced palette')
        face = css['pairs']['button']['background'][:3]
        ink = css['pairs']['button']['foreground'][:3]
        canvas_bg = css['pairs']['canvas']['background'][:3]
        canvas_ink = css['pairs']['canvas']['foreground'][:3]
        need(item['button_face'] == face and item['button_text'] == ink, f'{key}: stored colors differ')
        node = item['disabled_ax']
        need(not node['ignored'] and node['role']['value'] == 'button' and node['name']['value'] == 'Add disabled baseline' and ax_value(node, 'disabled') is True, f'{key}: disabled Chrome AX')
        normal = open_png(directory / f'fab-increased-{variant}-normal.png', viewport)
        increased = open_png(directory / f'fab-increased-{variant}.png', viewport)
        pts = [[b[0] + b[2]/2, b[1] + b[3]/2], [b[0] + 10, b[1] + b[3]/2], [b[0] + b[2]/2, b[1] - 4]]
        n = [sample(normal, canvas, p) for p in pts]
        i = [sample(increased, canvas, p) for p in pts]
        need(n == item['normal_pixels'] and i == item['increased_pixels'] and all(a != z for a, z in zip(n, i)), f'{key}: increased pixels')
        suffix = 'compact' if key == 'compact' else 'wide'
        rest = open_png(directory / f'material-fab-contrast-{suffix}-rest.png', viewport)
        need(item['screenshot'] == f'material-fab-contrast-{suffix}.png', f'{key}: screenshot name')
        focused_png = open_png(directory / item['screenshot'], viewport)
        crop = rest.crop(tuple(round(v * 2) for v in (canvas[0]+b[0], canvas[1]+b[1], canvas[0]+b[0]+b[2], canvas[1]+b[1]+b[3])))
        counts = Counter(crop.getdata())
        need(counts[tuple(face)] > 100 and counts[tuple(ink)] > 10, f'{key}: forced face or icon')
        ring = sample(focused_png, canvas, pts[2])
        need(ring == canvas_ink == item['ring'] == item['legacy_ring'], f'{key}: focus ring')
        legacy_path = directory / f'fab-legacy-forced-{variant}.png'
        legacy = open_png(legacy_path, viewport)
        lb, db = item['legacy_bounds'], item['disabled_bounds']
        need(lb == item['legacy_bounds_before'] and len(db) == 4 and abs(lb[2]-56) < .75 and abs(lb[3]-56) < .75 and abs(db[2]-56) < .75 and abs(db[3]-56) < .75, f'{key}: legacy bounds')
        legacy_ring = sample(legacy, canvas, [lb[0]+lb[2]/2, lb[1]-4])
        need(legacy_ring == item['legacy_ring'] == canvas_ink, f'{key}: actual legacy focus ring')
        edge = item['edge_sample']
        if face == canvas_bg:
            edge_point = [lb[0]+lb[2]/2, lb[1]+1]
            need(edge['point'] == edge_point and sample(legacy, canvas, edge_point) == edge['rgb'] and edge['rgb'] in (ink, canvas_ink), f'{key}: actual legacy edge')
        else:
            need(edge is None, f'{key}: unexpected edge sample')
        gray = item['gray_sample']
        if css['disabled_text'] is not None:
            need(parse_css(css['disabled_text']['css']) == css['disabled_text']['rgba'], f'{key}: GrayText CSS')
            gray_rgb = css['disabled_text']['rgba'][:3]
            gray_crop = legacy.crop(tuple(round(v * 2) for v in (canvas[0]+db[0], canvas[1]+db[1], canvas[0]+db[0]+db[2], canvas[1]+db[1]+db[3])))
            gray_count = Counter(gray_crop.getdata())[tuple(gray_rgb)]
            need(gray['bounds'] == db and gray['rgb'] == gray_rgb and gray['count'] == gray_count and gray_count > 0, f'{key}: GrayText pixels')
        else:
            need(gray is None, f'{key}: unexpected GrayText sample')
        files = [f'fab-increased-{variant}-normal.png', f'fab-increased-{variant}.png', f'material-fab-contrast-{suffix}-rest.png', item['screenshot'], legacy_path.name]
        output[key] = {'face_vs_canvas': ratio(face, canvas_bg), 'ink_vs_face': ratio(ink, face), 'canvas_text_vs_canvas': ratio(canvas_ink, canvas_bg), 'face_pixels': counts[tuple(face)], 'ink_pixels': counts[tuple(ink)], 'normal_pixels': n, 'increased_pixels': i, 'disabled_ax': True, 'files_sha256': {name: hashlib.sha256((directory / name).read_bytes()).hexdigest() for name in files}}
    manifests = {'browser-material-fab-contrast.json': hashlib.sha256(report_path.read_bytes()).hexdigest()}
    if baseline is not None:
        manifests['browser-material-baseline-fab.json'] = hashlib.sha256((directory / 'browser-material-baseline-fab.json').read_bytes()).hexdigest()
        for row in baseline.values():
            if isinstance(row, dict) and 'rest' in row:
                for state in ('rest', 'hover', 'press', 'focus', 'disabled'):
                    name = row[state]['png']
                    manifests[name] = hashlib.sha256((directory / name).read_bytes()).hexdigest()
    return {'status': 'FOCUSED PASS; full acceptance requires baseline' if focused else 'PASS with stated limits', 'browser': report['browser'], 'baseline': base, 'contrast': output, 'report_and_baseline_sha256': manifests, 'reader_sha256': hashlib.sha256(Path(__file__).read_bytes()).hexdigest(), 'limits': ['The report does not record RTL or text scale; these profile inputs require the browser run log or separate evidence.', 'Focus, actions, and media states are browser-reported observations, not independently replayed by this reader.', 'Source and runner identity and completion of all required steps require separate sealed run receipts.']}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('artifacts', type=Path)
    parser.add_argument('--focused', action='store_true', help='allow missing baseline; not full acceptance')
    args = parser.parse_args()
    print(json.dumps(verify(args.artifacts, args.focused), indent=2))

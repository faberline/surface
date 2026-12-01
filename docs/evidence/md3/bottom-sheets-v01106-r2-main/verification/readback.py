#!/usr/bin/env python3
"""Independently read Bottom Sheet reports and original WebGPU PNG pixels.

Requires the unmodified artifacts from one M447/M448/M456/M457 run. This reads
saved files only. The report's input, focus, timing and geometry assertions are
reported as recorded runtime observations, not independent browser actions.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path

from PIL import Image

CANVAS_ORIGIN = (0, 44)  # Gallery web/index.html: full viewport canvas below 44px header.
SCALE = 2  # The four test steps open Chrome pages with deviceScaleFactor 2.
OPEN = 'bottom-sheet-demo-open'

def need(condition, message):
    if not condition:
        raise ValueError(message)

def image(root, name, viewport):
    path = root / ('material-bottom-sheet-' + name + '.png')
    need(path.is_file() and not path.is_symlink(), 'missing original PNG: ' + str(path))
    with Image.open(path) as picture:
        need(picture.format == 'PNG' and picture.mode in ('RGB', 'RGBA'), 'PNG format differs: ' + name)
        rgb = picture.convert('RGB')
    need(rgb.size == (viewport[0] * SCALE, viewport[1] * SCALE), 'PNG viewport differs: ' + name)
    return rgb, hashlib.sha256(path.read_bytes()).hexdigest()

def rect(value):
    need(isinstance(value, list) and len(value) == 4 and all(type(v) in (int, float) and math.isfinite(v) for v in value), 'invalid rectangle')
    need(value[2] > 0 and value[3] > 0, 'empty rectangle')
    return value

def crop(picture, value):
    x, y, width, height = rect(value)
    left = math.ceil((CANVAS_ORIGIN[0] + x + 2) * SCALE)
    top = math.ceil((CANVAS_ORIGIN[1] + y + 2) * SCALE)
    right = math.floor((CANVAS_ORIGIN[0] + x + width - 2) * SCALE)
    bottom = math.floor((CANVAS_ORIGIN[1] + y + height - 2) * SCALE)
    need(0 <= left < right <= picture.width and 0 <= top < bottom <= picture.height, 'paint probe outside PNG')
    return picture.crop((left, top, right, bottom))

def changed(a, b):
    need(a.size == b.size, 'paired crop sizes differ')
    # Count individual RGB pixels, as the browser test does; ignore alpha.
    return sum(x != y for x, y in zip(a.getdata(), b.getdata()))

def frame_checks(frames, times, fractions, start, end):
    need(len(frames) == len(times), 'motion frame count differs')
    for f, ms, fraction in zip(frames, times, fractions):
        need(f['ms'] == ms and abs(f['expected_fraction'] - fraction) < 1e-9, 'motion sample differs')
        value = start + (end - start) * fraction
        need(abs(f['height'] - value) <= .75 and abs(rect(f['bounds'])[3] - f['height']) <= .75, 'recorded panel geometry differs')

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('artifacts', type=Path)
    args = parser.parse_args()
    root = args.artifacts.resolve(strict=True)
    e = json.loads((root / 'browser-material-bottom-sheet-emphasized.json').read_text())
    n = json.loads((root / 'browser-material-bottom-sheet-nested.json').read_text())
    need(e['steps'] == ['M447', 'M448'] and n['steps'] == ['M456', 'M457'], 'step order differs')
    need(e['browser'] == n['browser'] and e['browser'].startswith('Chrome/'), 'browser identity differs')
    need(all(not errors for errors in e['errors']), 'recorded browser errors')
    standard = e['standard_expansion']
    peek, expanded = rect(standard['peek']), rect(standard['expanded'])
    need(expanded[3] > peek[3] + 48 and standard['reduced_motion'] is False, 'recorded standard mode differs')
    frame_checks(standard['frames'], [40, 100, 200, 300], [0.09348, 0.772831, 0.950612, 0.9914], peek[3], expanded[3])
    names = {}
    def load(name, viewport):
        result, digest = image(root, name, viewport)
        names['material-bottom-sheet-' + name + '.png'] = digest
        return result
    before = load('standard-emphasized-before', (960, 804))
    middle = load('standard-emphasized-painted-300', (960, 804))
    load('standard-emphasized-expanded', (960, 804))
    standard_count = changed(crop(before, standard['paint_probe']), crop(middle, standard['paint_probe']))
    need(standard_count == standard['changed_pixels_at_300_ms'] and standard_count > 12, 'independent standard pixels differ')
    modal = e['compact_modal_exit']; profile = modal['profile']
    need(profile == {'viewport':[320,580], 'dark':True, 'rtl':True, 'text_scale':2, 'presentation':'modal', 'anchors_mode':True}, 'modal profile differs')
    bound = rect(modal['expanded'])
    frame_checks(modal['normal_exit_frames'], [70,175,280], [0.635701, 0.950612, 0.994801], bound[3], 0)
    strip = [bound[0] + 8, bound[1] + 8, bound[2] - 16, 18]
    first = load('modal-emphasized-exit-before', (320,624))
    last = load('modal-emphasized-exit-mid', (320,624))
    load('modal-emphasized-exit-closed', (320,624))
    modal_count = changed(crop(first, strip), crop(last, strip))
    need(modal_count == modal['normal_exit_changed_pixels'] and modal_count > 100, 'independent modal exit pixels differ')
    reduced = modal['reduced_motion']; reduced_bounds = rect(reduced['expanded'])
    need(reduced['clock_before'] == reduced['clock_after'] and reduced['closed']['settling'] is False, 'recorded reduced endpoint differs')
    reduced_open = load('modal-reduced-expanded', (320,624)); reduced_closed = load('modal-reduced-closed', (320,624))
    reduced_count = changed(crop(reduced_open, reduced_bounds), crop(reduced_closed, reduced_bounds))
    need(reduced_count == reduced['changed_pixels'] and reduced_count > 100, 'independent reduced pixels differ')
    wide = n['wide']; compact = n['compact']
    need(wide['restored_focus'] == compact['restored_focus'] == OPEN, 'recorded restored focus differs')
    need(rect(wide['expanded']['panel'])[3] > rect(wide['partial']['panel'])[3], 'recorded wide anchor geometry differs')
    need(compact['restored'] == compact['start'] and abs(compact['opening']['scroll_y']) <= .75 and compact['scrolling']['scroll_y'] >= 12 and abs(compact['reversed']['scroll_y']) <= .75 and compact['committed']['scroll_y'] >= 12, 'recorded nested geometry differs')
    events = compact['trusted_touch_events']; need([x['kind'] for x in events] == ['pointerdown','pointercancel','pointerdown','pointerup'] and all(x['trusted'] for x in events) and events[0]['id']==events[1]['id'] and events[2]['id']==events[3]['id'], 'recorded touch trace differs')
    wide_partial = load('nested-wide-light-partial', (960,804)); wide_expanded = load('nested-wide-light-expanded', (960,804))
    dark_partial = load('nested-compact-dark-rtl-partial', (320,624)); dark_scroll = load('nested-compact-dark-rtl-content-scrolled', (320,624)); dark_cancel = load('nested-compact-dark-rtl-cancelled', (320,624))
    # These report whole-image differences without equating them with a gesture,
    # scroll offset, focus state, or a specific component crop.
    whole_changes = {'wide_partial_to_expanded':changed(wide_partial, wide_expanded), 'compact_partial_to_scrolled':changed(dark_partial, dark_scroll), 'compact_partial_to_cancelled':changed(dark_partial, dark_cancel)}
    print(json.dumps({'status':'PASS','browser':e['browser'],'independent_pixels':{'standard_probe_changed':standard_count,'modal_exit_probe_changed':modal_count,'reduced_probe_changed':reduced_count,'nested_whole_image_changes':whole_changes,'png_sha256':names},'recorded_runtime_only':['motion geometry and timing','keyboard and focus restoration','touch event trust and scroll handoff','reduced-motion state'],'limits':['canvas origin and device scale follow the checked-in Gallery HTML and test setup','nested whole-image differences do not isolate sheet behavior']},indent=2))

if __name__ == '__main__':
    main()

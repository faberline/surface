#!/usr/bin/env python3
"""Read original direct Tooltip PNGs and a zero-window guard; never launch an app."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path
from PIL import Image, ImageChops

TAGS = [('entry-0', 0), ('entry-50', 50), ('settled-1000', 1000),
        ('exit-1000', 1000), ('exit-1050', 1050), ('reverse-1050', 1050),
        ('reverse-1100', 1100), ('restored-2000', 2000)]

def require(ok, message):
    if not ok:
        raise ValueError(message)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def difference(a, b, box):
    diff = ImageChops.difference(a.crop(box), b.crop(box)).convert('RGB')
    pixels = diff.get_flattened_data()
    return {'changed_pixels': sum(any(c for c in p) for p in pixels),
            'rgb_distance': sum(sum(p) for p in pixels), 'box': list(box)}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--out', required=True, type=Path)
    parser.add_argument('--guard', required=True, type=Path)
    parser.add_argument('--binary-sha256', required=True)
    args = parser.parse_args()
    require(re.fullmatch('[0-9a-f]{64}', args.binary_sha256) is not None, 'bad binary digest')
    guard = json.loads(args.guard.read_text())
    require(guard['binary_sha256'] == args.binary_sha256 and guard['status'] == 0
            and guard['samples'] and not any(guard['samples']) and not guard['errors'],
            'guard must show the pinned process and zero visible owned windows')
    root = args.out.resolve(strict=True)
    report = json.loads((root / 'report.json').read_text())
    require('backend: Metal' in report['adapter'], 'not Metal')
    expected = [(f'{profile}-{motion}-{tag}', ms, [320, 960] if profile == 'compact' else [960, 804], motion == 'reduced')
                for profile in ('wide', 'compact') for motion in ('normal', 'reduced') for tag, ms in TAGS]
    require([r['label'] for r in report['frames']] == [x[0] for x in expected], 'frame order differs')
    rows, images, hashes = {}, {}, {}
    for row, (label, ms, size, reduced) in zip(report['frames'], expected):
        require(row['clock_ms'] == ms and row['viewport'] == size and row['reduced_motion'] is reduced
                and row['png'] == label + '.png' and row['owner_ax'], 'frame metadata differs: ' + label)
        path = root / row['png']
        require(path.is_file() and not path.is_symlink(), 'original PNG absent: ' + label)
        with Image.open(path) as im:
            require(im.format == 'PNG' and im.mode == 'RGBA' and list(im.size) == size, 'invalid PNG: ' + label)
            images[label] = im.convert('RGB')
        rows[label] = row
        hashes[path.name] = sha(path)
    probes = {}
    for profile in ('wide', 'compact'):
        for motion in ('normal', 'reduced'):
            prefix = f'{profile}-{motion}-'
            settled = rows[prefix+'settled-1000']
            require(settled['popup_ax'] and settled['action_ax'], 'settled rich semantics absent')
            for tag in ('exit-1000', 'exit-1050'):
                row = rows[prefix+tag]
                require(not row['popup_ax'] and not row['action_ax'] and row['focus'] == 'tooltip-demo-rich',
                        'dismissal did not retire semantics and return focus')
            require(rows[prefix+'restored-2000']['popup_ax'], 'reversed rich semantics absent')
            b = settled['popup_bounds']
            require(isinstance(b, list) and len(b) == 4 and all(isinstance(v, (float, int)) and math.isfinite(v) for v in b), 'missing measured bounds')
            x, y, w, h = b; size = settled['viewport']
            box = (max(0, math.ceil(x+4)), max(0, math.ceil(y+4)), min(size[0], math.floor(x+w-4)), min(size[1], math.floor(y+h-4)))
            require(box[2] > box[0]+4 and box[3] > box[1]+4, 'popup crop too small')
            pairs = [('entry-0','entry-50'), ('entry-50','settled-1000'), ('entry-0','settled-1000'),
                     ('exit-1000','exit-1050'), ('exit-1050','reverse-1050'), ('reverse-1050','reverse-1100')]
            results = {a+'_to_'+b: difference(images[prefix+a], images[prefix+b], box) for a,b in pairs}
            if motion == 'normal':
                require(results['entry-0_to_entry-50']['changed_pixels'] > 0
                        and results['entry-50_to_settled-1000']['changed_pixels'] > 0
                        and results['exit-1000_to_exit-1050']['changed_pixels'] > 0
                        and results['reverse-1050_to_reverse-1100']['changed_pixels'] > 0,
                        'timed popup pixel phases did not change')
                require(results['exit-1050_to_reverse-1050']['changed_pixels'] == 0,
                        'reversal did not retain the same pixel pose')
            else:
                require(results['exit-1000_to_exit-1050']['changed_pixels'] == 0,
                        'reduced exit did not settle at the authored clock')
                require(results['entry-0_to_settled-1000']['changed_pixels'] == 0
                        and difference(images[prefix+'reverse-1050'], images[prefix+'restored-2000'], box)['changed_pixels'] == 0,
                        'reduced entry or reversal did not snap at the authored clock')
            probes[prefix] = results
    print(json.dumps({'status':'PASS','pixel_probes':probes,'original_png_sha256':hashes,
                      'guard_samples':len(guard['samples']),
                      'recorded_not_independently_proven':['keyboard focus and accessibility projection','clock and source identity'],
                      'limits':['no stock host transport, physical touch, pointer, or spoken screen-reader proof','pixel differences do not establish a precise easing curve']}, indent=2))

if __name__ == '__main__':
    main()

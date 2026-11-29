#!/usr/bin/env python3
"""Read back the original Material Gallery font weight PNGs."""

import hashlib
import json
import math
from pathlib import Path
import sys

from PIL import Image


def need(condition, message):
    if not condition:
        raise ValueError(message)


def read_gallery(folder):
    report_path = folder / 'material-typography-font-weight.json'
    report = json.loads(report_path.read_text())
    result = {}
    for theme, capture in [('light', 'wide-light'), ('dark', 'compact-dark')]:
        case = report[theme]
        path = folder / f'material-typography-font-weight-{capture}.png'
        need(case['screenshot'] == path.name, f'unexpected {theme} PNG name')
        left, top, width, height = case['canvas']
        scale = case['device_pixel_ratio']
        counts = []
        with Image.open(path) as raw:
            need(raw.format == 'PNG' and raw.width == width * scale,
                 f'original {theme} PNG dimensions differ')
            image = raw.convert('RGB')
            reference = case['regular']['foreground']
            for label, weight in [('regular', 400), ('medium', 500), ('bold', 700)]:
                row = case[label]
                need((row['weight'], row['font_size'], row['line_height'], row['foreground'])
                     == (weight, 16, 24, reference), f'{theme} {label} typography differs')
                x, y, w, h = row['bounds']
                need(0 <= x < x + w <= width and 0 <= y < y + h <= height,
                     f'{theme} {label} text leaves the original view')
                box = tuple(math.floor(coordinate * scale + .5) for coordinate in
                            (left + x, top + y, left + x + w, top + y + h))
                crop = image.crop(box)
                count = sum(pixels for pixels, rgb in crop.getcolors(crop.width * crop.height)
                            if all(abs(channel - expected) <= 8 for channel, expected in zip(rgb, reference)))
                need(count == row['ink_pixels'], f'{theme} {label} original ink differs')
                counts.append(count)
        need(12 <= counts[0] < counts[1] < counts[2], f'{theme} painted weights differ: {counts}')
        result[theme] = {'file': path.name, 'sha256': hashlib.sha256(path.read_bytes()).hexdigest(),
                         'ink_pixels': dict(zip(('regular', 'medium', 'bold'), counts, strict=True))}
    return {'report_sha256': hashlib.sha256(report_path.read_bytes()).hexdigest(), 'profiles': result}


if __name__ == '__main__':
    print(json.dumps(read_gallery(Path(sys.argv[1])), indent=2))

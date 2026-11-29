#!/usr/bin/env python3
"""Read back the native Web accessibility proxy observations in M416."""

from hashlib import file_digest
import json
import math
from pathlib import Path
import sys


def need(ok, message):
    if not ok:
        raise ValueError(message)


def bounds(value):
    need(len(value) == 4 and all(type(number) in (int, float) and math.isfinite(number) for number in value)
         and value[2] > 0 and value[3] > 0, 'invalid accessibility proof bounds')
    return value


def right(box):
    return box[0] + box[2]


def read_proof(path):
    report = json.loads(path.read_text())
    need(report['steps'] == ['M415', 'M416'] and report['errors'] == [],
         'the Tabs runtime receipt differs')
    relation = report['offscreen_relation']
    key = 'tabs-demo-overview'
    target = f'surface-accessibility-tab-{key.encode().hex()}'
    panel = f'surface-accessibility-tabpanel-{(key + "-panel").encode().hex()}'
    need(relation == {'role':'tab', 'id':target, 'panel':panel, 'reverse':target},
         'the original offscreen tab does not link to its panel')
    navigation = report['offscreen_navigation']
    clip = bounds(navigation['viewport'])
    for name in ('before_focus', 'before_press'):
        box = bounds(navigation[name])
        need(right(box) <= clip[0] or box[0] >= right(clip), f'{name} does not show a clipped tab')
    for name in ('after_focus', 'after_press'):
        box = bounds(navigation[name])
        need(box[0] >= clip[0] - 1 and right(box) <= right(clip) + 1,
             f'{name} does not reveal the tab')
    need(navigation['disabled_proxy'] == {'disabled':'true', 'tabindex':None, 'action':None},
         'a disabled tab should keep only its semantics')
    need(navigation['final_requests'] == 3 and navigation['final_selected'] == 'tabs-demo-history',
         'the proxy issued an unexpected selection request')
    with path.open('rb') as file:
        checksum = file_digest(file, 'sha256').hexdigest()
    return {'report_sha256':checksum, 'browser':report['browser'], 'navigation':navigation}


if __name__ == '__main__':
    print(json.dumps(read_proof(Path(sys.argv[1])), indent=2, ensure_ascii=False))

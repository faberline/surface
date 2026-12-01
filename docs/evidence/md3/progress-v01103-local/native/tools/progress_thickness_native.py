#!/usr/bin/env python3
"""Capture q106 named progress-thickness specimens over native Gallery transports."""
import argparse
import hashlib
import importlib.util
import json
import math
import os
import re
import subprocess
from collections import Counter
from pathlib import Path
from types import SimpleNamespace

from gallery_transport import read_png, require
from native_runtime import digest, launch, same_box
from render_helpers import capture, layout, node, settle
from window_check import onscreen_windows

ROOT = Path(__file__).resolve().parent
PINS_SPEC = importlib.util.spec_from_file_location('q106_thickness_config', ROOT / 'create-config.py')
PINS = importlib.util.module_from_spec(PINS_SPEC)
PINS_SPEC.loader.exec_module(PINS)
CONFIG_FIELDS = {
    'source', 'source_commit', 'source_tree', 'source_parent', 'source_files',
    'source_manifest', 'source_manifest_sha256', 'build', 'build_marker_sha256',
    'stock_manifest', 'stock_manifest_sha256', 'binary_manifest',
    'binary_manifest_sha256', 'gallery_binary_sha256', 'devtools_binary_sha256',
}
SHA = re.compile(r'[0-9a-f]{64}')
CASES = {
    'progress-thickness-linear-default': ('線形四進度', 'linear-flat', False, False, 4),
    'progress-thickness-linear-eight': ('線形八進度', 'linear-flat', False, False, 8),
    'progress-thickness-linear-wave': ('線形波形八進度', 'linear-wavy', False, True, 8),
    'progress-thickness-circular-default': ('圓形四進度', 'circular-flat', True, False, 4),
    'progress-thickness-circular-eight': ('圓形八進度', 'circular-flat', True, False, 8),
    'progress-thickness-circular-wave': ('圓形波形八進度', 'circular-wavy', True, True, 8),
}

def json_write(path, value):
    Path(path).write_text(json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + '\n')

def config_inputs(path, config_sha):
    path = Path(path).resolve(strict=True)
    require(SHA.fullmatch(config_sha or '') and digest(path) == config_sha, 'config digest differs')
    config = json.loads(path.read_text())
    require(set(config) == CONFIG_FIELDS, 'config fields differ')
    PINS.source_check()
    build = PINS.stock_check(Path(config['build']))
    expected = {
        'source': str(PINS.SOURCE), 'source_commit': PINS.COMMIT,
        'source_tree': PINS.TREE, 'source_parent': PINS.PARENT,
        'source_files': PINS.FILES, 'source_manifest': str(PINS.MANIFEST),
        'source_manifest_sha256': PINS.SOURCE_SHA, **build,
    }
    for key, value in expected.items():
        require(config.get(key) == value, f'source or build pin differs: {key}')
    return config

def sample_window(app, windows, label):
    require(app.proc.poll() is None, f'Gallery process exited at {label}')
    count = onscreen_windows(app.proc.pid)
    windows[label] = count
    require(count == 0, f'visible Gallery window at {label}: {count}')

def selected(frame, stable_id):
    item = node(frame, stable_id)
    for key in ('checked', 'selected'):
        if type(item.get(key)) is bool:
            return item[key]
    raise RuntimeError(f'control state is missing: {stable_id}')

def set_selected(app, stable_id, wanted):
    frame = settle(app)
    if selected(frame, stable_id) != wanted:
        app.activate(stable_id)
        frame = settle(app)
    require(selected(frame, stable_id) == wanted, f'could not set {stable_id} to {wanted}')
    return frame

def open_gallery(app, dark, rtl, large):
    app.activate('section-1')
    settle(app)
    app.activate('progress-demo-show')
    frame = settle(app)
    for stable_id, wanted in (
        ('theme', dark), ('progress-rtl', rtl), ('progress-scale', large),
        ('progress-motion', False), ('progress-mode-known', True), ('progress-value-25', True),
    ):
        frame = set_selected(app, stable_id, wanted)
    for stable_id, (name, *_rest) in CASES.items():
        item = node(frame, stable_id)
        require(item.get('role') == 'Progress' and item.get('name') == name,
                f'named thickness node missing or renamed: {stable_id}')
    return frame

def set_progress(app, value):
    if value is None:
        set_selected(app, 'progress-mode-unknown', True)
        return 'unknown-reduced'
    set_selected(app, 'progress-mode-known', True)
    set_selected(app, 'progress-value-25', True)
    return 'known-25'

def semantic_claim(frame, stable_id, value):
    name = CASES[stable_id][0]
    item = node(frame, stable_id)
    require(item.get('role') == 'Progress' and item.get('name') == name,
            f'role or name differs: {stable_id}')
    require(item.get('tab_index') is None and item.get('action') is None,
            f'progress must remain passive: {stable_id}')
    actual = item.get('range')
    if value is None:
        require(actual is None, f'unknown progress has a stale range: {stable_id}')
    else:
        require(actual is not None and actual.get('min') == 0. and actual.get('max') == 1.
                and abs(actual.get('value', -1.) - 0.25) < 1e-9,
                f'known progress range differs: {stable_id}')
    return {'role': item.get('role'), 'name': item.get('name'),
            'tab_index': item.get('tab_index'), 'action': item.get('action'), 'range': actual}

def finite_rect(value, label):
    require(isinstance(value, dict), f'{label} is not a Surface rectangle')
    result = {}
    for key in ('x', 'y', 'width', 'height'):
        item = value.get(key)
        require(type(item) in (int, float) and math.isfinite(item), f'{label}.{key} is not finite')
        result[key] = float(item)
    require(result['width'] > 0 and result['height'] > 0, f'{label} has no visible area')
    return result

def rect_px(bounds, width, height):
    left, top = math.ceil(bounds['x']), math.ceil(bounds['y'])
    right = math.floor(bounds['x'] + bounds['width'])
    bottom = math.floor(bounds['y'] + bounds['height'])
    require(0 <= left < right <= width and 0 <= top < bottom <= height,
            f'node crop is outside the native PNG: {bounds}')
    return left, top, right, bottom

def rgba(rows, x, y):
    p = rows[y][x*4:x*4+4]
    return tuple(p)

def distance(a, b):
    return sum(abs(a[i]-b[i]) for i in range(3))

def bg_sample(rows, width, height, bounds):
    left, top, right, bottom = rect_px(bounds, width, height)
    candidates = []
    for x, y in (((left+right-1)//2, top-1), ((left+right-1)//2, bottom),
                 (left-1, (top+bottom-1)//2), (right, (top+bottom-1)//2)):
        if 0 <= x < width and 0 <= y < height:
            candidates.append(rgba(rows, x, y))
    require(candidates, 'no local background samples around node')
    return Counter(candidates).most_common(1)[0][0]

def flat_linear_png(rows, width, height, bounds, rtl, thickness):
    left, top, right, bottom = rect_px(bounds, width, height)
    fraction = 0.2 if rtl else 0.8
    x = min(right-1, max(left, math.floor(bounds['x'] + bounds['width'] * fraction)))
    column = [rgba(rows, x, y) for y in range(top, bottom)]
    dominant, hits = Counter(column).most_common(1)[0]
    ys = [y for y, color in zip(range(top,bottom),column) if distance(color,dominant) <= 4]
    require(len(ys) == thickness and ys == list(range(ys[0],ys[-1]+1)),
            f'flat-bar raster thickness differs: expected {thickness}, observed {ys}')
    bg = bg_sample(rows,width,height,bounds)
    center_y = (top+bottom-1)//2
    line = [x0 for x0 in range(left,right) if distance(rgba(rows,x0,center_y),bg)>12]
    spans=[]
    for x0 in line:
        if not spans or x0>spans[-1][-1]+1: spans.append([x0])
        else: spans[-1].append(x0)
    spans=[(part[0],part[-1]) for part in spans]
    require(spans and spans[0][0]<=left+2 and spans[-1][1]>=right-3,
            f'flat-bar raster paint does not cover its full width: {spans}')
    span = spans[-1][1]-spans[0][0]+1
    require(abs(span-bounds['width']) <= 2.0, f'flat-bar raster width differs from node bounds: {span} vs {bounds["width"]}')
    return {'track_sample_x':x,'track_pixel_rows':ys,'observed_thickness_px':len(ys),
            'track_rgb':list(dominant[:3]),'painted_midline_px':[line[0],center_y,line[-1]-line[0]+1],
            'observed_bar_width_px':span,'painted_span_count':len(spans),
            'painted_spans_px':[list(part) for part in spans],
            'background_rgba':list(bg),'scan_scope':'single-color vertical track band; separated active/track runs retained'}

def shape_paint_png(rows, width, height, bounds):
    left, top, right, bottom = rect_px(bounds,width,height)
    bg = bg_sample(rows,width,height,bounds)
    points=[]
    for y in range(top,bottom):
        for x in range(left,right):
            color=rgba(rows,x,y)
            if color[3] > 0 and distance(color,bg)>12:
                points.append((x,y))
    require(len(points)>=20, f'wavy/circular paint is not visible in node bounds: {bounds}')
    xs,ys=zip(*points)
    return {'painted_pixel_count':len(points),'painted_bounds_px':[min(xs),min(ys),max(xs)-min(xs)+1,max(ys)-min(ys)+1],
            'background_rgba':list(bg)}

def expected_bounds(stable_id, thickness):
    name, shape, circular, wavy, _ = CASES[stable_id]
    if circular:
        size = 48 if wavy else 40
        return size, size
    return 240, 14 if wavy else thickness

def state_record(app, plan, profile, value, windows):
    label=set_progress(app,value)
    frame=settle(app)
    image=capture(app,plan,f'{profile}-{label}',frame=frame)
    sample_window(app,windows,label)
    width,height,rows=read_png((plan.out/image['name']).read_bytes())
    viewport=frame['layout']['viewport']
    require((width,height)==(int(viewport['width']),int(viewport['height'])),'native PNG size differs from semantic viewport')
    widgets={}
    for stable_id,(_name,_shape,circular,wavy,thickness) in CASES.items():
        semantic=semantic_claim(frame,stable_id,value)
        measured=layout(frame,stable_id)
        bounds=finite_rect(measured.get('bounds'),f'{stable_id} bounds')
        clip=finite_rect(measured.get('clip'),f'{stable_id} clip')
        require(same_box(clip,bounds),f'{stable_id} bounds leave native clip')
        ew,eh=expected_bounds(stable_id,thickness)
        require(abs(bounds['width']-ew)<0.01 and abs(bounds['height']-eh)<0.01,
                f'{stable_id} semantic layout size differs: {bounds}; expected {(ew,eh)}')
        pixels=(flat_linear_png(rows,width,height,bounds,profile.endswith('rtl-200'),thickness)
                if not circular and not wavy else shape_paint_png(rows,width,height,bounds))
        widgets[stable_id]={'semantic':semantic,'bounds':bounds,'clip':clip,'raster':pixels,
                            'shape':_shape,'thickness_dp':thickness}
    require(selected(frame,'progress-mode-known')==(value is not None)
            and selected(frame,'progress-mode-unknown')==(value is None)
            and selected(frame,'progress-value-25') == (value is not None)
            and selected(frame,'progress-rtl')==profile.endswith('rtl-200')
            and selected(frame,'progress-scale')==profile.endswith('rtl-200')
            and selected(frame,'progress-motion') is False,
            'progress mode, value, direction, scale, or run control differs')
    return {'state':'known-25' if value is not None else 'unknown-reduced',
            'value_percent':value,'widgets':widgets,'capture':image}

def run_profile(config,binaries,out,name,width,height,dark,rtl,large,value):
    plan=SimpleNamespace(gallery=str(binaries/'surface-material-gallery'),
                         cli=str(binaries/'surface-devtools'),out=out/'captures',logs=out/'logs')
    windows={}
    with launch(plan,name,width,height) as app:
        sample_window(app,windows,'ready')
        frame=open_gallery(app,dark,rtl,large)
        set_progress(app,value)
        frame=settle(app)
        results=state_record(app,plan,name,value,windows)
        observed={'dark':selected(frame,'theme'),'rtl':selected(frame,'progress-rtl'),
                  'large_text':selected(frame,'progress-scale'),
                  'running':selected(frame,'progress-motion'),
                  'known':selected(frame,'progress-mode-known'),
                  'unknown':selected(frame,'progress-mode-unknown')}
        require(observed=={'dark':dark,'rtl':rtl,'large_text':large,'running':False,
                           'known':value is not None,'unknown':value is None},
                f'profile state differs: {observed}')
        sample_window(app,windows,'complete')
        pid=app.proc.pid
    require(app.proc.returncode is not None,'Gallery process was not reaped')
    return {'profile':name,'viewport':[width,height],'dark':dark,'rtl':rtl,
            'text_scale':2 if large else 1,'reduced_motion_env':True,
            'gallery_pid':pid,'reaped':True,'windows':windows,'observed_controls':observed,
            'states':[results]}

def run(config_path,config_sha,out_path):
    config=config_inputs(config_path,config_sha)
    out=Path(out_path).resolve()
    require(out.is_relative_to(Path('/tmp').resolve()) and not out.exists(),'choose a new output path under /tmp')
    out.mkdir(mode=0o700);(out/'captures').mkdir();(out/'logs').mkdir()
    (out/'config.json').write_bytes(Path(config_path).read_bytes())
    (out/'source.sha256').write_bytes(PINS.MANIFEST.read_bytes())
    (out/'binary-manifest.sha256').write_bytes(Path(config['binary_manifest']).read_bytes())
    (out/'stock.sha256').write_bytes(Path(config['stock_manifest']).read_bytes())
    before={k:config[k] for k in ('source_commit','source_tree','source_parent','source_manifest_sha256',
        'build_marker_sha256','stock_manifest_sha256','binary_manifest_sha256',
        'gallery_binary_sha256','devtools_binary_sha256')}
    binaries=Path(config['binary_manifest']).parent
    profiles={
        'wide-light':(960,1200,False,False,False,25),
        'compact-dark-rtl-200':(320,2000,True,True,True,None),
    }
    results={n:run_profile(config,binaries,out,n,*args) for n,args in profiles.items()}
    config_inputs(config_path,config_sha)
    report={'config_sha256':config_sha,'input_pins':before,'source_commit':PINS.COMMIT,
        'source_tree':PINS.TREE,'source_parent':PINS.PARENT,'source_manifest_sha256':PINS.SOURCE_SHA,
        'profiles':results,'specimens':{k:{'name':v[0],'shape':v[1],'circular':v[2],
            'wavy':v[3],'thickness_dp':v[4]} for k,v in CASES.items()},
        'transports':['Page.screenshot','CLI','MCP'],
        'accessibility_scope':'Native DOM role, name, range and passive action fields; no spoken VoiceOver claim.',
        'flat_bar_scan':'Single-color vertical track band; active, track, and stop-marker runs are measured separately.',
        'compact_height_scope':'320 dp width with a 2000 dp native capture to show all specimens without simulated scrolling; Browser M430 remains the compact-height layout proof.',
        'motion_scope':'Gallery launched with SURFACE_REDUCED_MOTION=1; no live timing or animation claim.'}
    json_write(out/'report.json',report)
    rows=[f'{digest(p)}  {p.relative_to(out).as_posix()}\n' for p in sorted(out.rglob('*'))
          if p.is_file() and p.name!='SHA256SUMS']
    (out/'SHA256SUMS').write_text(''.join(rows))
    print(json.dumps({'status':'CAPTURED','profiles':list(results),'specimens':len(CASES),
        'states_per_profile':1,'transports':['Page.screenshot','CLI','MCP'],
        'evidence_sha256':digest(out/'SHA256SUMS'),'source_commit':PINS.COMMIT,
        'source_tree':PINS.TREE},indent=2))

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    mode=parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check-source',action='store_true')
    mode.add_argument('--check-inputs',action='store_true')
    mode.add_argument('--run',action='store_true')
    parser.add_argument('--config',type=Path,required=True)
    parser.add_argument('--config-sha256',required=True)
    parser.add_argument('--out',type=Path)
    args=parser.parse_args()
    if args.check_source or args.check_inputs:
        checked=config_inputs(args.config,args.config_sha256)
        print(json.dumps({k:checked[k] for k in ('source_commit','source_tree','source_parent',
            'binary_manifest_sha256','gallery_binary_sha256','devtools_binary_sha256')},indent=2))
    else:
        require(args.out is not None,'--run needs --out')
        run(args.config,args.config_sha256,args.out)

if __name__=='__main__':
    main()

#!/usr/bin/env python3
"""Exact-pin headless stock Gallery detached Bottom Sheet replay. This script does not build."""
import argparse
import importlib.util
import json
import sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[1]
MATRIX = ROOT / 'carousel-audit/matrix'
sys.path.insert(0, str(MATRIX / 'tools'))
from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, focused, launch
from render_helpers import capture, layout, node, settle

spec = importlib.util.spec_from_file_location('carousel_matrix_pins', MATRIX / 'matrix.py')
reference = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reference)

OPEN = 'bottom-sheet-demo-open'
PANEL = 'bottom-sheet-demo-panel'
HANDLE = PANEL + '-handle'
CLOSE = PANEL + '-close'
CONTENT = PANEL + '-content'
PROFILES = {
    'wide-light-detached-standard': {'viewport': (960, 804), 'dark': False, 'rtl': False, 'large': False, 'modal': False, 'detached': True},
    'wide-dark-rtl-detached-modal': {'viewport': (960, 804), 'dark': True, 'rtl': True, 'large': True, 'modal': True, 'detached': True},
    'compact-dark-rtl-attached-modal': {'viewport': (320, 960), 'dark': True, 'rtl': True, 'large': True, 'modal': True, 'detached': False},
}

def choice(frame, stable_id):
    item = node(frame, stable_id)
    for field in ('selected', 'checked'):
        if isinstance(item.get(field), bool):
            return item[field]
    raise RuntimeError('selection state missing: ' + stable_id)

def choose(app, frame, stable_id, want):
    if choice(frame, stable_id) != want:
        app.activate(stable_id)
        frame = settle(app)
    require(choice(frame, stable_id) == want, 'selection differs: ' + stable_id)
    return frame

def named(frame, stable_id, roles):
    item = node(frame, stable_id)
    require(item.get('role', '').lower() in roles and bool(item.get('name')), 'missing named semantics: ' + stable_id)
    box = layout(frame, stable_id)
    b, clip = box['bounds'], box['clip']
    require(b['width'] > 0 and b['height'] > 0 and clip['width'] > 0 and clip['height'] > 0, 'empty control bounds: ' + stable_id)
    return {'id':stable_id, 'role':item['role'], 'name':item['name'], 'bounds':b, 'clip':clip}

def focus_key(app, stable_id, key):
    path = focus_by_tab(app, stable_id)
    require(focused(app.dom()) == stable_id, 'target not focused: ' + stable_id)
    app.key(key)
    return path, settle(app)

def color_count(rows, bounds, expected):
    x=max(0, int(bounds['x']+4)); y=max(0, int(bounds['y']+4))
    require(y < len(rows) and x < len(rows[y])//4, 'panel pixel probe outside viewport')
    pixel=list(rows[y][x*4:x*4+4])
    require(pixel[3]>0, 'transparent panel probe')
    return {'point':[x,y], 'rgba':pixel, 'expected_style_background':expected}

def gap_probes(folder, partial, expanded, closed, width, height, profile):
    images = {}
    for label, shot in [('partial',partial),('expanded',expanded),('closed',closed)]:
        w,h,rows=read_png((folder/shot['name']).read_bytes())
        require((w,h)==(width,height), 'gap probe PNG dimensions differ')
        images[label]=rows
    points=[(4,height-5),(width-5,height-5)]
    probes=[]
    for x,y in points:
        values={key:list(rows[y][x*4:x*4+4]) for key,rows in images.items()}
        require(all(len(pixel)==4 and pixel[3]==255 for pixel in values.values()), 'invalid gap pixel')
        if profile['detached']:
            for state in ('partial','expanded'):
                pixel=values[state]; base=values['closed']
                if profile['modal']:
                    require(all(pixel[i]<=base[i] for i in range(3)) and sum(pixel[:3])<sum(base[:3]), 'modal backdrop did not dim gap')
                else:
                    require(pixel==base, 'standard far gap changed')
        probes.append({'point':[x,y], **values})
    return probes

def run_case(args, name, profile):
    folder=args.out/name; folder.mkdir(); (folder/'logs').mkdir()
    plan=SimpleNamespace(gallery=str(args.gallery),cli=str(args.cli),out=folder,logs=folder/'logs')
    width,height=profile['viewport']
    with launch(plan, name, width, height) as app:
        app.activate('section-2'); settle(app)
        app.activate('bottom-sheet-demo-show'); frame=settle(app)
        frame=choose(app,frame,'theme',profile['dark'])
        frame=choose(app,frame,'bottom-sheet-demo-scale',profile['large'])
        frame=choose(app,frame,'bottom-sheet-demo-anchors-mode',True)
        frame=choose(app,frame,'bottom-sheet-demo-rtl',profile['rtl'])
        frame=choose(app,frame,'bottom-sheet-demo-modal' if profile['modal'] else 'bottom-sheet-demo-standard',True)
        frame=choose(app,frame,'bottom-sheet-demo-skip-peek',False)
        if profile['detached']:
            frame=choose(app,frame,'bottom-sheet-demo-desktop-gap',True)
        opener=named(frame,OPEN,{'button'})
        open_tabs, frame=focus_key(app,OPEN,'enter')
        require(focused(frame) is not None, 'focus missing after opening')
        panel=named(frame,PANEL,{'dialog'} if profile['modal'] else {'group'})
        handle=named(frame,HANDLE,{'button'}); close=named(frame,CLOSE,{'button'})
        content=layout(frame,CONTENT); p=panel['bounds']
        require(p['height']>0 and p['y']>=0 and p['y']+p['height']<=height+1, 'partial panel outside viewport')
        layer=layout(frame,PANEL+'-layer')['bounds']
        gap=16 if profile['detached'] else 0
        require(abs((layer['y']+layer['height'])-(p['y']+p['height'])-gap)<1, 'partial bottom gap differs')
        if profile['modal']:
            require(abs(layer['x'])<1 and abs(layer['y'])<1 and abs(layer['width']-width)<1 and abs(layer['height']-height)<1, 'modal backdrop does not cover viewport')
        partial=capture(app,plan,'partial',frame=frame)
        _,_,rows=read_png((folder/partial['name']).read_bytes())
        paint=color_count(rows,p,node(frame,PANEL).get('style',{}).get('background'))
        handle_tabs,frame=focus_key(app,HANDLE,'enter')
        expanded=named(frame,PANEL,{'dialog'} if profile['modal'] else {'group'}); ep=expanded['bounds']
        require(ep['height']>p['height']+1 and ep['y']<p['y'], 'keyboard did not expand from partial')
        expanded_layer=layout(frame,PANEL+'-layer')['bounds']
        require(abs((expanded_layer['y']+expanded_layer['height'])-(ep['y']+ep['height'])-gap)<1, 'expanded bottom gap differs')
        expanded_shot=capture(app,plan,'expanded',frame=frame)
        # Escape is sent while the handle is focused, inside the current sheet.
        require(focused(frame)==HANDLE, 'handle lost focus after expansion')
        app.key('escape'); frame=settle(app)
        require(focused(frame)==OPEN, 'Escape did not restore opener focus')
        require(not any(n.get('stable_id')==PANEL for n in frame['dom']['nodes']), 'sheet still mounted after Escape')
        closed=capture(app,plan,'closed',frame=frame)
        probes=gap_probes(folder, partial, expanded_shot, closed, width, height, profile)
        require(app.proc.poll() is None, 'Gallery exited during capture')
        result={'profile':name,'viewport':[width,height], 'dark':profile['dark'],'rtl':profile['rtl'], 'text_scale':2 if profile['large'] else 1,'presentation':'modal' if profile['modal'] else 'standard','anchors_mode':True,'desktop_detached':profile['detached'],'expected_bottom_gap':gap,'partial_layer_bounds':layer,'expanded_layer_bounds':expanded_layer,'gap_pixel_probes':probes,'opener':opener,'partial_panel':panel,'partial_handle':handle,'partial_close':close,'content_layout':content,'expanded_panel':expanded,'partial_paint_probe':paint,'open_tab_path':open_tabs,'handle_tab_path':handle_tabs,'closed_focus':focused(frame),'captures':{'partial':partial,'expanded':expanded_shot,'closed':closed}}
    result['window_samples']=plan.window_samples; result['window_errors']=plan.window_errors
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('source','source-manifest','gallery','cli','out'): p.add_argument('--'+key,type=Path,required=True)
    for key in ('commit','tree','parent','manifest-sha256','gallery-sha256','cli-sha256'): p.add_argument('--'+key,required=True)
    args=p.parse_args()
    for key in ('source','source_manifest','gallery','cli'): setattr(args,key,getattr(args,key).resolve(strict=True))
    args.out=args.out.resolve(); pins=reference.check_pins(args)
    require(not args.out.exists(),'output already exists'); args.out.mkdir(mode=0o700,parents=False)
    results=[run_case(args,name,profile) for name,profile in PROFILES.items()]
    require(reference.check_pins(args)==pins,'source or binary changed during run')
    report={'pins':pins,'cases':results,'limits':['stock headless Gallery requests Reduce Motion', 'gap probes compare saved corner pixels, not an independent full-image contrast analysis', 'native pointer/touch interactions were not exercised','captures and semantic snapshots do not prove physical touch or spoken screen-reader output','source and binary hashes require a separate stock build receipt','panel probe records an actual pixel, but does not alone establish exact token color']}
    (args.out/'report.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    (args.out/'SHA256SUMS').write_text(''.join(f'{digest(p)}  {p.relative_to(args.out).as_posix()}\n' for p in sorted(args.out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS'))
    print(json.dumps({'status':'PASS','profiles':len(results)}))
if __name__=='__main__': main()

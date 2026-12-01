#!/usr/bin/env python3
"""Independently verify the sealed q106 native thickness captures."""
import argparse
import hashlib
import importlib.util
import json
import math
import re
from collections import Counter
from pathlib import Path, PurePosixPath

from gallery_transport import read_png, require
from native_runtime import digest

ROOT=Path(__file__).resolve().parent
SPEC=importlib.util.spec_from_file_location('q106_thickness_config',ROOT/'create-config.py')
PINS=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(PINS)
CASES={
 'progress-thickness-linear-default':('線形四進度','linear-flat',False,False,4),
 'progress-thickness-linear-eight':('線形八進度','linear-flat',False,False,8),
 'progress-thickness-linear-wave':('線形波形八進度','linear-wavy',False,True,8),
 'progress-thickness-circular-default':('圓形四進度','circular-flat',True,False,4),
 'progress-thickness-circular-eight':('圓形八進度','circular-flat',True,False,8),
 'progress-thickness-circular-wave':('圓形波形八進度','circular-wavy',True,True,8),
}
SHA=re.compile(r'[0-9a-f]{64}')

def pixel(rows,x,y): return tuple(rows[y][x*4:x*4+4])
def dist(a,b): return sum(abs(a[i]-b[i]) for i in range(3))
def rect_px(b,w,h):
    l,t=math.ceil(b['x']),math.ceil(b['y']);r=math.floor(b['x']+b['width']);bt=math.floor(b['y']+b['height'])
    require(0<=l<r<=w and 0<=t<bt<=h,'sample bounds outside PNG')
    return l,t,r,bt
def background(rows,w,h,b):
    l,t,r,bt=rect_px(b,w,h)
    candidates=[]
    for x,y in (((l+r-1)//2,t-1),((l+r-1)//2,bt),(l-1,(t+bt-1)//2),(r,(t+bt-1)//2)):
        if 0<=x<w and 0<=y<h: candidates.append(pixel(rows,x,y))
    require(candidates,'background samples missing')
    return Counter(candidates).most_common(1)[0][0]
def flat_recompute(rows,w,h,b,rtl,thickness):
    l,t,r,bt=rect_px(b,w,h);x=min(r-1,max(l,math.floor(b['x']+b['width']*(.2 if rtl else .8))))
    col=[pixel(rows,x,y) for y in range(t,bt)];rgb,n=Counter(col).most_common(1)[0]
    ys=[y for y,c in zip(range(t,bt),col) if dist(c,rgb)<=4]
    require(len(ys)==thickness and ys==list(range(ys[0],ys[-1]+1)),'flat track thickness differs from PNG')
    bg=background(rows,w,h,b);cy=(t+bt-1)//2
    xs=[xx for xx in range(l,r) if dist(pixel(rows,xx,cy),bg)>12]
    spans=[]
    for x0 in xs:
        if not spans or x0>spans[-1][-1]+1: spans.append([x0])
        else: spans[-1].append(x0)
    spans=[(part[0],part[-1]) for part in spans]
    require(spans and spans[0][0]<=l+2 and spans[-1][1]>=r-3,
            'flat bar raster paint does not cover its full width')
    span=spans[-1][1]-spans[0][0]+1
    require(abs(span-b['width'])<=2.,'flat bar painted width differs from bounds')
    return {'observed_thickness_px':len(ys),'track_pixel_rows':ys,'track_rgb':list(rgb[:3]),
            'observed_bar_width_px':span,'painted_midline_px':[xs[0],cy,span],
            'painted_span_count':len(spans),
            'painted_spans_px':[list(part) for part in spans],
            'scan_scope':'single-color vertical track band; separated active/track runs retained'}
def paint_recompute(rows,w,h,b):
    l,t,r,bt=rect_px(b,w,h);bg=background(rows,w,h,b);pts=[]
    for y in range(t,bt):
        for x in range(l,r):
            c=pixel(rows,x,y)
            if c[3]>0 and dist(c,bg)>12:pts.append((x,y))
    require(len(pts)>=20,'wavy/circular indicator paint is missing')
    xs,ys=zip(*pts)
    return {'painted_pixel_count':len(pts),'painted_bounds_px':[min(xs),min(ys),max(xs)-min(xs)+1,max(ys)-min(ys)+1]}

def verify(out,expected_seal):
    out=Path(out).resolve(strict=True);seal=out/'SHA256SUMS'
    require(SHA.fullmatch(expected_seal or '') and digest(seal)==expected_seal,'evidence seal differs')
    entries={}
    for line in seal.read_text().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);require(m is not None,'inventory row malformed')
        sha,name=m.groups();rel=PurePosixPath(name);path=out/name
        require(rel.as_posix()==name and not rel.is_absolute() and '..' not in rel.parts and name not in entries
                and path.is_file() and not path.is_symlink() and digest(path)==sha,f'evidence file differs: {name}')
        entries[name]=sha
    actual={p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file() and p.name!='SHA256SUMS'}
    require(actual==set(entries),'sealed evidence inventory incomplete or has extras')
    cfg_path=out/'config.json';cfg=json.loads(cfg_path.read_text())
    from progress_thickness_native import config_inputs
    config_inputs(cfg_path,digest(cfg_path))
    require(digest(out/'source.sha256')==PINS.SOURCE_SHA
            and digest(out/'binary-manifest.sha256')==cfg['binary_manifest_sha256']
            and digest(out/'stock.sha256')==cfg['stock_manifest_sha256'],'source/build manifest differs')
    report=json.loads((out/'report.json').read_text())
    require(report['config_sha256']==digest(cfg_path),'report config digest differs')
    require((report['source_commit'],report['source_tree'],report['source_parent'],report['source_manifest_sha256'])
            ==(PINS.COMMIT,PINS.TREE,PINS.PARENT,PINS.SOURCE_SHA),'source pins differ')
    require(report['accessibility_scope']=='Native DOM role, name, range and passive action fields; no spoken VoiceOver claim.'
            and report['flat_bar_scan']=='Single-color vertical track band; active, track, and stop-marker runs are measured separately.'
            and report['compact_height_scope']=='320 dp width with a 2000 dp native capture to show all specimens without simulated scrolling; Browser M430 remains the compact-height layout proof.'
            and report['motion_scope']=='Gallery launched with SURFACE_REDUCED_MOTION=1; no live timing or animation claim.',
            'report overstates accessibility or motion evidence')
    profiles=report.get('profiles',{})
    require(set(profiles)=={'wide-light','compact-dark-rtl-200'},'profile inventory differs')
    require(report.get('transports')==['Page.screenshot','CLI','MCP'],'transport list differs')
    required={
      'wide-light':(960,1200,False,False,False,25),
      'compact-dark-rtl-200':(320,2000,True,True,True,None),
    }
    nodes=0
    for name,p in profiles.items():
        w,h,dark,rtl,large,value=required[name]
        require((p['viewport'],p['dark'],p['rtl'],p['text_scale'],p['reduced_motion_env'])
                ==([w,h],dark,rtl,2 if large else 1,True),f'{name} profile differs')
        require(len(p['states'])==1,'unexpected state count')
        state=p['states'][0]
        require(state['value_percent']==value and len(state['widgets'])==len(CASES),'state/specimen inventory differs')
        require(p['observed_controls']=={'dark':dark,'rtl':rtl,'large_text':large,'running':False,
                                         'known':value is not None,'unknown':value is None},
                f'{name} control state differs')
        shot=state['capture'];png=out/'captures'/shot['name']
        require(digest(png)==shot['sha256'],'original native PNG hash differs')
        require(shot['scale']==1,'capture scale differs')
        transports=shot['transport_pngs'];hashes=[transports[k]['sha256'] for k in ('Page.screenshot','CLI','MCP')]
        require(len(set(hashes+[shot['sha256']]))==1,'Page/CLI/MCP PNG bytes differ')
        for key in ('Page.screenshot','CLI','MCP'):
            transport=out/'captures'/transports[key]['name']
            require(digest(transport)==transports[key]['sha256'] and transport.read_bytes()==png.read_bytes(),
                    f'{key} original PNG differs')
        width,height,rows=read_png(png.read_bytes());require((width,height)==(w,h),'PNG viewport size differs')
        for stable_id,(_,shape,circular,wavy,thickness) in CASES.items():
            item=state['widgets'][stable_id];semantic=item['semantic'];bounds=item['bounds']
            require(semantic['role']=='Progress' and semantic['name']==CASES[stable_id][0]
                    and semantic['tab_index'] is None and semantic['action'] is None,
                    f'passive role/name differs: {stable_id}')
            if value is None: require(semantic['range'] is None,'unknown value retained a range')
            else:
                r=semantic['range'];require(r is not None and r['min']==0. and r['max']==1.
                    and abs(r['value']-.25)<1e-9,'known range differs')
            ew,eh=((48 if wavy else 40),(48 if wavy else 40)) if circular else (240,14 if wavy else thickness)
            require(abs(bounds['width']-ew)<.01 and abs(bounds['height']-eh)<.01,
                    f'{stable_id} bounds differ')
            actual_raster=(flat_recompute(rows,width,height,bounds,rtl,thickness)
                           if not circular and not wavy else paint_recompute(rows,width,height,bounds))
            for key,val in actual_raster.items():
                require(item['raster'].get(key)==val,f'independent raster readback differs: {name}/{stable_id}/{key}')
            nodes+=1
    return {'status':'PASS','evidence_sha256':expected_seal,'source_commit':PINS.COMMIT,
            'screenshots_rechecked':len(profiles),'semantic_nodes_rechecked':nodes,
            'transports':['Page.screenshot','CLI','MCP']}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--out',type=Path,required=True)
    p.add_argument('--evidence-sha256',required=True);a=p.parse_args()
    print(json.dumps(verify(a.out,a.evidence_sha256),indent=2,sort_keys=True))

if __name__=='__main__':main()

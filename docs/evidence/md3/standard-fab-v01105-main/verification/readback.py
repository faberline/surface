#!/usr/bin/env python3
"""Read saved Standard FAB browser reports and original screenshots; no browser launch."""
import argparse
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
from PIL import Image


def need(ok, msg):
    if not ok:
        raise ValueError(msg)

def distance(a,b):
    return sum(abs(int(x)-int(y)) for x,y in zip(a,b))

def load(root, filename, viewport, scale, hashes):
    need(isinstance(filename,str) and Path(filename).name==filename and filename.endswith('.png'),'unsafe PNG name')
    path=root/filename; need(path.is_file() and not path.is_symlink(),'missing PNG: '+filename)
    with Image.open(path) as src:
        need(src.format=='PNG' and src.mode in ('RGB','RGBA'),'unexpected PNG format: '+filename)
        picture=src.convert('RGB')
    need(picture.size==tuple(round(v*scale) for v in viewport),'PNG viewport mismatch: '+filename)
    hashes[filename]=hashlib.sha256(path.read_bytes()).hexdigest()
    return picture

def point(image, canvas, scale, xy):
    x,y=(math.floor((canvas[i]+xy[i])*scale) for i in range(2))
    need(0<=x<image.width and 0<=y<image.height,'point outside PNG')
    return list(image.getpixel((x,y)))

def color_counts(image, canvas, scale, bounds):
    x,y,w,h=bounds
    # Rust f64 round is half away from zero; these viewport coordinates are nonnegative.
    edge=lambda v:math.floor(v*scale+.5)
    box=(edge(canvas[0]+x),edge(canvas[1]+y),edge(canvas[0]+x+w),edge(canvas[1]+y+h))
    need(0<=box[0]<box[2]<=image.width and 0<=box[1]<box[3]<=image.height,'region outside PNG')
    return Counter(image.crop(box).getdata())

def baseline(root, row, variant, hashes):
    need(row['variant']==variant and row['device_scale']==2,'baseline profile differs')
    viewport=row['viewport']; scores={}; probes={}
    for phase in ('rest','hover','press','focus','disabled'):
        item=row[phase]; need(item['png']==f'material-baseline-fab-{variant}-{phase}.png','baseline filename differs')
        canvas=item['canvas']; image=load(root,item['png'],viewport,row['device_scale'],hashes)
        x,y,w,h=item['bounds']; need(abs(w-56)<.75 and abs(h-56)<.75,'baseline hit geometry differs')
        expected=[[x+w/2,y+h+dy] for dy in range(7,17)]
        need([q['point'] for q in item['samples']]==expected and item['background_point']==[x+w/2,y+h+20], 'shadow probe geometry differs')
        bg=point(image,canvas,row['device_scale'],item['background_point']); need(bg==item['background'],'background pixel differs')
        colors=[]
        for sample in item['samples']:
            rgb=point(image,canvas,row['device_scale'],sample['point']);need(rgb==sample['rgb'],'shadow pixel differs');colors.append(rgb)
        score=sum(distance(c,bg) for c in colors);need(score==item['score'],'shadow score differs');scores[phase]=score
        if phase in ('rest','focus'):
            probe=item['focus_probe'];stroke=point(image,canvas,row['device_scale'],probe['stroke_point']);gap=point(image,canvas,row['device_scale'],probe['gap_point']);need(stroke==probe['stroke_rgb'] and gap==probe['gap_rgb'],'focus pixels differ');probes[phase]={'stroke':stroke,'gap':gap,'primary':probe['theme_primary'],'stroke_point':probe['stroke_point'],'gap_point':probe['gap_point']}
    need(scores['rest']>0 and scores['hover']>scores['rest'] and scores['disabled']==0,'shadow relationship differs')
    need(all(abs(scores[v]-scores['rest'])<=max(scores['rest']//20,4) for v in ('press','focus')),'press/focus shadow differs')
    a,b=probes['rest'],probes['focus'];need(a['stroke_point']==b['stroke_point'] and a['gap_point']==b['gap_point'] and distance(b['stroke'],b['primary'])<=16 and distance(b['stroke'],a['stroke'])>=40 and distance(b['gap'],a['gap'])<=8,'focus ring pixels differ')
    return {'shadow_scores':scores,'focus_probes':probes}

def contrast(root,row,compact,hashes):
    viewport=row['viewport'];scale=row['device_scale'];canvas=row['canvas'];need(scale==2 and row['scheme']==('dark' if compact else 'light'),'contrast profile differs')
    x,y,w,h=row['bounds']; points=[[x+w/2,y+h/2],[x+10,y+h/2],[x+w/2,y-4]]
    suffix='dark' if compact else 'light'; observed={}
    for mode,name in [('normal',f'fab-increased-{suffix}-normal.png'),('increased',f'fab-increased-{suffix}.png')]:
        im=load(root,name,viewport,scale,hashes); values=[point(im,canvas,scale,p) for p in points]
        need(values==row[mode+'_pixels'],'contrast sampled RGB differs: '+mode);observed[mode]=values
    need(all(a!=b for a,b in zip(observed['normal'],observed['increased'])),'increased contrast RGB did not change')
    tag='compact' if compact else 'wide'; need(row['screenshot']==f'material-fab-contrast-{tag}.png','forced screenshot name differs')
    rest=load(root,f'material-fab-contrast-{tag}-rest.png',viewport,scale,hashes); focused=load(root,row['screenshot'],viewport,scale,hashes)
    counts=color_counts(rest,canvas,scale,row['bounds']);face=tuple(row['button_face']);ink=tuple(row['button_text']);need(counts[face]>100 and counts[ink]>10,'forced ButtonFace or ButtonText missing')
    canvas_ink=row['css']['pairs']['canvas']['foreground'][:3];ring=point(focused,canvas,scale,[x+w/2,y-4]);need(ring==row['ring']==canvas_ink,'forced focus ring differs')
    legacy=load(root,f'fab-legacy-forced-{suffix}.png',viewport,scale,hashes);lx,ly,lw,lh=row['legacy_bounds'];legacy_ring=point(legacy,canvas,scale,[lx+lw/2,ly-4]);need(legacy_ring==row['legacy_ring']==canvas_ink,'legacy focus ring differs')
    edge=row['edge_sample']
    if edge is not None:
        actual=point(legacy,canvas,scale,edge['point']);need(actual==edge['rgb'] and (actual==list(ink) or actual==canvas_ink),'legacy contrasting edge differs')
    gray=row['gray_sample'];gray_count=None
    if gray is not None:
        gray_count=color_counts(legacy,canvas,scale,gray['bounds'])[tuple(gray['rgb'])];need(gray_count==gray['count'] and gray_count>0,'disabled GrayText pixels differ')
    return {'normal_and_increased_rgb':observed,'forced_face_pixels':counts[face],'forced_text_pixels':counts[ink],'focus_rgb':ring,'legacy_focus_rgb':legacy_ring,'disabled_gray_pixels':gray_count}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('artifacts',type=Path);a=p.parse_args();root=a.artifacts.resolve(strict=True)
    first=json.loads((root/'browser-material-baseline-fab.json').read_text());second=json.loads((root/'browser-material-fab-contrast.json').read_text());need(first['browser']==second['browser'] and first['browser'].startswith('Chrome/'),'browser identity differs')
    hashes={}; result={}
    for profile,variant,compact in [('wide','wide-light',False),('compact','compact-dark-rtl',True)]:
        result[profile]={'baseline':baseline(root,first[profile],variant,hashes),'contrast':contrast(root,second[profile],compact,hashes)}
        row=second[profile];need(row['increased_action_after']==row['increased_action_before']+1 and row['forced_action_after']==row['forced_action_before']+1 and row['baseline_action_after']==row['baseline_action_before'],'recorded action results differ')
    print(json.dumps({'status':'PASS','browser':first['browser'],'independent_pixels':result,'png_sha256':hashes,'recorded_runtime_only':['accessibility roles and focus','enabled and disabled action dispatch','media preference state'],'limits':['report and PNGs must come from the same original run','pixel sampling verifies recorded coordinates; it does not independently send input or read the live accessibility tree']},indent=2))
if __name__=='__main__':main()

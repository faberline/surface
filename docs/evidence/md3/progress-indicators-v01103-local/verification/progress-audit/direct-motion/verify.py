#!/usr/bin/env python3
"""Verify original real-Metal crops, semantics receipts and window guard."""
import argparse, hashlib, json
from pathlib import Path
from PIL import Image

def main():
    p=argparse.ArgumentParser(); p.add_argument('--out',required=True,type=Path); p.add_argument('--guard',required=True,type=Path); a=p.parse_args()
    report=json.loads((a.out/'report.json').read_text()); guard=json.loads(a.guard.read_text())
    assert 'backend: Metal' in report['adapter'], report['adapter']
    assert guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors']
    ids=('unknown-linear-flat','unknown-linear-wavy','unknown-circular-flat','unknown-circular-wavy','known-linear-wavy','known-circular-wavy')
    frames={}
    for frame in report['frames']:
        key=(frame['theme'],frame['phase']); assert key not in frames
        image_path=a.out/frame['png']; image=Image.open(image_path).convert('RGBA'); assert image.size==(320,320)
        assert [s['id'] for s in frame['specimens']]==list(ids)
        crops={}
        for item in frame['specimens']:
            assert item['role']=='Progress' and item['name'] and item['range']==([0.0,1.0,0.25] if item['known'] else None)
            x,y,w,h=item['bounds']; assert all(float(v).is_integer() for v in (x,y,w,h)) and 0<=x<x+w<=320 and 0<=y<y+h<=320
            crop=image.crop((int(x),int(y),int(x+w),int(y+h))); pixels=list(crop.getdata()); active=tuple(frame['active'])
            count=sum(tuple(v[:3])==active for v in pixels); assert count>=4, (key,item['id'],'no active pixels',count)
            crops[item['id']]={'bounds':item['bounds'],'pixels':pixels,'active_pixels':count}
        frames[key]={'crops':crops,'sha256':hashlib.sha256(image_path.read_bytes()).hexdigest()}
    assert len(frames)==8
    results={}
    for theme in ('light','dark'):
        for id in ids:
            a0=frames[theme,'normal-320']['crops'][id]; a1=frames[theme,'normal-840']['crops'][id]
            r0=frames[theme,'reduced-320']['crops'][id]; r1=frames[theme,'reduced-840']['crops'][id]
            assert a0['bounds']==a1['bounds']==r0['bounds']==r1['bounds']
            changed=sum(a!=b for a,b in zip(a0['pixels'],a1['pixels']))
            reduced_changed=sum(a!=b for a,b in zip(r0['pixels'],r1['pixels']))
            assert changed>=4,(theme,id,'normal crop did not move',changed)
            assert reduced_changed==0,(theme,id,'reduced crop changed',reduced_changed)
            results[theme+'-'+id]={'normal_changed_pixels':changed,'reduced_changed_pixels':reduced_changed,'active_pixels':[a0['active_pixels'],a1['active_pixels'],r0['active_pixels'],r1['active_pixels']],'bounds':a0['bounds']}
    print(json.dumps({'status':'PASS','adapter':report['adapter'],'window_samples':len(guard['samples']),'original_png_sha256':{t+'-'+p:f['sha256'] for (t,p),f in frames.items()},'results':results,'scope':'direct Runtime offscreen Metal; explicit track colors; no stock Gallery or live OS screen reader claim'},indent=2))
if __name__=='__main__': main()

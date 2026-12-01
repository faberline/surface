#!/usr/bin/env python3
"""Independently check native legacy FAB PNGs and semantic/action receipts."""
import argparse, hashlib, json, math
from pathlib import Path
from gallery_transport import read_png

def main():
    p=argparse.ArgumentParser(); p.add_argument('--out',required=True,type=Path); p.add_argument('--guard',required=True,type=Path); a=p.parse_args()
    report=json.loads((a.out/'report.json').read_text()); guard=json.loads(a.guard.read_text())
    assert 'backend: Metal' in report['adapter'] and guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors']
    cases=report['cases']; assert len(cases)==48
    identities={(c['theme'],c['size'],c['palette'],c['disabled']) for c in cases}
    assert identities=={(t,s,p,d) for t in ('light','dark') for s in ('small','regular','large') for p in ('surface','primary','secondary','tertiary') for d in (False,True)}
    sizes={'small':(40,48,12),'regular':(56,56,16),'large':(96,96,28)}; results=[]
    for c in cases:
        assert c['role']=='Button' and c['name']=='Add item' and c['hits']==(0 if c['disabled'] else 2)
        assert c['focused'] is None if c['disabled'] else c['focused']=='fab'
        x,y,w,h=c['face']; hx,hy,hw,hh=c['hit']; face,hit,radius=sizes[c['size']]
        assert (w,h,hw,hh,c['radius'])==(face,face,hit,hit,radius)
        expected_states={'rest'} if c['disabled'] else {'rest','hover','press','focus'}; assert set(c['images'])==expected_states
        frames={}; hashes={}
        for state,name in c['images'].items():
            path=a.out/name; width,height,rows=read_png(path.read_bytes()); assert (width,height)==(220,220)
            frames[state]=rows; hashes[state]=hashlib.sha256(path.read_bytes()).hexdigest()
        def pixel(state,x,y):
            x,y=math.floor(x),math.floor(y); assert 0<=x<220 and 0<=y<220; return list(frames[state][y][4*x:4*x+3])
        bg=c['background']; canvas=c['canvas']; expected=[round(bg[i]*bg[3]/255+canvas[i]*(1-bg[3]/255)) for i in range(3)]
        center=pixel('rest',x+w/2,y+5); assert max(abs(center[i]-expected[i]) for i in range(3))<=8, (c['theme'],c['size'],c['palette'],c['disabled'],center,expected)
        entry={'theme':c['theme'],'size':c['size'],'palette':c['palette'],'disabled':c['disabled'],'rest_face_rgb':center,'expected_rgb':expected,'png_sha256':hashes}
        if not c['disabled']:
            # Focus outline is outside the face and cannot be confused with its state layer.
            ring=pixel('focus',x+w/2,y-4); ink=c['focus_ink'][:3]
            assert max(abs(ring[i]-ink[i]) for i in range(3))<=10, (c['theme'],c['size'],ring,ink)
            # Compare native pixels outside the face; face layers and glyphs cannot satisfy this.
            outside=[]
            for py in range(max(0,math.floor(y-15)),min(220,math.ceil(y+h+16))):
                for px in range(max(0,math.floor(x-15)),min(220,math.ceil(x+w+16))):
                    if x<=px<x+w and y<=py<y+h: continue
                    if pixel('rest',px,py)!=pixel('hover',px,py): outside.append((px,py))
            assert outside, ('hover shadow unchanged',c['theme'],c['size'],c['palette'])
            entry.update({'focus_ring_rgb':ring,'hover_changed_pixels_outside_face':len(outside)})
        results.append(entry)
    print(json.dumps({'status':'PASS','adapter':report['adapter'],'window_samples':len(guard['samples']),'cases':results,'scope':'direct Runtime real-Metal pixels; normal contrast and reduced motion; no stock Gallery transport or live OS input claim'},indent=2))
if __name__=='__main__': main()

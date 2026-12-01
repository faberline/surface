#!/usr/bin/env python3
"""Independent PNG normal-section measurements for native progress specimens."""
import argparse, json, math, sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent/'tools'))
from gallery_transport import read_png

# Bilinear interpolation treats PNG samples as pixel centers. Project each RGB
# onto its actual stroke and adjacent background, then locate 50% boundaries.
def measure(rows, center, normal, color, background, radius=8):
    h=len(rows); w=len(rows[0])//4
    def bilinear(x,y):
        x-=.5; y-=.5; ix=math.floor(x); iy=math.floor(y); fx=x-ix; fy=y-iy
        if not (0<=ix<w-1 and 0<=iy<h-1): raise ValueError('probe outside PNG')
        return [sum(rows[iy+dy][(ix+dx)*4+k]*(fx if dx else 1-fx)*(fy if dy else 1-fy) for dy in (0,1) for dx in (0,1)) for k in range(3)]
    d=[color[k]-background[k] for k in range(3)]; norm=sum(v*v for v in d)
    if norm<100: raise ValueError('stroke/background contrast too low')
    def alpha(t):
        c=bilinear(center[0]+normal[0]*t,center[1]+normal[1]*t)
        return sum((c[k]-background[k])*d[k] for k in range(3))/norm
    ts=[i/20 for i in range(-radius*20,radius*20+1)]; values=[alpha(t) for t in ts]
    middle=radius*20
    if values[middle]<.65: raise ValueError('center does not contain expected stroke')
    def edge(indices):
        prev=middle
        for i in indices:
            if values[i]<.5:
                a,b=ts[prev],ts[i]; va,vb=values[prev],values[i]
                return a+(b-a)*(.5-va)/(vb-va)
            prev=i
        raise ValueError('stroke not separated from surrounding paint')
    lo=edge(range(middle-1,-1,-1)); hi=edge(range(middle+1,len(ts)))
    # Probe adjacent margins to detect overlap / another stroke.
    if max(values[:max(0,round((lo+radius-1)*20))] or [0])>.5 or max(values[min(len(values),round((hi+radius+1)*20)):] or [0])>.5:
        raise ValueError('neighboring same-colored paint makes boundary ambiguous')
    return {'width_px':round(hi-lo,3),'edges_px':[round(lo,3),round(hi,3)],'center':list(center),'normal':list(normal),'threshold':0.5,'center_coverage':round(values[middle],3)}

def probe(rows, box, geometry, shape, thickness, mode, role, color, background, rtl=False):
    x,y,w,h=(box[k] for k in ('x','y','width','height'))
    if geometry=='linear':
        if role=='active':
            # Mid-wave crest, > one stroke radius from the start/end caps.
            logical=10 if mode=='known' else 55
            if mode=='unknown' and shape=='wavy': logical=55
            px=x+(w-logical if rtl else logical)
            wave=(3 if mode=='known' else -3) if shape=='wavy' else 0
            center=(px,y+h/2+wave); normal=(0.,1.)
        else:
            logical=w*.8; center=(x+(w-logical if rtl else logical),y+h/2); normal=(0.,1.)
    else:
        angle=(-math.pi/4 if mode=='known' else math.pi/8) if role=='active' else math.pi
        # Unknown 8dp arc spans only 36deg: no cap-free cross section.
        if mode=='unknown' and role=='active' and thickness==8 and shape=='flat': raise ValueError('8dp unknown arc is too short to exclude endcaps')
        wave_room=1.6 if shape=='wavy' else 0
        radius=w/2-thickness/2-wave_room
        if role=='active' and shape=='wavy':
            cycles=round(2*math.pi*radius/15)
            disp=1.6*math.cos(angle*cycles)
            slope=-1.6*cycles*math.sin(angle*cycles)
        else: disp=0; slope=0
        c,s=math.cos(angle),math.sin(angle); dx=slope*c-(radius+disp)*s; dy=slope*s+(radius+disp)*c
        speed=math.hypot(dx,dy); normal=(dy/speed,-dx/speed)
        center=(x+w/2+(radius+disp)*c,y+h/2+(radius+disp)*s)
    result=measure(rows,center,normal,color,background,radius=8)
    result.update({'expected_dp':thickness,'role':role,'geometry':geometry,'shape':shape,'mode':mode})
    result['within_1_5px']=abs(result['width_px']-thickness)<=1.5
    return result

def main():
    p=argparse.ArgumentParser(); p.add_argument('--png',required=True,type=Path); p.add_argument('--report',required=True,type=Path); p.add_argument('--profile',required=True); p.add_argument('--background',required=True,help='R,G,B local card background'); p.add_argument('--active',required=True,help='R,G,B'); p.add_argument('--track',required=True,help='R,G,B'); a=p.parse_args()
    report=json.loads(a.report.read_text())
    if isinstance(report['profiles'],list):
        profile=next(x for x in report['profiles'] if x['profile']==a.profile); mode='known' if profile['known'] else 'unknown'; rtl=profile['rtl']
        widgets={}
        for id,item in profile['specimens'].items():
            if id in ('progress-linear-flat','progress-linear-wavy','progress-circular-flat','progress-circular-wavy') or id.startswith('progress-thickness-'):
                thick=8 if id.endswith('-eight') or id.startswith('progress-thickness-') and id.endswith('-wave') else 4
                widgets[id]={'shape':item['geometry']+'-'+item['shape'],'thickness_dp':thick,'bounds':item['layout']['bounds']}
    else:
        profile=report['profiles'][a.profile]; widgets=profile['states'][0]['widgets']; mode='known' if profile['states'][0]['state']=='known-25' else 'unknown'; rtl='rtl' in a.profile
    color=lambda v:[int(x) for x in v.split(',')]
    _,_,rows=read_png(a.png.read_bytes()); bg=color(a.background); colors={'active':color(a.active),'track':color(a.track)}; results={}
    for id,w in widgets.items():
        geom=w['shape'].split('-')[0]; shape=w['shape'].split('-')[1]; thick=w['thickness_dp']; results[id]={}
        for role in ('active','track'):
            if geom=='circular' and shape=='flat' and mode=='unknown' and role=='track':
                results[id][role]={'status':'not applicable: default unknown flat circular has no track'}; continue
            try:
                result=probe(rows,w['bounds'],geom,shape,thick,mode,role,colors[role],bg,rtl)
                result['status']='measured' if result['within_1_5px'] else 'ambiguous or unexpected width'; results[id][role]=result
            except ValueError as e: results[id][role]={'status':'ambiguous','reason':str(e)}
    print(json.dumps({'profile':a.profile,'mode':mode,'results':results},indent=2))
if __name__=='__main__': main()

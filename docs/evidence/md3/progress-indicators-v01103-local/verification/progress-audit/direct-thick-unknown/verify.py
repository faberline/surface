#!/usr/bin/env python3
"""Measure 900ms flat circular active stroke, away from arc endcaps."""
import argparse, hashlib, json, math, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT.parent/'matrix'))
sys.path.insert(0,str(ROOT.parent/'matrix/tools'))
from gallery_transport import read_png
from thickness import measure

def main():
    p=argparse.ArgumentParser(); p.add_argument('--out',required=True,type=Path); p.add_argument('--guard',required=True,type=Path); a=p.parse_args()
    report=json.loads((a.out/'report.json').read_text()); guard=json.loads(a.guard.read_text())
    assert 'backend: Metal' in report['adapter'] and guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors']
    assert len(report['frames'])==2 and {f['theme'] for f in report['frames']}=={'light','dark'}
    # At 900 ms: global rotation = .9*pi, eased quarter turn = .5*pi,
    # growth = .3, sweep fraction = .1 + .77*.3 = .331.
    # Mid-sweep angle is 1.4*pi + .331*pi = 1.731*pi. Both endpoints
    # are 59.58 degrees away. The radius is 16 dp; the 4 dp half-width
    # gives cap angular extent asin(4/16) = 14.48 degrees.
    start=1.4*math.pi; sweep=.331*2*math.pi; angle=start+sweep/2
    radius=16.; cap_extent=math.asin(4/radius)
    assert sweep/2 > cap_extent*3
    results={}
    for f in report['frames']:
        assert f['elapsed_ms']==900 and f['reduced_motion'] is False and f['role']=='Progress' and f['name']=='Unknown flat progress' and f['range'] is None and f['bounds']==[16.,16.,40.,40.]
        path=a.out/f['png']; w,h,rows=read_png(path.read_bytes()); assert (w,h)==(72,72)
        # Background above the indicator, separated from its clipped bounds.
        bg=list(rows[14][36*4:36*4+3]); assert bg != f['active']
        nx,ny=math.cos(angle),math.sin(angle); center=(36+radius*nx,36+radius*ny)
        measurement=measure(rows,center,(nx,ny),f['active'],bg,radius=8)
        assert abs(measurement['width_px']-8.)<=1.5, (f['theme'],measurement)
        results[f['theme']]={'measurement':measurement,'background_rgb':bg,'active_rgb':f['active'],'png_sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
    print(json.dumps({'status':'PASS','adapter':report['adapter'],'window_samples':len(guard['samples']),'angle_deg':math.degrees(angle),'arc_sweep_deg':math.degrees(sweep),'center_to_endcap_deg':math.degrees(sweep/2),'estimated_cap_half_angle_deg':math.degrees(cap_extent),'results':results,'scope':'direct Runtime 900ms unknown flat circular, no explicit track; offscreen Metal; one cross section per theme'},indent=2))
if __name__=='__main__': main()

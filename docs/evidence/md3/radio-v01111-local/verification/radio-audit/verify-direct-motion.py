#!/usr/bin/env python3
"""Check saved Radio Metal motion images and guard data without launching an app."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import sys

sys.path.insert(0,str(Path(__file__).resolve().parent.parent/'carousel-audit/matrix/tools'))
from gallery_transport import read_png

WEEKLY='radio-demo-weekly'
MONTHLY='radio-demo-monthly'
STATES=[('normal-before',0.0),('normal-start',16.0),('normal-middle',64.0),('normal-end',1000.0),('reduced-immediate',16.0)]

def require(ok,message):
    if not ok: raise ValueError(message)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--out',type=Path,required=True)
    p.add_argument('--guard',type=Path,required=True)
    p.add_argument('--binary-sha256',required=True)
    a=p.parse_args()
    require(re.fullmatch(r'[0-9a-f]{64}',a.binary_sha256) is not None,'invalid binary hash')
    guard=json.loads(a.guard.resolve(strict=True).read_text())
    samples = guard.get("samples")
    require(guard.get("binary_sha256") == a.binary_sha256
            and guard.get("status") == 0 and guard.get("errors") == []
            and isinstance(samples, list) and samples, "guard identity or exit differs")
    strong = "binary_sha256_after" in guard
    if strong:
        require(guard["binary_sha256_after"] == a.binary_sha256
                and guard.get("owned_samples", 0) > 0
                and all(type(sample) is list and not sample for sample in samples)
                and guard.get("visible_owned_windows") == []
                and guard.get("remaining_observed_processes") == {},
                "binary, window or descendant proof differs")
    else:
        require(all(type(sample) is int and sample == 0 for sample in samples),
                "provisional zero-window samples differ")
    root=a.out.resolve(strict=True)
    require(root.is_dir() and not a.out.is_symlink(),'output directory invalid')
    report=json.loads((root/'report.json').read_text())
    require(report.get('backend')=='Metal' and 'Apple' in report.get('adapter','') and 'backend: Metal' in report['adapter'],'Apple Metal not reported')
    require(report.get('route')=={'show':'radio-demo-show','group':'radio-demo-frequency','initial_selection':WEEKLY,'arrow_target':MONTHLY},'route differs')
    normal,reduced=report.get('normal_frames'),report.get('reduced_frames')
    require(isinstance(normal,list) and len(normal)==4 and isinstance(reduced,list) and len(reduced)==1,'frame inventory differs')
    frames=normal+reduced
    require({x.name for x in root.iterdir() if x.suffix.lower()=='.png'}=={label+'.png' for label,_ in STATES},'PNG inventory differs')
    hashes,probes={},{}
    for i,(frame,(label,ms)) in enumerate(zip(frames,STATES)):
        require(frame.get('label')==label and frame.get('time_ms')==ms and frame.get('png')==label+'.png'
                and frame.get('viewport')==frame.get('png_dimensions')==[960,804],'frame metadata differs: '+label)
        require(frame.get('focus')==(WEEKLY if i==0 else MONTHLY)
                and frame.get('checked')=={WEEKLY:i==0,MONTHLY:i!=0},'focus or checked state differs: '+label)
        path=root/frame['png']; require(path.is_file() and not path.is_symlink(),'PNG missing or unsafe')
        hashes[label]=sha(path)
        width,height,rows=read_png(path.read_bytes())
        require((width,height)==(960,804),'PNG dimensions differ')
        def pixel(x,y): return list(rows[y][x*4:x*4+4])
        values={}
        for target in (WEEKLY,MONTHLY):
            b=frame['dot_bounds'][target]
            require(isinstance(b,list) and len(b)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in b)
                    and b[2]>=0 and b[3]>=0 and abs(b[2]-b[3])<.01,'dot geometry differs')
            x,y=math.floor(b[0]+b[2]/2),math.floor(b[1]+b[3]/2)
            require(1<=x<959 and 1<=y<803,'dot center outside PNG')
            center=pixel(x,y); patch=[pixel(x+dx,y+dy) for dy in (-1,0,1) for dx in (-1,0,1)]
            require(center==frame['dot_center_rgba'][target],'reported center disagrees with actual PNG')
            values[target]={'bounds':b,'point':[x,y],'center_rgba':center,'patch_rgba':patch}
        ring=frame['focus_ring_bounds']; x=math.floor(ring[0]+ring[2]/2); y=math.floor(ring[1]+1.5)
        require(0<=x<960 and 0<=y<804 and pixel(x,y)==frame['focus_ring_top_rgba'],'focus ring pixel differs')
        values['focus_ring']={'bounds':ring,'point':[x,y],'rgba':pixel(x,y)}
        probes[label]=values
    def widths(i): return tuple(frames[i]['dot_bounds'][t][2] for t in (WEEKLY,MONTHLY))
    for i in (0,1): require(abs(widths(i)[0]-10)<.1 and widths(i)[1]<.1,'initial geometry differs')
    require(all(.1<w<9.9 for w in widths(2)),'64ms must contain two partial dots')
    for i in (3,4): require(widths(i)[0]<.1 and abs(widths(i)[1]-10)<.1,'settled/reduced geometry differs')
    selected=[101,85,143,255]; empty=[253,247,255,255]
    require(probes['normal-before'][WEEKLY]['center_rgba']==selected and probes['normal-before'][MONTHLY]['center_rgba']==empty
            and probes['normal-end'][WEEKLY]['center_rgba']==empty and probes['normal-end'][MONTHLY]['center_rgba']==selected
            and all(probes['normal-middle'][t]['center_rgba']==selected for t in (WEEKLY,MONTHLY)),'dot pixels do not show expected transition')
    require((root/'normal-end.png').read_bytes()==(root/'reduced-immediate.png').read_bytes(),'settled and reduced PNG bytes differ')
    print(json.dumps({'status':'PASS','backend':'Apple Metal (reported)','guard_mode':'strong' if strong else 'provisional',
        'guard_sha256':sha(a.guard),'binary_sha256':a.binary_sha256,'zero_window_samples':len(guard['samples']),
        'report_sha256':sha(root/'report.json'),'original_png_sha256':hashes,'probes':probes,
        'limits':['Timing, focus and selection come from the saved fixture report; the verifier does not independently replay them.',
                  'The fixture report has no action counter, so absence of extra actions is not independently established.',
                  'Provisional guard does not bind pre/post binary reads or descendant cleanup unless strong fields are present.',
                  'Offscreen Metal does not establish stock host transport, physical input or spoken accessibility.',
                  'A separate exact build/source binder is required.']},indent=2))

if __name__=='__main__': main()

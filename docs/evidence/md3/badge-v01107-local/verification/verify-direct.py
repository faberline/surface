#!/usr/bin/env python3
"""Read saved direct Gallery Badge frames and their guard; never launches an app."""
import argparse
import hashlib
import json
import math
import re
from pathlib import Path
from PIL import Image

OWNER = 'badge-motion-owner'
ORDER = [('normal-full',0,True),('normal-ack',0,False),('normal-exit-36',36,False),('normal-exit-104',104,False),('normal-reverse-start-104',104,True),('normal-reverse-140',140,True),('normal-restored-904',904,True),('normal-clear-start-904',904,False),('normal-clear-2504',2504,False),('reduced-full',0,True),('reduced-clear',0,False)]

def need(ok, message):
    if not ok:
        raise ValueError(message)

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def crop_box(value, viewport):
    need(isinstance(value,list) and len(value)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in value), 'invalid face bounds')
    x,y,w,h=value
    need(w>0 and h>0 and x>=0 and y>=0 and x+w<=viewport[0] and y+h<=viewport[1], 'face outside viewport')
    box=(math.floor(x),math.floor(y),math.ceil(x+w),math.ceil(y+h))
    need(0<=box[0]<box[2]<=viewport[0] and 0<=box[1]<box[3]<=viewport[1], 'invalid pixel crop')
    return box

def delta(a,b):
    need(a.size==b.size, 'crop size differs')
    changed=0; total=0
    for x,y in zip(a.getdata(),b.getdata()):
        if x!=y: changed+=1
        total+=sum(abs(i-j) for i,j in zip(x,y))
    return {'changed_pixels':changed,'rgb_distance':total}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--out',required=True,type=Path,help='capture directory containing report.json and original PNGs')
    p.add_argument('--guard',required=True,type=Path,help='guard.json from guarded fixture run')
    p.add_argument('--binary-sha256',required=True,help='independently pinned fixture binary SHA-256')
    args=p.parse_args(); root=args.out.resolve(strict=True)
    need(re.fullmatch('[0-9a-f]{64}',args.binary_sha256) is not None,'invalid binary SHA-256')
    guard=json.loads(args.guard.read_text()); need(guard['binary_sha256']==args.binary_sha256 and guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors'],'guard failed or binary differs')
    report=json.loads((root/'report.json').read_text()); need('Metal' in report['adapter'] and report['viewport']==[640,620] and report['reduced_viewport']==[320,620],'adapter or viewport differs')
    samples=report['samples']; need([x['label'] for x in samples]==[x[0] for x in ORDER],'sample order differs')
    images={}; hashes={}; boxes={}
    for item,(label,clock,unread) in zip(samples,ORDER):
        reduced=label.startswith('reduced-'); viewport=[320,620] if reduced else [640,620]
        need(item['clock_ms']==clock and item['viewport']==viewport and item['reduced_motion'] is reduced,'sample clock or mode differs: '+label)
        need(item['owner']==OWNER and item['owner_role']=='Button' and item['focus']==OWNER and item['owner_name']==('收件匣，7 則未讀' if unread else '收件匣'),'recorded owner semantics differ: '+label)
        present=label not in ('normal-clear-2504','reduced-clear')
        need(item['face_present'] is present,'recorded face presence differs: '+label)
        if present:
            logical=item['face_logical']; need(item['face_excluded_from_accessibility_frame'] is True and logical['name']=='' and logical['focusable'] is False,'recorded face accessibility differs: '+label)
            boxes[label]=crop_box(item['face_bounds'],viewport)
        else:
            need(item['face_bounds'] is None and item['face_logical'] is None and item['face_excluded_from_accessibility_frame'] is None,'cleared face metadata differs')
        filename=label+'.png'; need(item['png']==filename,'PNG name differs'); path=root/filename
        need(path.is_file() and not path.is_symlink(),'missing PNG: '+filename)
        with Image.open(path) as im:
            need(im.format=='PNG' and im.mode=='RGBA' and list(im.size)==viewport,'PNG format or dimensions differ: '+filename)
            images[label]=im.convert('RGB')
        hashes[filename]=digest(path)
    normal_box=boxes['normal-full']; need(all(boxes[k]==normal_box for k,_,_ in ORDER if k.startswith('normal-') and k in boxes),'normal face geometry differs')
    base=images['normal-full'].crop(normal_box)
    def diff(label): return delta(base,images[label].crop(normal_box))
    metrics={label:diff(label) for label,_,_ in ORDER if label.startswith('normal-') and label!='normal-full'}
    need(metrics['normal-ack']['rgb_distance']==0,'full and immediate acknowledgement pixels differ')
    need(0<metrics['normal-exit-36']['rgb_distance']<metrics['normal-exit-104']['rgb_distance'],'normal exit did not fade')
    need(metrics['normal-reverse-start-104']['rgb_distance']==metrics['normal-exit-104']['rgb_distance'],'reversal did not start at current pixels')
    need(metrics['normal-reverse-140']['rgb_distance']<metrics['normal-exit-104']['rgb_distance'],'reversal did not approach full')
    need(metrics['normal-restored-904']['rgb_distance']==0 and metrics['normal-clear-start-904']['rgb_distance']==0,'restored or clear-start pixels differ')
    need(metrics['normal-clear-2504']['changed_pixels']>0,'cleared face pixels did not change')
    reduced_box=boxes['reduced-full']; reduced=delta(images['reduced-full'].crop(reduced_box),images['reduced-clear'].crop(reduced_box)); need(reduced['changed_pixels']>0,'reduced face pixels did not change')
    print(json.dumps({'status':'PASS','independent_pixels':{'normal_crop':normal_box,'normal':metrics,'reduced_crop':reduced_box,'reduced':reduced,'png_sha256':hashes},'reported_runtime_checks':{'owner_focus_and_names':'PASS','face_accessibility_frame_exclusion':'PASS','authored_clock_and_motion_modes':'PASS'},'guard':{'binary_sha256':guard['binary_sha256'],'window_samples':len(guard['samples'])},'limits':['PNG readback does not independently drive input or inspect the accessibility tree','authored time does not prove live host timing or screen-reader speech']},indent=2,ensure_ascii=False))
if __name__=='__main__': main()

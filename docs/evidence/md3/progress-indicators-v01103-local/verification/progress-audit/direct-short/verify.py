#!/usr/bin/env python3
"""Verify direct Gallery wheel receipts and native Metal screenshot pixels."""
import argparse,hashlib,json,math,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parent
sys.path.insert(0,str(ROOT.parent/'matrix/tools'))
from gallery_transport import read_png

def main():
 p=argparse.ArgumentParser(); p.add_argument('--out',required=True,type=Path); p.add_argument('--guard',required=True,type=Path); a=p.parse_args()
 report=json.loads((a.out/'report.json').read_text()); guard=json.loads(a.guard.read_text())
 assert 'backend: Metal' in report['adapter'] and guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors']
 cases=report['cases']; assert len(cases)==4 and {(c['viewport'][0],c['known']) for c in cases}=={(320,True),(320,False),(260,True),(260,False)}
 results={}
 for c in cases:
  width,height=c['viewport']; assert height==480 and c['dark'] and c['rtl'] and c['text_scale']==2
  assert c['wheel_position']==[160,440] and c['wheel_delta']==[0,60] and c['scroll_after']>c['scroll_before'] and c['wheel']
  assert c['after_bounds'][1]<c['before_bounds'][1]
  assert len(c['semantics'])==4 and all(x['role']=='Progress' and not x['focusable'] and x['range']==([0.,1.,0.25] if c['known'] else None) for x in c['semantics'])
  files={}
  for key in ('before_png','after_png'):
   path=a.out/c[key]; w,h,rows=read_png(path.read_bytes()); assert (w,h)==(width,480); files[key]={'sha256':hashlib.sha256(path.read_bytes()).hexdigest()}
   if key=='after_png':
    x,y,bw,bh=c['after_bounds']; cx,cy,cw,ch=c['after_clip']; assert x>=0 and y>=0 and x+bw<=w and y+bh<=h and x>=cx-.5 and y>=cy-.5 and x+bw<=cx+cw+.5 and y+bh<=cy+ch+.5
    count=sum(max(abs(rows[py][px*4+i]-[207,189,254][i]) for i in range(3))<=12 for py in range(math.ceil(y),math.floor(y+bh)) for px in range(math.ceil(x),math.floor(x+bw)))
    assert count>=4,('no active pixels',c['viewport'],c['known'],count); files[key]['active_pixels']=count
  results[f"{width}-{'known' if c['known'] else 'unknown'}"]={'scroll_before':c['scroll_before'],'scroll_after':c['scroll_after'],'wheel_events':len(c['wheel']),'target_before':c['before_bounds'],'target_after':c['after_bounds'],'linear_width':c['linear_width'],'files':files}
 assert all(next(c for c in cases if c['viewport'][0]==260 and c['known']==k)['linear_width']<next(c for c in cases if c['viewport'][0]==320 and c['known']==k)['linear_width'] for k in (True,False)),'no width reflow'
 print(json.dumps({'status':'PASS','adapter':report['adapter'],'window_samples':len(guard['samples']),'cases':results,'scope':'direct Runtime<Gallery> offscreen Metal, dispatched logical wheel input; no OS wheel/device or stock transport claim'},indent=2))
if __name__=='__main__': main()

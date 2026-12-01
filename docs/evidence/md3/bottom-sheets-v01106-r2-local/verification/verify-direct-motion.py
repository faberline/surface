#!/usr/bin/env python3
"""Read direct Bottom Sheet motion PNGs and guard without launching an app."""
import argparse, hashlib, json, math, re
from pathlib import Path
from PIL import Image

STANDARD=[('standard-peek',0,True),('standard-start-0',0,False),('standard-40',40,False),('standard-100',100,False),('standard-200',200,False),('standard-300',300,False),('standard-expanded-400',400,False)]
MODAL=[('modal-expanded',0,True),('modal-start-0',0,False),('modal-70',70,False),('modal-175',175,False),('modal-280',280,False),('modal-closed-350',350,False)]
REDUCED=[('standard-reduced-expanded',0,True),('modal-reduced-closed',0,True)]
HANDLE='bottom-sheet-demo-panel-handle'; OPEN='bottom-sheet-demo-open'
EXPECTED={'standard_400_ms':[[40,.09348],[100,.772831],[200,.950612],[300,.9914]],'modal_350_ms':[[70,.635701],[175,.950612],[280,.994801]]}

def need(ok,msg):
    if not ok: raise ValueError(msg)
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def bounds(row,size):
    b=row['panel'];need(isinstance(b,list) and len(b)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in b),'invalid panel bounds')
    x,y,w,h=b;need(w>0 and h>0 and x>=-.75 and y>=-.75 and x+w<=size[0]+.75 and y+h<=size[1]+.75,'panel outside viewport');return b

def crop_at(panel,offset,size):
    x,y,w,h=panel;px=math.floor(x+w-offset[0]);py=math.floor(y+offset[1]);box=(px-6,py-6,px+6,py+6)
    need(box[0]>=math.ceil(x) and box[1]>=math.ceil(y) and box[2]<=math.floor(x+w) and box[3]<=math.floor(y+h),'probe not fully inside endpoint panel')
    need(0<=box[0]<box[2]<=size[0] and 0<=box[1]<box[3]<=size[1],'probe outside image');return box

def difference(a,b,box):
    one=a.crop(box);two=b.crop(box);diff=[sum(abs(x-y) for x,y in zip(p,q)) for p,q in zip(one.getdata(),two.getdata())]
    return {'box':list(box),'changed_pixels':sum(d>0 for d in diff),'rgb_distance':sum(diff)}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--out',required=True,type=Path);p.add_argument('--guard',required=True,type=Path);p.add_argument('--binary-sha256',required=True);a=p.parse_args();root=a.out.resolve(strict=True)
    need(re.fullmatch('[0-9a-f]{64}',a.binary_sha256) is not None,'invalid binary SHA-256');guard=json.loads(a.guard.read_text())
    need(guard['binary_sha256']==a.binary_sha256 and guard['status']==0 and guard['samples'] and not any(guard['samples']) and not guard['errors'],'guard or binary pin differs')
    report=json.loads((root/'report.json').read_text());ref_bytes=report['reference'].encode();need(hashlib.sha256(ref_bytes).hexdigest()==guard['reference_sha256'] and json.loads(ref_bytes)==EXPECTED,'reference digest or fractions differ')
    need('backend: Metal' in report['adapter'] and report['standard_expected_ms']==400 and report['modal_expected_ms']==350,'adapter or duration differs')
    rows=report['frames'];order=STANDARD+MODAL+REDUCED;need([x['label'] for x in rows]==[x[0] for x in order],'frame labels/order differ')
    pictures={};hashes={};by={}
    for row,(label,ms,reduced) in zip(rows,order):
        size=[320,580] if label.startswith('modal-') else [960,760];need(row['clock_ms']==ms and row['reduced_motion'] is reduced and row['viewport']==size and row['png']==label+'.png','frame metadata differs: '+label)
        f=root/(label+'.png');need(f.is_file() and not f.is_symlink(),'missing original PNG: '+label)
        with Image.open(f) as img:
            need(img.format=='PNG' and img.mode=='RGBA' and list(img.size)==size,'PNG dimensions or format differ: '+label);pictures[label]=img.convert('RGB')
        hashes[f.name]=digest(f);by[label]=row
        if label not in ('modal-closed-350','modal-reduced-closed'): bounds(row,size)
    start=bounds(by['standard-peek'],[960,760]);end=bounds(by['standard-expanded-400'],[960,760]);need(abs(start[3]-206)<=.75 and abs(end[3]-624)<=.75,'standard endpoints differ')
    for ms,fraction in EXPECTED['standard_400_ms']:
        row=by[f'standard-{ms}'];need(abs(bounds(row,[960,760])[3]-(206+(624-206)*fraction))<=.75 and row['focus']==HANDLE,'recorded standard frame differs')
    need(by['standard-peek']['focus']==by['standard-start-0']['focus']==by['standard-expanded-400']['focus']==by['standard-reduced-expanded']['focus']==HANDLE,'recorded standard focus differs')
    need(abs(bounds(by['standard-start-0'],[960,760])[3]-206)<=.75 and abs(bounds(by['standard-reduced-expanded'],[960,760])[3]-624)<=.75,'recorded standard start or snap differs')
    modal=bounds(by['modal-expanded'],[320,580]);need(abs(modal[3]-556)<=.75 and abs(bounds(by['modal-start-0'],[320,580])[3]-556)<=.75,'modal starting geometry differs')
    for ms,fraction in EXPECTED['modal_350_ms']:
        need(abs(bounds(by[f'modal-{ms}'],[320,580])[3]-556*(1-fraction))<=.75,'recorded modal frame differs')
    for label in ('modal-closed-350','modal-reduced-closed'):need(by[label]['panel'] is None and by[label]['focus']==OPEN,'recorded modal close/focus differs')
    need(by['modal-expanded']['focus']=='bottom-sheet-demo-panel-close','recorded initial modal focus differs')
    wide_box=crop_at(end,(24,50),[960,760]);modal_box=crop_at(modal,(24,50),[320,580])
    need(wide_box[3]<start[1],'wide probe overlaps initial Peek panel')
    wide=difference(pictures['standard-peek'],pictures['standard-300'],wide_box)
    normal_exit=difference(pictures['modal-expanded'],pictures['modal-280'],modal_box)
    reduced_exit=difference(pictures['modal-expanded'],pictures['modal-reduced-closed'],modal_box)
    need(wide['changed_pixels']>0 and normal_exit['changed_pixels']>0 and reduced_exit['changed_pixels']>0,'interior paint probe did not change')
    print(json.dumps({'status':'PASS','independent_png_pixels':{'standard_peek_to_300':wide,'modal_expanded_to_280':normal_exit,'modal_expanded_to_reduced_closed':reduced_exit,'png_sha256':hashes},'recorded_runtime_only':['focus and keyboard dispatch','timed geometry and reduced preference','source and fixture pins'], 'guard':{'binary_sha256':guard['binary_sha256'],'reference_sha256':guard['reference_sha256'],'window_samples':len(guard['samples'])},'limits':['fixed interior pixel probes do not independently prove the easing curve or accessibility','source and build identity require separate receipts','no stock Gallery transport, physical touch or spoken screen-reader output']},indent=2))
if __name__=='__main__': main()

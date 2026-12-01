"""Independently read M427/M428 circular color receipts and original PNGs."""
import argparse, hashlib, json, math, re
from pathlib import Path
from PIL import Image

REPORT='browser-material-progress-circular-colors.json'
ACTIVE=[0,96,80]; TRACK=[178,223,219]
SPECIMENS=[
 ('progress-circular-custom','自訂色圓形進度',True,True,True),
 ('progress-circular-custom-flat','自訂色平直圓形進度',True,True,False),
 ('progress-circular-active-only','自訂前景圓形進度',True,False,False),
 ('progress-circular-track-only','自訂軌道圓形進度',False,True,True),
]
def need(ok,msg):
    if not ok: raise ValueError(msg)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def nums(v,n,label):
    need(isinstance(v,list) and len(v)==n and all(type(x) in (int,float) and math.isfinite(x) for x in v),label); return v
def rgb(v,label):
    need(isinstance(v,list) and len(v)==3 and all(type(x) is int and 0<=x<=255 for x in v),label); return v

def semantics(ax,ident,name,known):
    need(isinstance(ax,dict) and ax.get('id')==ident and ax.get('name')==name and ax.get('dom_role')=='Progress' and ax.get('dom_tab_index') is None and ax.get('chrome_role')=='progressbar' and ax.get('chrome_name')==name and ax.get('chrome_focusable') is not True and ax.get('chrome_value')==(0.25 if known else None),'progress AX identity or value differs')
    p=ax.get('projected'); need(isinstance(p,dict) and p.get('count')==1 and p.get('label')==name and p.get('tab') is None and p.get('action') is None and p.get('controls')==0,'projected progress is not passive')
    a=ax.get('authored_range')
    if known:
        need(isinstance(a,dict) and a.get('min')==0 and a.get('max')==1 and a.get('value')==.25 and p.get('min')=='0' and p.get('max')=='1' and p.get('now') is not None and float(p['now'])==.25 and ax.get('chrome_min')==0 and ax.get('chrome_max')==1,'determinate range differs')
    else:
        need(a is None and all(p.get(k) is None for k in ('min','max','now')) and ax.get('chrome_value') is None,'indeterminate range differs')

def frame(root,row,known):
    need(isinstance(row,dict),'profile missing'); compact=not known
    name='material-progress-circular-custom-dark-rtl-unknown.png' if compact else 'material-progress-circular-custom-light-known.png'
    viewport=[320,724] if compact else [960,844]; size=[v*2 for v in viewport]
    need(row.get('file')==name and row.get('errors')==[] and row.get('viewport')==viewport and row.get('dpr')==2 and row.get('png_size')==size,'profile or PNG dimensions differ')
    canvas=nums(row.get('canvas'),4,'canvas differs'); need(canvas==[0,44,viewport[0],viewport[1]-44],'canvas geometry differs')
    observed=row.get('observed'); need(isinstance(observed,dict) and observed.get('dark') is compact and observed.get('rtl') is compact and observed.get('text_scale')==(2 if compact else 1) and observed.get('reduced_motion') is compact and observed.get('running') is False and observed.get('known') is known and observed.get('value')==.25,'observed state differs')
    theme_active=rgb(row.get('theme_active'),'theme active differs'); theme_track=rgb(row.get('theme_track'),'theme track differs')
    rows=row.get('specimens'); need(isinstance(rows,list) and len(rows)==len(SPECIMENS),'specimen inventory differs')
    with Image.open(root/name) as raw:
        need(raw.format=='PNG' and raw.mode in ('RGB','RGBA') and list(raw.size)==size,'original PNG differs'); image=raw.convert('RGB')
    result=[]
    for item,(ident,label,custom_active,custom_track,wavy) in zip(rows,SPECIMENS):
        need(isinstance(item,dict) and (item.get('id'),item.get('name'))==(ident,label) and item.get('custom_active') is custom_active and item.get('custom_track') is custom_track and item.get('wavy') is wavy,'specimen identity differs')
        semantics(item.get('ax'),ident,label,known)
        x,y,w,h=nums(item.get('absolute_bounds'),4,'invalid specimen bounds'); expected_diameter=48 if wavy else 40
        need(abs(w-expected_diameter)<.01 and abs(h-expected_diameter)<.01 and x>=canvas[0] and y>=canvas[1] and x+w<=canvas[0]+canvas[2]+.5 and y+h<=canvas[1]+canvas[3]+.5,'specimen outside visible canvas or wrong size')
        box=[math.ceil(x*2),math.ceil(y*2),math.floor((x+w)*2),math.floor((y+h)*2)]
        need(0<=box[0]<box[2]<=size[0] and 0<=box[1]<box[3]<=size[1],'pixel bounds differ')
        receipt=item.get('pixels'); has_track=known or wavy or custom_track
        need(isinstance(receipt,dict) and receipt.get('bounds_px')==box and receipt.get('tolerance_rgb_distance')==12 and receipt.get('track_expected') is has_track,'pixel receipt differs')
        counts={}
        for key,expected in [('active',ACTIVE if custom_active else theme_active),('track',TRACK if custom_track else theme_track)]:
            entry=receipt.get(key); need(isinstance(entry,dict) and entry.get('rgb')==expected and type(entry.get('count')) is int,'color receipt differs')
            hits=[]
            for py in range(box[1],box[3]):
                for px in range(box[0],box[2]):
                    actual=image.getpixel((px,py))
                    if sum(abs(a-b) for a,b in zip(actual,expected))<=12: hits.append((px,py,actual))
            need(len(hits)==entry['count'] and (len(hits)>20 if key=='active' or has_track else len(hits)==0),'color pixel count differs')
            sample=entry.get('sample')
            need((sample=={'pixel':[hits[0][0],hits[0][1]],'rgb':list(hits[0][2])}) if hits else sample is None,'first color sample differs')
            counts[key]=len(hits)
        result.append({'id':ident,'bounds_px':box,'counts':counts,'track_expected':has_track})
    return {'png_sha256':sha(root/name),'png_size':size,'theme_active':theme_active,'theme_track':theme_track,'specimens':result}

def verify_progress_circular_colors(artifacts,browser=None):
    root=Path(artifacts); path=root/REPORT; report=json.loads(path.read_text()); actual=report.get('browser')
    need(isinstance(actual,str) and re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',actual) and (browser is None or browser==actual),'Chrome identity differs')
    need(report.get('steps')==['M427','M428'] and report.get('errors')==[[],[]],'steps or errors differ')
    return {'scope':'Offline original PNGs and recorded receipts; AX and state observations depend on live Browser execution.','browser':actual,'report_sha256':sha(path),'known':frame(root,report.get('known'),True),'unknown':frame(root,report.get('unknown'),False),'limits':['No time-separated reduced-motion proof.','Palette and accessibility state are recorded observations, not independently queried here.','The same pixel check keeps the default flat unknown track transparent and requires the explicit custom flat track.']}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('artifacts',type=Path); p.add_argument('--browser'); a=p.parse_args()
    print(json.dumps(verify_progress_circular_colors(a.artifacts,a.browser),indent=2,ensure_ascii=False))

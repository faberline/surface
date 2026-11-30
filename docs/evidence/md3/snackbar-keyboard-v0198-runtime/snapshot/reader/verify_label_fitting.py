"""Independently inspect q97 label-fitting JSON and original Chrome PNGs."""
import hashlib, json, math, re
from pathlib import Path
from PIL import Image

IDS=['tabs-demo-overview','tabs-demo-lock','tabs-demo-activity','tabs-demo-people','tabs-demo-history','tabs-demo-all','tabs-demo-private','tabs-demo-unread','tabs-demo-mentions','tabs-demo-archived']
def need(ok, message):
    if not ok: raise ValueError(message)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def rect(v):
    need(isinstance(v,list) and len(v)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in v) and v[2]>0 and v[3]>0,'invalid rectangle')
    return v
def contains(a,b):
    x,y,w,h=a; X,Y,W,H=b
    return X>=x-.75 and Y>=y-.75 and X+W<=x+w+.75 and Y+H<=y+h+.75

def verify_label_fitting(artifacts, browser=None):
    root=Path(artifacts); path=root/'browser-material-tab-label-fitting.json'; r=json.loads(path.read_text())
    need(re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',r.get('browser','')) and (browser is None or browser==r['browser']),'browser differs')
    need(r['steps']==['M417','M418'] and r['errors']==[],'steps or errors differ')
    for profile in ('wide','compact'):
        rows=r[profile]; need(isinstance(rows,list) and [x['id'] for x in rows]==IDS,'label inventory differs')
        for item in rows:
            target=rect(item['tab']); label=rect(item['label'])
            need(target[2]>=48 and target[3]>=48 and label[3]<=81 and contains(target,label),'target or label geometry differs')
    result={}
    for profile,ident,name,size in [('wide','tabs-demo-overview','material-tabs-fitting-wide-light-200.png',(1920,1688)),('compact','tabs-demo-history','material-tabs-fitting-compact-dark-rtl-200.png',(640,2008))]:
        item=r[profile+'_picture']; need(item['id']==ident and item['file']==name and item['dpr']==2,'picture identity differs')
        color=item['color']; need(isinstance(color,list) and len(color)==3 and all(type(x)==int and 0<=x<=255 for x in color),'color differs')
        canvas=rect(item['canvas']); x,y,w,h=rect(item['label']); scale=2
        box=tuple(math.floor(v*scale+0.5) for v in (canvas[0]+x,canvas[1]+y,canvas[0]+x+w,canvas[1]+y+h))
        with Image.open(root/name) as im:
            need(im.format=='PNG' and im.mode in ('RGB','RGBA') and im.size==size and 0<=box[0]<box[2]<=im.width and 0<=box[1]<box[3]<=im.height,'PNG dimensions or sample differs')
            count=sum(px==tuple(color) for px in im.convert('RGB').crop(box).getdata())
        need(count==item['pixels'] and count>50,'label paint differs')
        result[profile]={'png_sha256':sha(root/name),'pixels':count,'sample_px':list(box)}
    return {'report_sha256':sha(path),'frames':result,'scope':'Offline geometry and pixel checks; keyboard and accessibility behavior relies on live replay.'}

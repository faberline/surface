import hashlib, json, math, re
from pathlib import Path
from PIL import Image

def need(ok, message):
    if not ok: raise ValueError(message)
def read(p): return json.loads(p.read_text())
def digest(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def rect(v):
    need(isinstance(v,list) and len(v)==4 and all(type(x) in (int,float) and math.isfinite(x) for x in v) and v[2]>0 and v[3]>0,'invalid rectangle')
    return v
def color(v):
    need(isinstance(v,list) and len(v)==3 and all(type(x) is int and 0<=x<=255 for x in v),'invalid RGB'); return tuple(v)
def contained(a,b):
    return b[0]>=a[0]-.75 and b[1]>=a[1]-.75 and b[0]+b[2]<=a[0]+a[2]+.75 and b[1]+b[3]<=a[1]+a[3]+.75
def image(path,size):
    im=Image.open(path); need(im.format=='PNG' and im.mode in ('RGB','RGBA') and im.size==size,'PNG format or dimensions differ'); return im.convert('RGB')
def crop_box(canvas, bounds, size):
    x,y,w,h=rect(bounds); cx,cy,_,_=rect(canvas)
    box=tuple(math.floor(v*2+.5) for v in (cx+x,cy+y,cx+x+w,cy+y+h))
    need(0<=box[0]<box[2]<=size[0] and 0<=box[1]<box[3]<=size[1],'PNG crop outside frame'); return box
def browser_identity(value): return isinstance(value,str) and re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',value)

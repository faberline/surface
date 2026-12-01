"""Read q106 M429/M430 receipts and original PNGs without launching Chrome."""
import argparse,hashlib,json,math,re
from pathlib import Path
from PIL import Image

def need(ok,msg):
    if not ok: raise ValueError(msg)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def nums(v,n,label):
    need(isinstance(v,list) and len(v)==n and all(type(x) in (int,float) and math.isfinite(x) for x in v),label);return v
def rgb(v,label):
    need(isinstance(v,list) and len(v)==3 and all(type(x) is int and 0<=x<=255 for x in v),label);return v

def semantics(ax,ident,name,known):
    need(isinstance(ax,dict) and ax.get('id')==ident and ax.get('name')==name and ax.get('dom_role')=='Progress' and ax.get('dom_tab_index') is None and ax.get('chrome_role')=='progressbar' and ax.get('chrome_name')==name and ax.get('chrome_focusable') is not True and ax.get('chrome_value')==(0.25 if known else None),'progress AX identity or value differs')
    p=ax.get('projected'); need(isinstance(p,dict) and p.get('count')==1 and p.get('label')==name and p.get('tab') is None and p.get('action') is None and p.get('controls')==0,'projected progress is not passive')
    a=ax.get('authored_range')
    if known:
        need(isinstance(a,dict) and a.get('min')==0 and a.get('max')==1 and a.get('value')==.25 and p.get('min')=='0' and p.get('max')=='1' and p.get('now') is not None and float(p['now'])==.25 and ax.get('chrome_min')==0 and ax.get('chrome_max')==1,'determinate range differs')
    else:
        need(a is None and all(p.get(k) is None for k in ('min','max','now')) and ax.get('chrome_value') is None,'indeterminate range differs')

CASES=[
 ('progress-thickness-linear-default','線形四進度','linear-default',False,False,4),
 ('progress-thickness-linear-eight','線形八進度','linear-eight',False,False,8),
 ('progress-thickness-linear-wave','線形波形八進度','linear-wave',False,True,8),
 ('progress-thickness-circular-default','圓形四進度','circular-default',True,False,4),
 ('progress-thickness-circular-eight','圓形八進度','circular-eight',True,False,8),
 ('progress-thickness-circular-wave','圓形波形八進度','circular-wave',True,True,8),
]
def frame(root,profile,known):
    need(isinstance(profile,dict) and profile.get('errors')==[],'profile errors differ');compact=not known
    observed=profile.get('observed');need(isinstance(observed,dict) and observed.get('dark') is compact and observed.get('rtl') is compact and observed.get('text_scale')==(2 if compact else 1) and observed.get('reduced_motion') is compact and observed.get('known') is known and observed.get('running') is False and observed.get('value')==.25,'observed profile differs')
    active=rgb(profile.get('active'),'active color differs');track=rgb(profile.get('track'),'track color differs')
    rows=profile.get('specimens');need(isinstance(rows,list) and len(rows)==6,'specimen inventory differs')
    viewport=[320,724] if compact else [960,844];size=[v*2 for v in viewport];out=[]
    for row,(ident,name,suffix,circular,wavy,thickness) in zip(rows,CASES):
        filename='material-progress-thickness-'+('dark-rtl-unknown-' if compact else 'light-known-')+suffix+'.png'
        need(isinstance(row,dict) and row.get('id')==ident and row.get('name')==name and row.get('shape')==('wavy' if wavy else 'flat') and row.get('circular') is circular and row.get('thickness')==thickness and row.get('file')==filename,'specimen identity differs')
        semantics(row.get('ax'),ident,name,known)
        need(row.get('dpr')==2 and row.get('viewport')==viewport and row.get('png_size')==size and row.get('canvas')==[0,44,viewport[0],viewport[1]-44],'viewport, canvas or scale differs')
        x,y,w,h=nums(row.get('absolute_bounds'),4,'bounds differ');expected_height=(48 if wavy else 40) if circular else (14 if wavy else thickness)
        need(w>0 and abs(h-expected_height)<.01 and (not circular or abs(w-expected_height)<.01) and x>=0 and y>=44 and x+w<=viewport[0]+.5 and y+h<=viewport[1]+.5,'geometry or visible bounds differ')
        with Image.open(root/filename) as raw:
            need(raw.format=='PNG' and raw.mode in ('RGB','RGBA') and list(raw.size)==size,'original PNG differs');image=raw.convert('RGB')
        pixel=row.get('pixels');need(isinstance(pixel,dict) and pixel.get('tolerance_rgb_distance')==12,'pixel receipt differs')
        if not circular and not wavy:
            px=math.floor((x+w*(.2 if compact else .8))*2);top=math.ceil(y*2);bottom=math.floor((y+h)*2)
            need(0<=px<size[0] and 0<=top<bottom<=size[1] and pixel.get('x')==px and pixel.get('bounds_y')==[top,bottom] and pixel.get('track_rgb')==track,'flat probe geometry differs')
            hits=[py for py in range(top,bottom) if sum(abs(a-b) for a,b in zip(image.getpixel((px,py)),track))<=12]
            need(pixel.get('pixel_rows')==hits and pixel.get('expected_rows')==thickness*2 and len(hits)==thickness*2,'flat original stroke width differs')
            evidence={'track_width_px':len(hits),'rows':hits}
        else:
            box=[math.ceil(x*2),math.ceil(y*2),math.floor((x+w)*2),math.floor((y+h)*2)];has_track=known or not circular or wavy
            need(0<=box[0]<box[2]<=size[0] and 0<=box[1]<box[3]<=size[1] and pixel.get('bounds_px')==box and pixel.get('track_expected') is has_track,'color sample geometry differs')
            evidence={}; active_points=set()
            for key,expected in [('active',active),('track',track)]:
                item=pixel.get(key);need(isinstance(item,dict) and item.get('rgb')==expected and type(item.get('count')) is int,'color receipt differs')
                hits=[]
                for py in range(box[1],box[3]):
                    for px in range(box[0],box[2]):
                        v=image.getpixel((px,py))
                        if sum(abs(a-b) for a,b in zip(v,expected))<=12:hits.append((px,py,v))
                need(len(hits)==item['count'] and (len(hits)>20 if key=='active' or has_track else True),'color pixels differ')
                if key=='active': active_points={(x,y) for x,y,_ in hits}
                if key=='track' and not has_track:
                    need(pixel.get('active_edge_radius_px')==1 and type(pixel.get('independent_track_count')) is int,'missing edge classification')
                    independent=[(x,y) for x,y,_ in hits if not any((x+dx,y+dy) in active_points for dx in (-1,0,1) for dy in (-1,0,1))]
                    need(len(independent)==pixel['independent_track_count']==0,'independent track pixels differ')
                    evidence['independent_track_pixels']=len(independent)
                sample=item.get('sample');need((sample=={'pixel':[hits[0][0],hits[0][1]],'rgb':list(hits[0][2])}) if hits else sample is None,'color sample differs')
                evidence[key+'_pixels']=len(hits)
        out.append({'id':ident,'png_sha256':sha(root/filename),'png_size':size,'evidence':evidence})
    return {'active':active,'track':track,'specimens':out}

def verify_progress_thickness(artifacts,browser=None):
    root=Path(artifacts);path=root/'browser-material-progress-thickness.json';report=json.loads(path.read_text());actual=report.get('browser')
    need(isinstance(actual,str) and re.fullmatch(r'Chrome/\d+(?:\.\d+){3}',actual) and (browser is None or browser==actual),'Chrome identity differs')
    need(report.get('steps')==['M429','M430'] and report.get('errors')==[[],[]],'steps or errors differ')
    return {'scope':'Offline PNG and recorded receipt checks; live AX and state require Browser replay.','browser':actual,'report_sha256':sha(path),'known':frame(root,report.get('known'),True),'unknown':frame(root,report.get('unknown'),False),'limits':['No time-separated reduced-motion proof.','Wavy and circular checks establish bounds and visible colors, not measured stroke width. Flat unknown ignores track-color matches within one device pixel of active-color pixels.','Palette and accessibility state are recorded observations.']}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('artifacts',type=Path);p.add_argument('--browser');a=p.parse_args();print(json.dumps(verify_progress_thickness(a.artifacts,a.browser),indent=2,ensure_ascii=False))

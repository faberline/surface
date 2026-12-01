#!/usr/bin/env python3
"""Source-pinned stock Badge Gallery evidence. Does not build or launch until invoked."""
import argparse, importlib.util, json, math, sys
from pathlib import Path
from types import SimpleNamespace
ROOT=Path(__file__).resolve().parents[1]; MATRIX=ROOT/'carousel-audit/matrix'
sys.path.insert(0,str(MATRIX/'tools'))
from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, focused, launch
from render_helpers import capture, layout, node, settle
spec=importlib.util.spec_from_file_location('carousel_pins',MATRIX/'matrix.py');reference=importlib.util.module_from_spec(spec);spec.loader.exec_module(reference)
PROFILES={'wide-light':{'viewport':(960,1000),'dark':False,'rtl':False,'large':False},'compact-dark-rtl-200':{'viewport':(320,1000),'dark':True,'rtl':True,'large':True}}
OWNER='badge-inbox'; SURFACE='badge-anchor-surface'

def text_nodes(frame,value):
    return [n for n in frame['dom']['nodes'] if n.get('text')==value]

def button(frame,id,name=None):
    n=node(frame,id);require(n.get('role')=='Button' and n.get('name') and (name is None or n['name']==name),'owner semantics differ: '+id)
    b=layout(frame,id);return {'id':id,'role':n['role'],'name':n['name'],'bounds':b['bounds'],'clip':b['clip']}

def image_crop(folder,shot,bounds):
    w,h,rows=read_png((folder/shot['name']).read_bytes());x=bounds['x'];y=bounds['y'];bw=bounds['width'];bh=bounds['height']
    left=max(0,math.floor(x));top=max(0,math.floor(y));right=min(w,math.ceil(x+bw));bottom=min(h,math.ceil(y+bh))
    require(left<right and top<bottom,'anchor crop not visible')
    return [bytes(row[left*4:right*4]) for row in rows[top:bottom]]

def case(args,name,p):
    folder=args.out/name;folder.mkdir();(folder/'logs').mkdir();plan=SimpleNamespace(gallery=str(args.gallery),cli=str(args.cli),out=folder,logs=folder/'logs')
    with launch(plan,name,*p['viewport']) as app:
        app.activate('section-3');frame=settle(app)
        # A fresh Gallery starts in light mode.
        if p['dark']:app.activate('theme');frame=settle(app)
        if p['rtl']:app.activate('badge-direction');frame=settle(app)
        if p['large']:app.activate('badge-scale');frame=settle(app)
        # Named independent small and large examples exist in every Gallery profile.
        standalone={}
        for id in ('badge-standalone-dot','badge-standalone-label'):
            n=node(frame,id);l=layout(frame,id);require(n.get('name') and l['bounds']['width']>0 and l['bounds']['height']>0,'standalone example missing: '+id)
            standalone[id]={'role':n.get('role'),'name':n['name'],'bounds':l['bounds'],'clip':l['clip']}
        standalone_shot=capture(app,plan,'standalone',frame=frame)
        records={}
        def save(label):
            nonlocal frame
            if p['rtl']:
                focus_by_tab(app,OWNER)
            frame=settle(app); owner=button(frame,OWNER); anchor=layout(frame,SURFACE);shot=capture(app,plan,label,frame=frame)
            (folder/(label+'.json')).write_text(json.dumps(frame,indent=2,ensure_ascii=False)+'\n')
            records[label]={'owner':owner,'anchor':anchor,'shot':shot,'frame':label+'.json','focus':focused(frame)}
            return frame
        app.activate('badge-show-hidden');hidden=save('hidden');require(records['hidden']['owner']['name']=='收件匣','hidden owner differs')
        app.activate('badge-show-dot');dot=save('dot');require(records['dot']['owner']['name']=='收件匣，有新訊息','dot owner differs')
        a=image_crop(folder,records['hidden']['shot'],records['hidden']['anchor']['bounds']);b=image_crop(folder,records['dot']['shot'],records['dot']['anchor']['bounds'])
        require(len(a)==len(b) and all(len(x)==len(y) for x,y in zip(a,b)),'anchor crop geometry differs')
        changed=sum(sum(x[i:i+4]!=y[i:i+4] for i in range(0,len(x),4)) for x,y in zip(a,b));require(changed>0,'dot produces no changed anchor pixels')
        expected = (255, 180, 171) if p['dark'] else (186, 26, 26)
        dot_pixels=sum(tuple(y[i:i+3])==expected and tuple(x[i:i+3])!=expected
                       for x,y in zip(a,b) for i in range(0,len(x),4))
        require(dot_pixels>=8,'Badge dot did not paint the expected Error color')
        app.activate('badge-show-count');count=save('count-999');require(records['count-999']['owner']['name']=='收件匣，999 則未讀' and text_nodes(count,'999'),'initial count differs')
        tabs=focus_by_tab(app,OWNER);require(focused(app.dom())==OWNER,'owner did not receive Tab focus');app.key('enter');overflow=save('count-overflow');require(focused(overflow)==OWNER and records['count-overflow']['owner']['name']=='收件匣，1000 則未讀' and text_nodes(overflow,'999+'),'overflow or retained focus differs')
        app.activate('badge-show-material-label');label=save('short-label');require(records['short-label']['owner']['name']=='收件匣，本週新訊與提醒' and text_nodes(label,'本週新訊'),'short label or full owner name differs')
        ack_tabs=focus_by_tab(app,OWNER);app.key('enter');cleared=save('short-label-cleared');require(focused(cleared)==OWNER and records['short-label-cleared']['owner']['name']=='收件匣','acknowledgement focus or name differs')
        require(app.proc.poll() is None,'Gallery exited')
        result={'profile':name,'viewport':list(p['viewport']),'dark':p['dark'],'rtl':p['rtl'],'text_scale':2 if p['large'] else 1,'standalone':standalone,'standalone_shot':standalone_shot,'records':records,'dot_anchor_changed_pixels':changed,'dot_error_color_pixels':dot_pixels,'count_tab_path':tabs,'short_label_tab_path':ack_tabs,'limitations':['dot comparison verifies changed Error-color pixels in the owner crop','DOM text checks are Gallery-wide and do not alone prove every text glyph was visibly painted','stock headless host uses reduced motion']}
    result['window_samples']=plan.window_samples;result['window_errors']=plan.window_errors
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('source','source-manifest','gallery','cli','out'):p.add_argument('--'+key,type=Path,required=True)
    for key in ('commit','tree','parent','manifest-sha256','gallery-sha256','cli-sha256'):p.add_argument('--'+key,required=True)
    a=p.parse_args()
    for key in ('source','source_manifest','gallery','cli'):setattr(a,key,getattr(a,key).resolve(strict=True))
    a.out=a.out.resolve();require(not a.out.exists(),'output already exists');pins=reference.check_pins(a);a.out.mkdir(parents=False,mode=0o700)
    results=[case(a,name,profile) for name,profile in PROFILES.items()];require(reference.check_pins(a)==pins,'source or binary changed')
    report={'pins':pins,'cases':results,'unresolved':['stock route does not configure arbitrary label length or number values directly','forced native system colors require a separate applicable host proof','stock headless screenshots do not prove physical touch, spoken screen-reader output or normal animation timing','the dot color probe does not establish all badge text pixels'],'scope':'standalone and attached Gallery badges; no navigation/App bar badge family claims'}
    (a.out/'report.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n');(a.out/'SHA256SUMS').write_text(''.join(f'{digest(f)}  {f.relative_to(a.out).as_posix()}\n' for f in sorted(a.out.rglob('*')) if f.is_file() and f.name!='SHA256SUMS'));print(json.dumps({'status':'PASS','profiles':len(results)}))
if __name__=='__main__':main()

#!/usr/bin/env python3
"""Capture and independently verify reduced-motion Extended FAB endpoints."""
import argparse, importlib.util, json, time
from pathlib import Path
from types import SimpleNamespace
from gallery_transport import png_payload, read_png, require
from native_runtime import digest, focus_by_tab, focused, launch
from render_helpers import capture, find, layout, settle
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('pins',ROOT/'create-config.py')
pins=importlib.util.module_from_spec(spec); spec.loader.exec_module(pins)
SHOW='extended-fab-demo-show'; ACTION='extended-fab-action'; FACE=ACTION+'-face'; ICON=ACTION+'-icon'; LABEL=ACTION+'-label'
VISIBILITY='extended-fab-toggle-visibility'; STATUS='extended-fab-status'
PROFILES={'wide-light':(1100,880),'compact-dark-rtl':(320,720)}
PHASES={'wide-light':('expanded','collapsed','restored','activated'),'compact-dark-rtl':('shown','hidden','reshown','activated')}
def read(p): return json.loads(p.read_text())
def write(p,v): p.write_text(json.dumps(v,ensure_ascii=False,indent=2,sort_keys=True)+'\n')
def node(f,i):
    _,n=find(f,i); require(n is not None,f'missing node {i}'); return n
def near(a,b): return abs(a-b)<=.75
def wait(app,predicate):
    end=time.monotonic()+8
    while time.monotonic()<end:
        f=app.dom()
        if predicate(f): return
        time.sleep(.04)
    raise RuntimeError('Gallery route did not arrive')
def state(f,profile,phase):
    w,h=PROFILES[profile]; compact=profile=='compact-dark-rtl'; vp=f['layout']['viewport']
    require((vp['width'],vp['height'])==(w,h),'viewport differs')
    page=node(f,'extended-fab-page')['style']['background']
    require(page[3]==255 and (max(page[:3])<80 if compact else min(page[:3])>180),'theme differs')
    button=node(f,ACTION); require(button['role']=='Button' and button['name']=='新增專案筆記','action name or role differs')
    face=layout(f,FACE)['bounds']; color=node(f,FACE)['style']['background']; focus=focused(f)
    hidden=phase=='hidden'
    require(color[3]==(0 if hidden else 255),'visibility opacity differs')
    if hidden: require(focus==VISIBILITY,'hidden action did not restore focus')
    else:
        require((color[:3]==([77,61,117] if compact else [233,221,255])),'face color differs')
        require(near(face['x'],16 if compact else w-16-face['width']) and near(face['y']+face['height'],h-16),'anchor differs')
        icon=layout(f,ICON)['bounds']; require(icon['width']>0 and icon['height']>0,'icon missing')
        if phase=='collapsed':
            require(near(face['width'],56) and near(face['height'],56),'collapsed dimensions differ')
            require(near(icon['x']+icon['width']/2,face['x']+face['width']/2),'collapsed icon not centered')
            require(find(f,LABEL)[1] is None,'collapsed label remained visible')
        else:
            require(face['width']>56 and find(f,LABEL)[1] is not None,'expanded label or width missing')
            if compact: require(layout(f,LABEL)['bounds']['height']>=48,'200% label did not wrap')
    if phase=='activated': require(node(f,STATUS)['text']==('已新增 2 則筆記' if compact else '已新增 1 則筆記'),'keyboard activation count differs')
    return {'viewport':vp,'page':page,'face':face,'color':color,'focus':focus,'button_role':button['role'],'button_name':button['name']}
def ink(frame,path,profile,phase):
    w,h,rows=read_png(path.read_bytes()); b=layout(frame,FACE)['bounds']; color=node(frame,FACE)['style']['background']
    x=max(0,int(b['x'])); y=max(0,int(b['y'])); right=min(w,int(b['x']+b['width'])); bottom=min(h,int(b['y']+b['height']))
    fill=[77,61,117] if profile=='compact-dark-rtl' else [233,221,255]
    foreground=[233,221,255] if profile=='compact-dark-rtl' else [32,16,71]
    focused_fill=[round(a+(b-a)*26/255) for a,b in zip(fill,foreground)]
    count=sum(any(all(abs(rows[j][i*4+k]-candidate[k])<=8 for k in range(3)) for candidate in (fill,focused_fill)) for j in range(y,bottom) for i in range(x,right))
    require(count<20 if phase=='hidden' else count>=40,'face visibility differs in original PNG')
    return {'face_color_pixels':count,'fill':fill,'focused_fill':focused_fill}
def take(app,plan,folder,profile,phase):
    first=state(app.dom(),profile,phase); frame=settle(app); actual=state(frame,profile,phase)
    require(first['face']==actual['face'] and first['color']==actual['color'],'first frame is not endpoint')
    write(folder/(phase+'.json'),frame)
    data=png_payload(app.wire('Page.screenshot',{'scale':1,'max_side':max(PROFILES[profile])}))
    path=folder/(phase+'-first.png'); path.write_bytes(data); shot=capture(app,plan,phase,frame=frame)
    require(digest(path)==shot['sha256'],'first Page screenshot differs')
    shot['first_page']={'name':path.name,'sha256':digest(path)}
    return {'frame':phase+'.json','state':actual,'shot':shot,'ink':ink(frame,folder/shot['name'],profile,phase)}
def run_profile(config,out,profile,repeat):
    folder=out/f'repeat-{repeat}'/profile; folder.mkdir(parents=True); bins=Path(config['binary_manifest']).parent
    plan=SimpleNamespace(gallery=str(bins/'surface-material-gallery'),cli=str(bins/'surface-devtools'),out=folder,logs=out/'logs')
    compact=profile=='compact-dark-rtl'
    with launch(plan,f'{profile}-{repeat}',*PROFILES[profile]) as app:
        app.activate('section-1'); wait(app,lambda f:find(f,SHOW)[1] is not None)
        app.activate(SHOW); wait(app,lambda f:find(f,ACTION)[1] is not None)
        if compact:
            app.activate('extended-fab-theme'); app.activate('extended-fab-rtl'); app.activate('extended-fab-size-large'); app.activate('extended-fab-large-text')
            app.activate('extended-fab-hide-on-press'); focus_by_tab(app,ACTION)
            records={'shown':take(app,plan,folder,profile,'shown')}
            app.key('enter'); records['hidden']=take(app,plan,folder,profile,'hidden')
            require(node(app.dom(),STATUS)['text']=='已新增 1 則筆記','hide keyboard action did not fire')
            app.activate(VISIBILITY); records['reshown']=take(app,plan,folder,profile,'reshown')
            app.activate('extended-fab-hide-on-press'); focus_by_tab(app,ACTION); app.key('enter')
            records['activated']=take(app,plan,folder,profile,'activated')
        else:
            focus_by_tab(app,ACTION); records={'expanded':take(app,plan,folder,profile,'expanded')}
            app.activate('extended-fab-toggle-expand'); records['collapsed']=take(app,plan,folder,profile,'collapsed')
            require(focused(app.dom())=='extended-fab-toggle-expand','collapse control did not own focus')
            app.activate('extended-fab-toggle-expand'); records['restored']=take(app,plan,folder,profile,'restored')
            require(focused(app.dom())=='extended-fab-toggle-expand','expand control did not own focus')
            focus_by_tab(app,ACTION); app.key('enter'); records['activated']=take(app,plan,folder,profile,'activated')
    require(app.proc.returncode is not None,'Gallery process not reaped')
    return {'records':records,'window_samples':list(plan.window_samples)}
def inventory(out): return [f'{digest(p)}  {p.relative_to(out).as_posix()}' for p in sorted(out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS']
def verify(config,out):
    require((out/'SHA256SUMS').read_text().splitlines()==inventory(out),'packet seal differs'); report=read(out/'report.json')
    require(report['source_commit']==config['source_commit'] and report['config_sha256']==digest(ROOT/'config.json'),'source or config differs')
    for repeat in ('1','2'):
        require(set(report['runs'][repeat])==set(PROFILES),'profile inventory differs')
        for profile,item in report['runs'][repeat].items():
            folder=out/f'repeat-{repeat}'/profile
            require(item['window_samples'] and all(x==0 for x in item['window_samples']),'visible window or missing observer')
            require(set(item['records'])==set(PHASES[profile]),'phase inventory differs')
            for phase,record in item['records'].items():
                frame=read(folder/record['frame']); require(state(frame,profile,phase)==record['state'],'DOM readback differs'); shot=record['shot']
                require(set(shot['transport_pngs'])=={'Page.screenshot','CLI','MCP'},'screenshot transport missing')
                for png in list(shot['transport_pngs'].values())+[shot['first_page']]: require(digest(folder/png['name'])==png['sha256']==shot['sha256'],'screenshot transport differs')
                require(ink(frame,folder/shot['name'],profile,phase)==record['ink'],'PNG color readback differs')
            if profile=='wide-light':
                require(item['records']['expanded']['state']['focus']==ACTION and item['records']['collapsed']['state']['focus']=='extended-fab-toggle-expand' and item['records']['restored']['state']['focus']=='extended-fab-toggle-expand','focus ownership differs')
                require(item['records']['activated']['state']['focus']==ACTION,'action did not regain keyboard focus')
                require(item['records']['expanded']['state']['face']==item['records']['restored']['state']['face'],'restored dimensions differ')
            else:
                require(node(read(folder/'hidden.json'),STATUS)['text']=='已新增 1 則筆記','hide action readback differs')
                require(item['records']['activated']['state']['focus']==ACTION,'focus was not regained')
    print(json.dumps({'status':'PASS','source_commit':report['source_commit'],'profiles':2,'repeats':2,'reduced_motion_endpoints_only':True,'sha256sums':digest(out/'SHA256SUMS')}))
def main():
    p=argparse.ArgumentParser(); p.add_argument('mode',choices=('run','verify')); p.add_argument('--config',type=Path,required=True); p.add_argument('--config-sha256',required=True); p.add_argument('--out',type=Path,required=True)
    a=p.parse_args(); out=a.out.resolve(); require(out.is_relative_to(ROOT) and out!=ROOT,'output outside toolkit')
    require(a.config.resolve()==ROOT/'config.json' and digest(a.config)==a.config_sha256,'config pin differs')
    config=read(a.config); current=pins.source_check()|pins.stock_check(config['build']); require(all(config.get(k)==v for k,v in current.items()),'source/build drift')
    if a.mode=='run':
        out.mkdir(mode=0o700); (out/'logs').mkdir(); report={'source_commit':config['source_commit'],'config_sha256':a.config_sha256,'runs':{}}
        for repeat in (1,2): report['runs'][str(repeat)]={profile:run_profile(config,out,profile,repeat) for profile in PROFILES}
        write(out/'report.json',report); (out/'SHA256SUMS').write_text('\n'.join(inventory(out))+'\n')
    verify(config,out)
if __name__=='__main__': main()


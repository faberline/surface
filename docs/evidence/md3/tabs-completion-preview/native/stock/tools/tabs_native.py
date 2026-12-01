#!/usr/bin/env python3
"""Provisional native Tabs keyboard and screenshot witness."""
import argparse, importlib.util, json, time
from pathlib import Path
from types import SimpleNamespace
from gallery_transport import png_payload, read_png, require
from native_runtime import digest, focused, launch
from render_helpers import capture, find, layout, settle
ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('pins',ROOT/'create-config.py')
pins=importlib.util.module_from_spec(spec); spec.loader.exec_module(pins)
SHOW='tabs-demo-show'; PRIMARY='tabs-demo-primary'; SECONDARY='tabs-demo-secondary'
OVERVIEW='tabs-demo-overview'; LOCK='tabs-demo-lock'; ACTIVITY='tabs-demo-activity'; UNREAD='tabs-demo-unread'
PROFILES={'wide-light':(960,800),'compact-dark-rtl-200':(320,960)}
PHASES=('initial','focused-unselected','activity-selected')
def read(p): return json.loads(p.read_text())
def write(p,v): p.write_text(json.dumps(v,ensure_ascii=False,indent=2,sort_keys=True)+'\n')
def node(f,i):
    _,n=find(f,i); require(n is not None,f'missing node {i}'); return n
def wait(app,predicate):
    end=time.monotonic()+8
    while time.monotonic()<end:
        f=app.dom()
        if predicate(f): return
        time.sleep(.04)
    raise RuntimeError('Gallery route did not arrive')
def focus_by_tab(app,target):
    trace=[]
    for _ in range(128):
        app.key('tab'); current=focused(app.dom()); trace.append(current)
        if current==target: return trace
    raise RuntimeError(f'focus did not reach {target}: {trace}')
def state(f,profile,phase):
    w,h=PROFILES[profile]; compact=profile=='compact-dark-rtl-200'; vp=f['layout']['viewport']
    require((vp['width'],vp['height'])==(w,h),'viewport differs')
    for key in ('theme','rtl','large'):
        require(node(f,'tabs-demo-'+key).get('selected') is compact,'profile toggle differs')
    require(node(f,'tabs-demo-automatic').get('selected') is not True,'manual activation differs')
    primary=node(f,PRIMARY); secondary=node(f,SECONDARY)
    require(primary['role']=='TabList' and primary['name']=='工作區頁籤' and secondary['role']=='TabList' and secondary['name']=='訊息頁籤','named tab lists differ')
    require(node(f,LOCK).get('disabled') is True and node(f,UNREAD).get('selected') is True,'disabled/secondary state differs')
    expected=ACTIVITY if phase=='activity-selected' else OVERVIEW
    require(node(f,expected).get('selected') is True and node(f,OVERVIEW if expected==ACTIVITY else ACTIVITY).get('selected') is False,'selection differs')
    target=OVERVIEW if phase=='initial' else ACTIVITY; require(focused(f)==target,'focused tab differs')
    panel='tabs-demo-activity-panel' if expected==ACTIVITY else 'tabs-demo-overview-panel'
    require(find(f,panel)[1] is not None and node(f,expected).get('tab_controls')==panel,'selected panel link differs')
    tab_bounds=layout(f,target)['bounds']; require(tab_bounds['width']>=48 and tab_bounds['height']>=48,'tab hit target too small')
    if compact: require(layout(f,OVERVIEW)['bounds']['x']>layout(f,ACTIVITY)['bounds']['x'],'RTL tab order differs')
    return {'viewport':vp,'focus':focused(f),'selected':expected,'panel':panel,'primary_name':primary['name'],'secondary_name':secondary['name'],'tab_bounds':tab_bounds}
def pixels(path):
    w,h,rows=read_png(path.read_bytes()); colors=set()
    for y in range(0,h,4):
        for x in range(0,w,4): colors.add(bytes(rows[y][x*4:x*4+3]))
    require(len(colors)>=12,'PNG lacks rendered detail'); return {'width':w,'height':h,'sampled_rgb_colors':len(colors)}
def take(app,plan,folder,profile,phase):
    frame=settle(app); actual=state(frame,profile,phase); write(folder/(phase+'.json'),frame)
    first=png_payload(app.wire('Page.screenshot',{'scale':1,'max_side':max(PROFILES[profile])}))
    path=folder/(phase+'-first.png'); path.write_bytes(first); shot=capture(app,plan,phase,frame=frame)
    require(digest(path)==shot['sha256'],'first screenshot differs'); shot['first_page']={'name':path.name,'sha256':digest(path)}
    return {'frame':phase+'.json','state':actual,'shot':shot,'pixels':pixels(folder/shot['name'])}
def run_profile(config,out,profile,repeat):
    folder=out/f'repeat-{repeat}'/profile; folder.mkdir(parents=True); bins=Path(config['binary_manifest']).parent
    plan=SimpleNamespace(gallery=str(bins/'surface-material-gallery'),cli=str(bins/'surface-devtools'),out=folder,logs=out/'logs'); compact=profile=='compact-dark-rtl-200'
    with launch(plan,f'{profile}-{repeat}',*PROFILES[profile]) as app:
        if find(app.dom(),SHOW)[1] is None: app.activate('section-0'); wait(app,lambda f:find(f,SHOW)[1] is not None)
        app.activate(SHOW); wait(app,lambda f:find(f,OVERVIEW)[1] is not None)
        if compact:
            for i in ('tabs-demo-theme','tabs-demo-rtl','tabs-demo-large'): app.activate(i)
        focus_by_tab(app,OVERVIEW); records={'initial':take(app,plan,folder,profile,'initial')}
        app.key('left' if compact else 'right'); records['focused-unselected']=take(app,plan,folder,profile,'focused-unselected')
        app.key('enter'); records['activity-selected']=take(app,plan,folder,profile,'activity-selected')
    require(app.proc.returncode is not None,'Gallery process not reaped')
    return {'records':records,'window_samples':list(plan.window_samples)}
def inventory(out): return [f'{digest(p)}  {p.relative_to(out).as_posix()}' for p in sorted(out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS']
def verify(config,out):
    require((out/'SHA256SUMS').read_text().splitlines()==inventory(out),'packet seal differs'); report=read(out/'report.json')
    require(report['source_commit']==config['source_commit'] and report['config_sha256']==digest(ROOT/'config.json'),'source or config differs')
    for repeat in ('1','2'):
        require(set(report['runs'][repeat])==set(PROFILES),'profiles differ')
        for profile,item in report['runs'][repeat].items():
            folder=out/f'repeat-{repeat}'/profile
            require(item['window_samples'] and all(x==0 for x in item['window_samples']),'visible window or missing observer')
            require(set(item['records'])==set(PHASES),'phase inventory differs')
            for phase,record in item['records'].items():
                frame=read(folder/record['frame']); require(state(frame,profile,phase)==record['state'],'DOM readback differs'); shot=record['shot']
                require(set(shot['transport_pngs'])=={'Page.screenshot','CLI','MCP'},'screenshot transport missing')
                for png in list(shot['transport_pngs'].values())+[shot['first_page']]: require(digest(folder/png['name'])==png['sha256']==shot['sha256'],'screenshot transport differs')
                require(pixels(folder/shot['name'])==record['pixels'],'PNG readback differs')
    print(json.dumps({'status':'PASS','source_commit':report['source_commit'],'profiles':2,'repeats':2,'provisional':True,'sha256sums':digest(out/'SHA256SUMS')}))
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

#!/usr/bin/env python3
"""Stock headless native single-action FAB variant matrix."""
import argparse, json, math, re, subprocess, sys, time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT / 'tools'))
from gallery_transport import require, read_png
from native_runtime import launch, digest, focused
from render_helpers import node, layout, find, settle, capture

ACTION='fab-demo-action'; FACE=ACTION+'-face'; ICON=ACTION+'-icon'; RING=ACTION+'-focus-ring'
PALETTES=('tonal-primary','tonal-secondary','tonal-tertiary','primary','secondary','tertiary')
SIZES={'regular':(56,16,24),'medium':(80,20,28),'large':(96,28,36)}
COLORS={'light':[([233,221,255],[32,16,71]),([232,222,248],[30,25,43]),([255,217,227],[49,16,29]),([101,85,143],[255,255,255]),([98,91,113],[255,255,255]),([126,82,96],[255,255,255])], 'dark':[([77,61,117],[233,221,255]),([74,68,88],[232,222,248]),([99,59,72],[255,217,227]),([207,189,254],[54,39,93]),([203,194,219],[51,45,65]),([239,184,200],[74,37,50])]}

def git(source,*args):
    return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()

def check_inputs(a):
    require(all(re.fullmatch('[0-9a-f]{40}',v) for v in (a.commit,a.tree,a.parent)),'full source pins required')
    require(git(a.source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==[a.commit,a.tree,a.parent] and not git(a.source,'status','--porcelain','--untracked-files=all'),'source pins or clean status differ')
    require(digest(a.source_manifest)==a.manifest_sha256,'source manifest differs'); rows={}
    for line in a.source_manifest.read_text().splitlines():
        sha,name=line.split('  ',1); rel=Path(name)
        require(re.fullmatch('[0-9a-f]{64}',sha) and not rel.is_absolute() and '..' not in rel.parts and name not in rows,'invalid source manifest'); rows[name]=sha
    require(sorted(rows)==sorted(x for x in git(a.source,'ls-files','-z').split('\0') if x),'tracked inventory differs')
    for name,sha in rows.items():
        p=a.source/name; require(p.is_file() and not p.is_symlink() and digest(p)==sha,'source differs: '+name)
    require(digest(a.gallery)==a.gallery_sha256 and digest(a.cli)==a.cli_sha256,'stock binary hash differs')
    return {'source_commit':a.commit,'source_tree':a.tree,'source_parent':a.parent,'source_manifest_sha256':a.manifest_sha256,'source_files':len(rows),'gallery_sha256':a.gallery_sha256,'cli_sha256':a.cli_sha256}

def selected(frame,id):
    n=node(frame,id)
    for key in ('selected','checked'):
        if type(n.get(key)) is bool: return n[key]
    raise RuntimeError('selected state absent: '+id)

def select(app,id,wanted):
    frame=settle(app)
    if selected(frame,id)!=wanted: app.activate(id); frame=settle(app)
    require(selected(frame,id)==wanted,'control selection differs: '+id); return frame

def wait(app,predicate):
    end=time.monotonic()+8
    while time.monotonic()<end:
        frame=app.dom()
        if predicate(frame): return frame
        time.sleep(.04)
    raise RuntimeError('Gallery state did not arrive')

def tab_to(app,id):
    trace=[]
    for _ in range(96):
        app.key('tab'); current=focused(app.dom()); trace.append(current)
        if current==id: return trace
    raise RuntimeError('Tab did not reach '+id)

def near(a,b): return abs(a-b)<=.75

def read_pixels(frame,path,fill,ink,size):
    width,height,rows=read_png(path.read_bytes()); require((width,height)==(1100,924),'PNG dimensions differ')
    b=layout(frame,FACE)['bounds']; icon=layout(frame,ICON)['bounds']; side,radius,_=SIZES[size]
    def rgb(x,y):
        x,y=math.floor(x),math.floor(y); require(0<=x<width and 0<=y<height,'pixel outside viewport'); return list(rows[y][4*x:4*x+3])
    def close(a,b,t=6): return max(abs(x-y) for x,y in zip(a,b))<=t
    top=rgb(b['x']+side/2,b['y']+4); corner=rgb(b['x']+2,b['y']+2); inset=min(radius/2+2,18); inside=rgb(b['x']+inset,b['y']+inset)
    require(close(top,fill) and close(inside,fill) and not close(corner,fill,10),'native fill or corner differs')
    count=sum(close(rgb(x,y),ink,30) for y in range(math.ceil(icon['y']),math.floor(icon['y']+icon['height'])) for x in range(math.ceil(icon['x']),math.floor(icon['x']+icon['width'])))
    require(count>=8,'native icon pixels missing')
    shadow=[rgb(b['x']+side/2+dx,b['y']+side+dy) for dy in (2,4,6,8,12) for dx in (-10,0,10)]
    return {'face_top':top,'face_inside':inside,'corner':corner,'icon_ink_pixels':count,'shadow_samples':shadow}

def expressive(frame,size,fill,ink):
    button=node(frame,ACTION); require(button['role']=='Button' and button['name']=='新增專案筆記' and not button['disabled'],'action semantics differ')
    require(sum(n.get('role')=='Button' and n.get('name')=='新增專案筆記' for n in frame['dom']['nodes'])==1,'duplicate action')
    face=layout(frame,FACE)['bounds']; hit=layout(frame,ACTION)['bounds']; icon=layout(frame,ICON)['bounds']; side,radius,icon_size=SIZES[size]
    require(all(near(face[k],side) and near(hit[k],side) for k in ('width','height')),'face or hit size differs')
    require(all(near(icon[k],icon_size) for k in ('width','height')) and near(icon['x']+icon['width']/2,face['x']+side/2) and near(icon['y']+icon['height']/2,face['y']+side/2),'icon geometry differs')
    n=node(frame,FACE); require(all(near(x,radius) for x in n['style']['corners'].values()),'corners differ')
    require(n['style']['background'][:3]==fill and node(frame,ICON)['fill_contour']['color'][:3]==ink,'DOM colors differ')
    return {'face':face,'hit':hit,'icon':icon,'radius':radius,'shadow':n['box_shadows']}

def legacy(app,plan,theme):
    frame=select(app,'fab-demo-baseline',True)
    for id,name,disabled in [('baseline-fab-enabled','Add baseline',False),('baseline-fab-disabled','Add disabled baseline',True)]:
        n=node(frame,id); b=layout(frame,id)['bounds']; require(n['role']=='Button' and n['name']==name and n['disabled']==disabled and near(b['width'],56) and near(b['height'],56),'fixed legacy specimen differs')
    trace=tab_to(app,'baseline-fab-enabled'); require('baseline-fab-disabled' not in trace,'disabled legacy took focus')
    frame=wait(app,lambda f:focused(f)=='baseline-fab-enabled'); (plan.out/(theme+'-legacy-focused.json')).write_text(json.dumps(frame,ensure_ascii=False,indent=2)+'\n'); shot=capture(app,plan,theme+'-legacy-focused',frame=frame)
    width,height,rows=read_png((plan.out/shot['name']).read_bytes()); samples={}
    for id in ('baseline-fab-enabled','baseline-fab-disabled'):
        bounds=layout(frame,id)['bounds']; x=math.floor(bounds['x']+bounds['width']/2); y=math.floor(bounds['y']+8)
        require(0<=x<width and 0<=y<height,'legacy pixel outside screenshot')
        samples[id]=list(rows[y][4*x:4*x+3])
    require(samples['baseline-fab-enabled']!=samples['baseline-fab-disabled'],'legacy enabled and disabled pixels did not differ')
    # Accepted key only: this stock scene exposes no visible baseline counter.
    app.key('enter'); app.wire('Action.activate',{'id':'baseline-fab-disabled'},expected_error='disabled')
    app.key('tab'); require(focused(app.dom())!='baseline-fab-disabled','disabled legacy took focus')
    select(app,'fab-demo-baseline',False)
    return {'fixed_regular_primary_enabled_disabled':True,'focus_trace':trace,'focused_capture':shot,'native_face_samples':samples,'enter_sent':True,'disabled_activation':'rejected','action_count_observed':False}

def run(a,out,theme):
    folder=out/theme; folder.mkdir(); (folder/'logs').mkdir(); plan=SimpleNamespace(gallery=str(a.gallery),cli=str(a.cli),out=folder,logs=folder/'logs')
    with launch(plan,'standard-fab-'+theme,1100,924) as app:
        app.activate('section-1'); wait(app,lambda f:find(f,'fab-demo-show')[1] is not None); app.activate('fab-demo-show'); wait(app,lambda f:find(f,ACTION)[1] is not None)
        select(app,'fab-demo-theme',theme=='dark'); records=[]
        for pi,palette in enumerate(PALETTES):
            select(app,'fab-demo-color-'+palette,True); fill,ink=COLORS[theme][pi]
            for size in SIZES:
                select(app,'fab-demo-size-'+size,True); pair=[]
                for lowered in (False,True):
                    frame=select(app,'fab-demo-lowered',lowered); geometry=expressive(frame,size,fill,ink); name=f'{palette}-{size}-'+('lowered' if lowered else 'standard')
                    (folder/(name+'.json')).write_text(json.dumps(frame,ensure_ascii=False,indent=2)+'\n'); shot=capture(app,plan,name,frame=frame)
                    proof=read_pixels(frame,folder/shot['name'],fill,ink,size); record={'palette':palette,'size':size,'lowered':lowered,'geometry':geometry,'frame':name+'.json','shot':shot,'pixels':proof}; records.append(record); pair.append(record)
                require(pair[0]['geometry']['shadow']!=pair[1]['geometry']['shadow'],'shadow tokens did not change')
                require(any(x!=y for x,y in zip(pair[0]['pixels']['shadow_samples'],pair[1]['pixels']['shadow_samples'])),'sampled native shadow did not change')
                print('PASS',theme,palette,size,flush=True)
        select(app,'fab-demo-size-regular',True); select(app,'fab-demo-color-tonal-primary',True); select(app,'fab-demo-lowered',False)
        trace=tab_to(app,ACTION); frame=wait(app,lambda f:focused(f)==ACTION); require(find(frame,RING)[1] is not None,'focus ring missing'); require(find(frame,'fab-demo-status')[1] is None,'action count was already nonzero')
        app.key('enter'); after=wait(app,lambda f:find(f,'fab-demo-status')[1] is not None); require(node(after,'fab-demo-status')['text']=='已新增 1 則筆記','Enter did not activate exactly once')
        base=legacy(app,plan,theme)
    require(app.proc.returncode is not None,'Gallery not reaped')
    return {'theme':theme,'records':records,'expressive_focus_trace':trace,'expressive_enter_status':node(after,'fab-demo-status')['text'],'legacy':base,'window_samples':plan.window_samples}

def main():
    p=argparse.ArgumentParser()
    for key in ('source','source-manifest','gallery','cli','out'): p.add_argument('--'+key,required=True,type=Path)
    for key in ('commit','tree','parent','manifest-sha256','gallery-sha256','cli-sha256'): p.add_argument('--'+key,required=True)
    a=p.parse_args(); a.source=a.source.resolve(strict=True); a.source_manifest=a.source_manifest.resolve(strict=True); a.gallery=a.gallery.resolve(strict=True); a.cli=a.cli.resolve(strict=True); a.out=a.out.resolve()
    require(a.out.is_relative_to(ROOT) and a.out!=ROOT and not a.out.exists(),'output must be new inside matrix'); pins=check_inputs(a); a.out.mkdir(mode=0o700)
    profiles=[run(a,a.out,t) for t in ('light','dark')]; require(all(len(x['records'])==36 for x in profiles),'expressive matrix incomplete'); require(check_inputs(a)==pins,'inputs changed')
    report={'pins':pins,'profiles':profiles,'scope':'72 expressive rest endpoints, 2 fixed legacy regular-primary scenes; reduced motion only','stock_unavailable_legacy':['small and large sizes','surface, secondary and tertiary palettes','alternate legacy elevations'],'required_direct_fixture':'legacy 3 sizes x 4 palettes x 2 themes, disabled and relevant interaction/elevation states'}
    (a.out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n'); (a.out/'SHA256SUMS').write_text(''.join(f'{digest(x)}  {x.relative_to(a.out)}\n' for x in sorted(a.out.rglob('*')) if x.is_file() and x!=a.out/'SHA256SUMS')); print('PASS 72 expressive cases and 2 fixed legacy scenes')
if __name__=='__main__': main()

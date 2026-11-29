#!/usr/bin/env python3
"""Source-pinned native Checkbox Error replay, prepared for later execution."""
import argparse, json, re
from pathlib import Path
from types import SimpleNamespace
from gallery_transport import read_png, require
from native_runtime import digest, focus_by_tab, launch
from radio_native import inputs, pinned, visible_windows
from render_helpers import capture, layout, node, settle, visible

SHOW='checkbox-demo-show'; THEME='checkbox-demo-theme'; RTL='checkbox-demo-rtl'; LARGE='checkbox-demo-large-text'; ERRORS='checkbox-demo-errors-show'
IDS=('checkbox-error-unchecked','checkbox-error-checked','checkbox-error-mixed')
NAMES=('未選取錯誤','已選取錯誤','部分選取錯誤')
HINTS=('請確認未選取項目。','請確認已選取項目。','請確認部分選取項目。')
PROFILES=(('wide-light',960,800,False),('compact-dark-rtl-200',320,720,True))
SHA=re.compile(r'[0-9a-f]{64}\Z')

def frame_state(frame, profile, changed=False):
    name,w,h,compact=profile
    vp=frame['layout']['viewport']; require((vp['width'],vp['height'])==(w,h),'viewport differs')
    for target,active in ((THEME,compact),(RTL,compact),(LARGE,compact)):
        require(node(frame,target).get('selected',False) is active, f'{name} setting {target} differs')
    result=[]
    for i,(target,label,hint) in enumerate(zip(IDS,NAMES,HINTS,strict=True)):
        row=node(frame,target); box=layout(frame,target+'-box')['bounds']; bounds=visible(frame,target,48.)
        expected_checked = i>0 or (i==0 and changed)
        require(row.get('role')=='Checkbox' and row.get('name')==label and row.get('invalid') is True
                and row.get('disabled',False) is False and row.get('checked') is expected_checked
                and row.get('mixed') is (i==2), f'{target} semantics differ: {row}')
        hint_id=target+'-hint'; help_node=node(frame,hint_id)
        require(row.get('described_by_text')==hint_id and help_node.get('text')==hint,
                f'{target} explanation link differs')
        visible(frame,hint_id)
        require(box['width']==18 and box['height']==18, f'{target} art dimensions differ')
        result.append({'id':target,'checked':expected_checked,'mixed':i==2,'bounds':bounds,'box':box,'help':hint})
    return result

def pixel_probe(frame,path,target,selected):
    w,h,rows=read_png(path.read_bytes()); box=layout(frame,target+'-box')['bounds']; style=node(frame,target+'-box')['style']
    require((w,h)==(frame['layout']['viewport']['width'],frame['layout']['viewport']['height']),'PNG viewport differs')
    color=style['background'] if selected else style['border_color']
    require(len(color)==4 and color[3]==255,'Error art color is not opaque')
    x0,y0=int(box['x']),int(box['y']); x1,y1=x0+18,y0+18
    require(0<=x0<x1<=w and 0<=y0<y1<=h,'art outside screenshot')
    pixels=[list(rows[y][4*x:4*x+4]) for y in range(y0,y1) for x in range(x0,x1)]
    count=sum(p==color for p in pixels); other=sum(p!=color and p[3]==255 for p in pixels)
    require(count>20,'Error art has too few exact pixels')
    mark_color = node(frame,target+'-mark').get('fill_contour',{}).get('color') if selected else None
    mark_pixels = sum(p == mark_color for p in pixels) if mark_color else 0
    if selected: require(mark_color and mark_color != color and mark_pixels>4,'On Error mark has too few exact pixels')
    return {'color':color,'error_pixels':count,'on_error':mark_color,'on_error_pixels':mark_pixels,'other_opaque_pixels':other,'box':box}

def pose(plan,profile,repeat):
    name,w,h,compact=profile; phases={}
    with launch(plan,f'repeat-{repeat}-{name}',w,h) as app:
        visible_windows(app,phases,'ready'); app.activate(SHOW); settle(app)
        if compact:
            for target in (THEME,RTL,LARGE): app.activate(target); settle(app)
        show_trace=focus_by_tab(app,ERRORS); app.key('space'); settle(app)
        trace=focus_by_tab(app,IDS[0]); frame=settle(app)
        require(frame['interaction']['focused']==IDS[0],'initial focus differs')
        state=frame_state(frame,profile); visible_windows(app,phases,'before')
        shot=capture(app,plan,name+'-before',frame=frame)
        samples={target:pixel_probe(frame,plan.out/shot['name'],target,i>0) for i,target in enumerate(IDS)}
        require(len({tuple(sample['color']) for sample in samples.values()}) == 1,'Error colors differ across states')
        require(samples[IDS[1]]['on_error'] == samples[IDS[2]]['on_error'],'On Error colors differ')
        app.key('space'); after=settle(app)
        require(after['interaction']['focused']==IDS[0],'Space changed focus')
        changed=frame_state(after,profile,True); visible_windows(app,phases,'after')
        post=capture(app,plan,name+'-after',frame=after)
        samples_after={target:pixel_probe(after,plan.out/post['name'],target,True) for target in IDS}
        pid=app.proc.pid
    require(app.proc.returncode is not None,'child not reaped')
    return {'pid':pid,'reaped':True,'windows':phases,'show_trace':show_trace,'trace':trace,'before':{'frame':frame,'state':state,'shot':shot,'pixels':samples},'after':{'frame':after,'state':changed,'shot':post,'pixels':samples_after}}

def verify(out,config_sha,evidence_sha):
    out=out.resolve(strict=True); files=pinned(out,out/'SHA256SUMS',evidence_sha)
    require(set(files)=={p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file() and p.name!='SHA256SUMS'},'inventory differs')
    report=json.loads((out/'report.json').read_text()); require(report['config_sha256']==config_sha and report['inputs_before']==report['inputs_after'],'inputs differ')
    pids=set(); shots=0
    for repeat in ('1','2'):
        for profile in PROFILES:
            name=profile[0]; r=report['runs'][repeat][name]
            require(r['reaped'] and r['pid'] not in pids and set(r['windows'])=={'ready','before','after'} and all(v==0 for v in r['windows'].values()),'window or process receipt differs'); pids.add(r['pid'])
            require(r['show_trace'] and r['show_trace'][-1] == ERRORS and r['trace'] and r['trace'][-1] == IDS[0], 'keyboard focus route differs')
            for phase in ('before','after'):
                d=r[phase]; shot=d['shot']; folder=out/('repeat-'+repeat); path=folder/shot['name']
                require(digest(path)==shot['sha256'] and (folder/shot['page']).read_bytes()==path.read_bytes()==(folder/shot['mcp']).read_bytes(),'transport bytes differ')
                require(d['state']==frame_state(d['frame'],profile,phase=='after'),'state readback differs')
                require(d['pixels']=={target:pixel_probe(d['frame'],path,target,(i>0 or phase=='after')) for i,target in enumerate(IDS)},'pixel readback differs'); shots+=1
                require(len({tuple(v['color']) for v in d['pixels'].values()}) == 1,'Error colors differ')
    for profile in PROFILES:
        for phase in ('before','after'):
            require(report['runs']['1'][profile[0]][phase]['shot']['sha256'] == report['runs']['2'][profile[0]][phase]['shot']['sha256'], 'repeat screenshots differ')
    return {'profiles':2,'independent_processes':len(pids),'capture_poses':shots,'transport_originals':shots*3,'zero_window_samples':12,'scope':'DOM and screenshot checks; no real VoiceOver or system contrast claim'}

def main():
    p=argparse.ArgumentParser(); modes=p.add_mutually_exclusive_group(required=True)
    modes.add_argument('--check-source',action='store_true'); modes.add_argument('--check-inputs',action='store_true'); modes.add_argument('--run',action='store_true'); modes.add_argument('--verify',type=Path)
    p.add_argument('--config',type=Path,required=True); p.add_argument('--config-sha256',required=True); p.add_argument('--out',type=Path); p.add_argument('--evidence-sha256'); a=p.parse_args()
    require(SHA.fullmatch(a.config_sha256) and digest(a.config)==a.config_sha256,'config differs')
    if a.verify: print(json.dumps(verify(a.verify,a.config_sha256,a.evidence_sha256),indent=2)); return
    config,binary=inputs(a.config,a.config_sha256,a.check_source)
    if a.check_source or a.check_inputs: print('inputs verified'); return
    require(a.out is not None,'output required'); out=a.out.resolve(); require(out.is_relative_to(Path('/tmp').resolve()) and not out.exists(),'new temporary output required'); out.mkdir(mode=0o700)
    runs={}
    for repeat in (1,2):
        folder=out/f'repeat-{repeat}'; folder.mkdir(); plan=SimpleNamespace(gallery=str(binary/'surface-material-gallery'),cli=str(binary/'surface-devtools'),out=folder)
        runs[str(repeat)]={profile[0]:pose(plan,profile,repeat) for profile in PROFILES}
    after,_=inputs(a.config,a.config_sha256); require(config==after,'inputs changed during replay')
    report={'config_sha256':a.config_sha256,'inputs_before':config,'inputs_after':after,'runs':runs}
    (out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2,sort_keys=True)+'\n')
    (out/'SHA256SUMS').write_text(''.join(f'{digest(path)}  {path.relative_to(out).as_posix()}\n' for path in sorted(out.rglob('*')) if path.is_file()))
    seal=digest(out/'SHA256SUMS'); print(json.dumps({'seal':seal,'result':verify(out,a.config_sha256,seal)},indent=2))
if __name__=='__main__': main()

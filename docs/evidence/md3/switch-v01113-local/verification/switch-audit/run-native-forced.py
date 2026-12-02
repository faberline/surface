#!/usr/bin/env python3
"""Replay stock Native Switch with injected synthetic forced-color palettes."""
import argparse
from collections import Counter
import importlib.util
import json
import math
from pathlib import Path
import sys
from types import SimpleNamespace

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'carousel-audit/matrix/tools'))
from gallery_transport import read_png,require
from native_runtime import digest,focused,launch
from render_helpers import capture,find,layout,node,settle

def module(name,path):
    spec=importlib.util.spec_from_file_location(name,path);obj=importlib.util.module_from_spec(spec);spec.loader.exec_module(obj);return obj
pins=module('pins',ROOT/'carousel-audit/matrix/matrix.py')
base=module('switch_native',ROOT/'switch-qualification-run-native.py')
SHOW='switch-demo-show'; BACK='switch-demo-back'
IDS=(base.PLAIN,base.SELECTED_ICON,base.BOTH_ICONS,base.DISABLED_OFF,base.DISABLED_ON)
CANVAS=[248,247,250,255]; INK=[28,23,38,255]; GRAY=[119,56,71,255]
SELECTED_BG=[106,50,142,255]; SELECTED_FG=[255,250,255,255]

def full(frame,target,width,height):
    b,c=layout(frame,target)['bounds'],layout(frame,target)['clip']
    return (b['width']>0 and b['height']>0 and b['x']>=max(0,c['x'])-.5 and b['y']>=max(0,c['y'])-.5
            and b['x']+b['width']<=min(width,c['x']+c['width'])+.5 and b['y']+b['height']<=min(height,c['y']+c['height'])+.5)
def pixel(rows,x,y):
    x,y=math.floor(x),math.floor(y);require(0<=y<len(rows) and 0<=x<len(rows[y])//4,'pixel outside PNG')
    return list(rows[y][4*x:4*x+4])
def count(rows,b,expected):
    x0,y0=max(0,math.ceil(b['x'])),max(0,math.ceil(b['y']))
    x1,y1=min(len(rows[0])//4,math.floor(b['x']+b['width'])),min(len(rows),math.floor(b['y']+b['height']))
    return sum(pixel(rows,x,y)==expected for y in range(y0,y1) for x in range(x0,x1))
def diagnostics(frame,rows,variant,checked_states,focus,width,height):
    output={}
    for i,target in enumerate(IDS):
        item=node(frame,target); checked=checked_states[i]; disabled=i>=3
        require(item.get('role','').lower()=='switch' and item.get('name')==base.NAMES[target]
                and base.checked(frame,target) is checked and item.get('disabled') is disabled,'switch semantics differ: '+target)
        require(full(frame,target,width,height),'switch row clipped: '+target)
        track=layout(frame,target+'-track')['bounds']; handle=layout(frame,target+'-handle')['bounds']
        label=layout(frame,target+'-label')['bounds']; ring=layout(frame,target+'-focus-ring')['bounds']
        require(abs(track['width']-52)<.1 and abs(track['height']-32)<.1,'track dimensions differ: '+target)
        require(full(frame,target+'-track',width,height) and full(frame,target+'-handle',width,height)
                and full(frame,target+'-label',width,height),'art or label clipped: '+target)
        chosen=checked and variant=='radio-selected-pair'
        face=SELECTED_BG if chosen else CANVAS
        mark=SELECTED_FG if chosen else (GRAY if disabled else INK)
        icon_color=face
        center=handle['x']+handle['width']/2
        x=track['x']+(10 if center>track['x']+track['width']/2 else 42)
        face_pixel=pixel(rows,x,track['y']+track['height']/2)
        require(face_pixel==face,'track paint differs: '+target+' '+repr(face_pixel))
        handle_count=count(rows,handle,mark)
        require(handle_count>=80,'handle paint missing: '+target)
        expected_icon=i>=2 or (i==1 and checked)
        icon=find(frame,target+'-icon')[1]
        require((icon is not None)==expected_icon,'icon presence differs: '+target)
        icon_count=None
        if icon is not None:
            require(full(frame,target+'-icon',width,height),'icon clipped: '+target)
            icon_count=count(rows,layout(frame,target+'-icon')['bounds'],icon_color)
            require(icon_count>=8,'icon paint missing: '+target)
        label_count=count(rows,label,GRAY if disabled else INK)
        require(label_count>=8,'label paint missing: '+target)
        ring_style=node(frame,target+'-focus-ring')['style']
        focus_count=count(rows,ring,INK) if target==focus else None
        focus_top=pixel(rows,ring['x']+ring['width']/2,ring['y']+1.5) if target==focus else None
        if target==focus:
            require(ring_style['border_color']==INK and ring_style['border_width']>=3 and focus_count>=8
                    and focus_top==INK,'focus stroke missing: '+target)
        output[target]={'checked':checked,'disabled':disabled,'role':item['role'],'name':item['name'],
            'track':track,'handle':handle,'label':label,'focus_ring':ring,'track_rgba':face_pixel,
            'handle_expected':mark,'handle_pixels':handle_count,'icon_pixels':icon_count,'label_pixels':label_count,'focus_pixels':focus_count,'focus_top_rgba':focus_top}
    return output

def save(app,plan,label,frame,variant,states,focus,width,height):
    shot=capture(app,plan,label,frame=frame)
    (plan.out/(label+'-frame.json')).write_text(json.dumps(frame,indent=2,ensure_ascii=False)+'\n')
    w,h,rows=read_png((plan.out/shot['name']).read_bytes());require((w,h)==(width,height),'PNG dimensions differ')
    paint=diagnostics(frame,rows,variant,states,focus,width,height)
    (plan.out/(label+'-paint.json')).write_text(json.dumps(paint,indent=2,ensure_ascii=False)+'\n')
    return {'screenshot':shot,'frame':label+'-frame.json','paint':label+'-paint.json','focus':focused(frame),'samples':paint}

def case(args,name,viewport,compact,variant):
    folder=args.out/name;folder.mkdir();(folder/'logs').mkdir()
    plan=SimpleNamespace(gallery=str(args.gallery),cli=str(args.cli),out=folder,logs=folder/'logs',native_args=('--forced-colors',variant))
    with launch(plan,name,*viewport) as app:
        frame=base.open_demo(app);frame=base.prepare_profile(app,frame,compact,compact,compact)
        trace=base.focus_to(app,base.PLAIN);frame=settle(app)
        shots={'initial':save(app,plan,'initial',frame,variant,(False,True,False,False,True),base.PLAIN,*viewport)}
        disabled_before=[base.checked(frame,x) for x in IDS]
        for target in (base.DISABLED_OFF,base.DISABLED_ON):
            app.wire('Action.activate',{'id':target},expected_error='disabled')
        frame=settle(app);require([base.checked(frame,x) for x in IDS]==disabled_before and focused(frame)==base.PLAIN,'disabled action changed state/focus')
        trace.extend(base.focus_to(app,base.SELECTED_ICON));app.key('space');frame=settle(app)
        require(focused(frame)==base.SELECTED_ICON,'selected-only focus moved')
        shots['selected_icon_off']=save(app,plan,'selected-icon-off',frame,variant,(False,False,False,False,True),base.SELECTED_ICON,*viewport)
        trace.extend(base.focus_to(app,base.BOTH_ICONS));app.key('space');frame=settle(app)
        require(focused(frame)==base.BOTH_ICONS,'both-icons focus moved')
        shots['both_icons_on']=save(app,plan,'both-icons-on',frame,variant,(False,False,True,False,True),base.BOTH_ICONS,*viewport)
        tab=[]
        for _ in range(8): app.key('tab');tab.append(focused(app.dom()))
        require(base.DISABLED_OFF not in tab and base.DISABLED_ON not in tab,'disabled switch received Tab focus')
        if compact:
            frame=settle(app); track=layout(frame,base.BOTH_ICONS+'-track')['bounds']; label=layout(frame,base.BOTH_ICONS+'-label')['bounds'];handle=layout(frame,base.BOTH_ICONS+'-handle')['bounds']
            require(track['x']+track['width']<label['x'] and abs(handle['x']+handle['width']/2-track['x']-16)<1,'compact RTL geometry differs')
        trace.extend(base.focus_to(app,BACK));app.key('enter');frame=settle(app)
        require(find(frame,'switch-demo-title')[1] is None and focused(frame)==SHOW,'Back focus not restored')
        require(app.proc.poll() is None,'Gallery exited early')
    require(app.proc.poll() is not None and plan.window_samples and not plan.window_errors
            and all(type(v) in (int,float) and v==0 for v in plan.window_samples),'window/process guard failed')
    return {'profile':name,'viewport':viewport,'injected_palette':variant,'compact_rtl_200':compact,
            'captures':shots,'focus_trace':trace,'disabled_tab_trace':tab,'disabled_activation':'rejected',
            'focus_after_back':SHOW,'window_samples':plan.window_samples,'window_errors':plan.window_errors,'process_exited':True}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('source','source-manifest','gallery','cli','out'):p.add_argument('--'+key,type=Path,required=True)
    for key in ('commit','tree','parent','manifest-sha256','gallery-sha256','cli-sha256'):p.add_argument('--'+key,required=True)
    a=p.parse_args()
    for key in ('source','source_manifest','gallery','cli'):setattr(a,key,getattr(a,key).resolve(strict=True))
    a.out=a.out.resolve();require(not a.out.exists() and a.out.parent==(ROOT/'receipts').resolve() and a.out.name.startswith('switch-native-forced-'),'output must be fresh Switch receipt')
    before=pins.check_pins(a);require(before['source_files']==801,'expected 801 source paths')
    a.out.mkdir(mode=0o700);cases=[]
    for variant in ('field-pair','radio-selected-pair'):
        cases.append(case(a,'wide-light-'+variant,(960,804),False,variant))
        cases.append(case(a,'compact-dark-rtl-200-'+variant,(320,960),True,variant))
    require(pins.check_pins(a)==before,'source or binary changed')
    report={'status':'PASS','pins':before,'profiles':cases,'limits':[
        'Injected palettes do not prove OS high-contrast delivery or spoken accessibility.',
        'Headless activation is not physical input; disabled callback counts are not independently exposed by Native DOM.',
        'Compact profile is 320 by 960 to fit all five controls; 320 by 640 is not established.',
        'A separate exact stock build receipt must bind the binaries to source.']}
    (a.out/'report.json').write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n')
    (a.out/'SHA256SUMS').write_text(''.join(f'{digest(x)}  {x.relative_to(a.out).as_posix()}\n' for x in sorted(a.out.rglob('*')) if x.is_file() and x.name!='SHA256SUMS'))
    print(json.dumps({'status':'PASS','profiles':len(cases)}))
if __name__=='__main__':main()

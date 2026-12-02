#!/usr/bin/env python3
"""Audit original M274–277 and M397–398 Switch browser evidence offline."""
import argparse
import functools
import hashlib
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / 'carousel-audit/matrix/tools'))
from gallery_transport import read_png

REPORTS=('browser-material-switch.json','browser-material-switch-forced.json','browser-material-switch-thumb-drag.json')
PNGS=('material-switch-wide-settled.png','material-switch-hovered.png','material-switch-held.png',
      'material-switch-compact-dark-rtl-200.png','material-switch-contrast-normal.png',
      'material-switch-forced.png','material-switch-contrast-restored.png',
      'material-switch-thumb-drag-compact-dark-rtl-200.png')
IDS=('switch-demo-plain','switch-demo-selected-icon','switch-demo-both-icons','switch-demo-disabled-off','switch-demo-disabled-on')
NAMES=('通知','相機','行動網路同步','位置存取','自動備份')
INITIAL=[False,True,False,False,True]
SPACE=[True,True,False,False,True]
CLICK=[True,False,False,False,True]
LABEL=[True,False,True,False,True]

def need(value,message):
    if not value: raise ValueError(message)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def prop(node,name): return next((p['value'].get('value') for p in node.get('properties',[]) if p.get('name')==name),None)
def nodes(values,expected):
    need(len(values)==5,'five AX nodes required')
    for i,(n,name,checked) in enumerate(zip(values,NAMES,expected)):
        need(n.get('ignored') is False and n['role']['value']=='switch' and n['name']['value']==name, 'AX name or role differs: '+name)
        need(prop(n,'checked')==('true' if checked else 'false') and (prop(n,'disabled') is True)==(i>=3),'AX state differs: '+name)
def state(s,values,changes): need(s['checked']==values and s['changes']==changes,'controlled state/count differs')
def center(rect): return (rect[0]+rect[2]/2,rect[1]+rect[3]/2)
def trace(rows,device,events):
    sequence=[r['kind'] for r in rows if r.get('device')==device and r.get('trusted') is True]
    at=0
    for event in sequence:
        if at<len(events) and event==events[at]: at+=1
    need(at==len(events),'trusted '+device+' sequence missing')
@functools.lru_cache(maxsize=2)
def decoded(p): return read_png(p.read_bytes())
def pixel(p,canvas,point):
    width,height,rows=decoded(p); scale=width/canvas[2]
    need(scale>0 and abs(scale-2)<.01,'expected 2x screenshot scale')
    x,y=[math.floor((canvas[i]+point[i])*scale) for i in (0,1)]
    need(0<=x<width and 0<=y<height,'pixel outside screenshot')
    return list(rows[y][4*x:4*x+3])
def count(p,canvas,rect,color):
    width,height,rows=decoded(p);scale=width/canvas[2]
    x0,y0=[math.floor((canvas[i]+rect[i])*scale) for i in (0,1)]
    x1,y1=math.ceil((canvas[0]+rect[0]+rect[2])*scale),math.ceil((canvas[1]+rect[1]+rect[3])*scale)
    need(0<=x0<x1<=width and 0<=y0<y1<=height,'sample rect outside screenshot')
    color=bytes(color[:3]);return sum(rows[y][4*x:4*x+3]==color for y in range(y0,y1) for x in range(x0,x1))

def audit(folder,mode):
    for name in REPORTS+PNGS: need((folder/name).is_file() and not (folder/name).is_symlink(),'missing original: '+name)
    a,f,d=[json.loads((folder/name).read_text()) for name in REPORTS]
    need(all(not x.get('failure') and x.get('errors')==[] for x in (a,f,d)) and f.get('passed') is True,'reported failure')
    adapter=a['adapter']; ident=(str(adapter.get('vendor',''))+' '+str(adapter.get('architecture',''))).lower()
    if mode=='metal': need(adapter.get('isFallbackAdapter') is False and 'apple' in ident and 'metal' in ident,'Apple Metal differs')
    else: need(adapter.get('isFallbackAdapter') is True and 'swiftshader' in ident,'SwiftShader differs')
    need(a['reduced_motion'] is False and d['steps']==['M398'],'motion preference/steps differ')
    access=a['accessibility'];state(access['state'],INITIAL,0);nodes(access['nodes'],INITIAL)
    need(access['tab_order']==['switch-demo-theme','switch-demo-rtl','switch-demo-large-text',*IDS[:3],'switch-demo-back'] and access['wrap_reverse']==IDS[2], 'tab/disabled skip differs')
    need(access['focused_node']['name']['value']==NAMES[2] and prop(access['focused_node'],'focused') is True,'keyboard AX focus differs')
    controls=access['controls']; need(len(controls)==5 and all(c['track'][2:]==[52.,32.] for c in controls),'track dimensions differ')
    need(controls[0]['handle'][2:]==[16.,16.] and controls[0]['icon'] is None and all(c['handle'][2:]==[24.,24.] and c['icon'][2:]==[16.,16.] for c in controls[1:]) and access['selected_icon_primary_pixels']>12,'icon configurations differ')
    act=a['activation'];need(act['space']['id']==IDS[0] and act['click']['id']==IDS[1] and act['disabled_pointer']==list(IDS[3:]),'activation targets differ')
    state(act['space']['state'],SPACE,1);state(act['click']['state'],CLICK,2);nodes(act['nodes_after'],CLICK)
    press=a['press_geometry'];state(press['outside_state'],CLICK,2);state(press['canceled_state'],CLICK,2)
    need(press['hover']['handle'][2:]==[16.,16.] and press['mouse_held']['handle'][2:]==[28.,28.] and press['touch_held']['handle'][2:]==[28.,28.] and press['touch_cancel']['handle'][2:]==[16.,16.] and press['mouse_release_outside']['handle'][2:]==[16.,16.],'press/cancel geometry differs')
    comp=a['compact'];state(comp['state'],LABEL,3);nodes(comp['nodes'],LABEL)
    need(comp['viewport']==[320,640] and comp['dark'] is True and comp['state']['rtl'] is True and comp['state']['text_scale']==2 and comp['before']['label'][3]>=96 and comp['before']['label'][3]>2*comp['wide_label_height'] and center(comp['selected']['handle'])[0]<center(comp['before']['handle'])[0] and comp['label_focus']=={'runtime':IDS[2],'browser':'surface'} and comp['focus_restored']=='switch-demo-show','compact RTL/focus differs')
    ltr,rtl=d['ltr'],d['rtl'];need(ltr['initial']==INITIAL and ltr['committed']==SPACE and ltr['changes']==1 and ltr['touch_committed']==INITIAL and ltr['changes_after_touch']==2 and ltr['vertical_motion']=='unchanged' and ltr['same_on_side']=='unchanged' and ltr['disabled']=='unchanged','drag commits differ')
    nodes(ltr['preview_nodes'],INITIAL)
    geom=ltr['geometries'];mid=center(geom['ltr_off']['track'])[0]
    need(center(geom['ltr_off']['handle'])[0]<ltr['same_side'][0]<mid<ltr['preview'][0] and ltr['touch_cancel_preview'][0]<mid and center(ltr['touch_cancel_return']['handle'])[0]>mid and ltr['touch_preview'][0]<mid,'drag preview/cancel differs')
    state(ltr['states']['mouse'],SPACE,1);state(ltr['states']['touch'],INITIAL,2)
    need(ltr['states']['touch']['drag_cancellations']>=1 and ltr['states']['touch']['drag_updates']>0,'drag cancellation not recorded')
    trace(ltr['mouse_trace'],'mouse',['pointerdown','pointermove','pointerup']);trace(ltr['touch_trace'],'touch',['pointerdown','pointermove','pointercancel','pointerdown','pointermove','pointerup'])
    nodes(rtl['preview_nodes'],INITIAL);state(rtl['state'],[False,True,True,False,True],3)
    need(rtl['viewport']==[320,640] and rtl['dark'] is True and rtl['text_scale']==2 and rtl['state']['rtl'] is True and rtl['focus']==IDS[2] and rtl['active_element']=='surface' and rtl['readable_label_pixels']>0 and center(rtl['selected']['handle'])[0]<center(rtl['before']['handle'])[0] and rtl['committed']==[False,True,True,False,True], 'RTL drag differs')
    trace(rtl['touch_trace'],'touch',['pointerdown','pointermove','pointercancel','pointerdown','pointermove','pointerup'])
    force=f['forced_colors']; normal=force['normal']; forced=force['forced'];restored=force['restored']; pref=forced['preference'];sysc=pref['system_colors']; canvas=sysc['canvas'];selected=sysc.get('selected_item'); pair=selected if isinstance(selected,dict) else canvas
    need(normal['preference']['mode']=='normal' and pref['mode']=='forced' and restored['preference']['mode']=='normal' and restored['focused']==IDS[0], 'forced restoration differs')
    nodes(forced['nodes'],INITIAL);state(force['activation']['state'],SPACE,1);nodes(force['activation']['nodes'],SPACE)
    need(force['activation']['focused']==IDS[0] and forced['selected_pair_present']==isinstance(selected,dict) and forced['focus_ink']==canvas['foreground'][:3], 'forced focus/pair differs')
    gray=sysc.get('disabled_text') or canvas['foreground'];entries=forced['paint'];need(len(entries)==5 and [x['id'] for x in entries]==list(IDS),'forced configurations differ')
    image=folder/forced['capture']; image_canvas=forced['canvas']; pixels={}
    for i,row in enumerate(entries):
        checked=INITIAL[i];disabled=i>=3
        face=pair['background'] if checked and isinstance(selected,dict) else canvas['background']
        handle=pair['foreground'] if checked and isinstance(selected,dict) else (gray if disabled else canvas['foreground'])
        need(row['track']==face[:3] and row['handle']==handle[:3] and row['handle_pixels']>100 and (row['icon_pixels'] is None if i==0 else row['icon_pixels']>12) and (not disabled or row['disabled_label_pixels']>12),'forced recorded paint differs: '+IDS[i])
        box=row['layout']['track'];point=(box[0]+(10 if checked else 42),center(box)[1]);actual=pixel(image,image_canvas,point)
        handle_count=count(image,image_canvas,row['layout']['handle'],handle)
        need(actual==face[:3] and handle_count>100,'decoded forced pixels differ: '+IDS[i])
        if disabled: need(count(image,image_canvas,row['layout']['label'],gray)>12,'decoded GrayText label missing')
        pixels[IDS[i]]={'track_point':point,'track_rgb':actual,'handle_pixels':handle_count}
    theme=restored['preference']['theme'];track=restored['layout']['track'];point=(track[0]+10,center(track)[1])
    restored_rgb=pixel(folder/restored['capture'],image_canvas,point)
    need(restored_rgb==theme['primary'][:3] and normal['track']==normal['preference']['theme']['primary'][:3],'normal restoration pixels differ')
    return {'status':'PASS','adapter':adapter,'adapter_mode':mode,'steps':['M274','M275','M276','M277','M397','M398'],
            'source_originals_sha256':{name:sha(folder/name) for name in REPORTS+PNGS}, 'forced_pixels':pixels,'restored_track_rgb':restored_rgb,
            'limits':['Offline recorded evidence; provenance requires a separate source/runner seal.', 'Browser touch is CDP emulation, not physical touch.', 'These browser cases use no-preference motion; Reduce Motion is not established by these reports.', 'No live screen-reader speech or system-level color delivery is established.']}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--artifacts',type=Path,required=True);p.add_argument('--adapter',choices=('metal','swiftshader'),required=True);p.add_argument('--compare-artifacts',type=Path);p.add_argument('--compare-adapter',choices=('metal','swiftshader'));a=p.parse_args()
    result=audit(a.artifacts,a.adapter)
    if a.compare_artifacts:
        need(a.compare_adapter is not None,'--compare-adapter is required');result['comparison']=audit(a.compare_artifacts,a.compare_adapter)
    else: need(a.compare_adapter is None,'--compare-adapter requires --compare-artifacts')
    print(json.dumps(result,indent=2,ensure_ascii=False))
if __name__=='__main__':main()

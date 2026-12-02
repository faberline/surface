#!/usr/bin/env python3
"""Independently inspect raw M282–M285 and M391 Radio browser artifacts."""
import argparse
import hashlib
import json
from pathlib import Path
from png_reader import read_png

def require(ok,message):
    if not ok: raise ValueError(message)
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def props(node): return {p['name']:p['value']['value'] for p in node.get('properties',[])}
def ax_group(ax,selected):
    group=ax['group']; nodes=ax['nodes']
    require(group['role']['value']=='radiogroup' and group['name']['value']=='通知頻率' and len(nodes)==4,'radio group differs')
    require([n['role']['value'] for n in nodes]==['radio']*4 and
            [n['name']['value'] for n in nodes]==['每天','即時通知','每週一通知','每月'],'radio roles or names differ')
    values=[props(n) for n in nodes]
    require([p.get('checked') for p in values]==['true' if i==selected else 'false' for i in range(4)]
            and values[1].get('disabled') is True,'selection or disabled AX differs')
    return values
def png(root,name,point,expected,dimensions):
    p=root/name; require(p.is_file() and not p.is_symlink(),'missing PNG '+name)
    width,height,rows=read_png(p.read_bytes()); require([width,height]==dimensions,'PNG dimensions differ: '+name)
    x,y=point; actual=list(rows[y][4*x:4*x+3]); require(actual==expected,'PNG pixel differs: '+name+' '+repr(actual))
    return {'name':name,'sha256':sha(p),'dimensions':[width,height],'point':point,'rgb':actual}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--artifacts',required=True,type=Path);a=p.parse_args()
    root=a.artifacts.resolve(strict=True)
    report_path=root/'browser-material-radio.json'; forced_path=root/'browser-material-radio-forced.json'
    require(all(x.is_file() and not x.is_symlink() for x in (report_path,forced_path)),'raw reports missing')
    d=json.loads(report_path.read_text()); f=json.loads(forced_path.read_text())
    require(d.get('errors')==[] and f.get('errors')==[] and f.get('passed') is True,'Radio report failed')
    adapter=d['adapter']
    require(adapter['isFallbackAdapter'] is True and adapter['vendor'].lower()=='google'
            and adapter['architecture'].lower()=='swiftshader', 'hosted SwiftShader adapter missing')
    access=d['accessibility']; state=access['state']
    require(state['selected']=='radio-demo-weekly' and state['requests']==0 and state['rtl'] is False and state['text_scale']==1,'initial state differs')
    ax= ax_group(access['accessibility'],2);require(ax[2].get('focused') is True,'initial keyboard focus differs')
    require(access['tab_order'].count('radio-demo-weekly')==1 and 'radio-demo-locked' not in access['tab_order'] and access['reverse_tab']=='radio-demo-weekly','roving Tab order differs')
    keyboard=d['keyboard']; arrows=keyboard['arrows']
    require([(x['key'],x['target'],x['state']['requests']) for x in arrows]==[('ArrowRight','radio-demo-monthly',1),('ArrowDown','radio-demo-daily',2),('ArrowRight','radio-demo-weekly',3),('ArrowUp','radio-demo-daily',4),('ArrowLeft','radio-demo-monthly',5)],'keyboard selection/wrap differs')
    require(keyboard['empty_entry']=={'forward':'radio-demo-daily','reverse':'radio-demo-monthly'} and keyboard['space']['normal']['requests']==6 and keyboard['space']['after_selection_repeat']['requests']==6 and all(e['trusted'] for e in keyboard['space']['native_events']),'empty or repeat behavior differs')
    pointer=d['pointer']; held=pointer['held']; base=pointer['whole_row']['state']
    require(pointer['label']['state']['selected']=='radio-demo-weekly' and pointer['same_label_and_ring']['requests']==pointer['label']['state']['requests']
            and base['selected']=='radio-demo-monthly' and base['requests']==pointer['label']['state']['requests']+1
            and held['state']['requests']==base['requests'] and held['outside']['requests']==base['requests']
            and held['touch_cancel']['requests']==base['requests'] and pointer['disabled']['state']['requests']==base['requests']
            and all(s['selected']=='radio-demo-monthly' for s in (held['outside'],held['touch_cancel'],pointer['disabled']['state'])),'pointer, cancel or disabled behavior differs')
    compact=d['compact']; cstate=compact['state']
    require(compact['viewport']==[320,640] and compact['dark'] is True and cstate['rtl'] is True and cstate['text_scale']==2
            and cstate['selected']=='radio-demo-weekly' and compact['focus_restored']=='radio-demo-show'
            and compact['layout']['label'][3]>compact['wide_label_height'] and compact['layout']['ring'][0]>compact['layout']['label'][0], 'compact dark RTL differs')
    force=f['forced_colors']; painted=force['forced']; pair=painted['preference']['system_colors']['selected_item']
    require(painted['preference']['mode']=='forced' and painted['ring_rgb']==pair['background'][:3] and painted['dot_rgb']==pair['foreground'][:3]
            and painted['css_witness']['selected_item']==pair and force['input']['selected']=='radio-demo-monthly'
            and force['input']['requests']==1 and force['input']['focus']=='radio-demo-monthly' and force['restored_mode']=='normal','forced SelectedItem or keyboard differs')
    # Canvas starts 44 CSS px below the page top; original screenshots use scale 2.
    screenshots=[png(root,'material-radio-contrast-forced.png',[96,784],painted['dot_rgb'],[1920,1688]),
                 png(root,'material-radio-contrast-normal.png',[96,680],force['normal']['dot'],[1920,1688]),
                 png(root,'material-radio-compact-dark-rtl-200.png',[544,1016],compact['paint']['dot'],[640,1368])]
    print(json.dumps({'status':'PASS','steps':['M282','M283','M284','M285','M391'],
        'adapter':adapter, 'files':{report_path.name:sha(report_path), forced_path.name:sha(forced_path),
                                    **{s['name']:s['sha256'] for s in screenshots}},
        'screenshots':screenshots,
        'limits':['Report values and browser accessibility nodes are saved runner observations, not independently replayed input.',
                  'Touch is emulated; OS contrast, physical input and spoken accessibility are not proven.',
                  'Pixel checks cover selected dots at fixed verified screenshot coordinates.']},indent=2))

if __name__=='__main__': main()

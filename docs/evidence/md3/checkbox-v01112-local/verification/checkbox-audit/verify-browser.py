#!/usr/bin/env python3
"""Read existing Checkbox M278–281 and M394–396 browser originals offline."""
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

REPORTS = ('browser-material-checkbox.json', 'browser-material-checkbox-forced.json', 'browser-material-checkbox-error-variants.json')
PNGS = ('material-checkbox-wide-focused.png', 'material-checkbox-wide-held.png',
        'material-checkbox-compact-invalid.png', 'material-checkbox-compact-resolved.png',
        'material-checkbox-contrast-normal.png', 'material-checkbox-forced.png',
        'material-checkbox-errors-wide-light.png', 'material-checkbox-errors-compact-dark-rtl-200.png')
NAMES = ('同步全部', '筆記', '附件', '已鎖定的專案', '允許在行動網路上同步大型附件')
START = ['mixed', 'checked', 'unchecked', 'mixed', 'unchecked']
ON = ['checked', 'checked', 'checked', 'mixed', 'unchecked']
PART = ['mixed', 'unchecked', 'checked', 'mixed', 'unchecked']
OFF = ['unchecked', 'unchecked', 'unchecked', 'mixed', 'unchecked']
ACCEPTED = ['unchecked', 'unchecked', 'unchecked', 'mixed', 'checked']

def require(value, message):
    if not value: raise ValueError(message)
def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def prop(node, key):
    return next((p['value'].get('value') for p in node.get('properties', []) if p.get('name') == key), None)
def nodes(items, values):
    require(len(items)==5, 'five checkbox AX nodes required')
    for i, (node, name, state) in enumerate(zip(items, NAMES, values)):
        require(node.get('ignored') is False and node['role']['value']=='checkbox' and node['name']['value']==name, 'AX name or role differs: '+name)
        require(prop(node,'checked')=={'checked':'true','unchecked':'false','mixed':'mixed'}[state], 'AX checked differs: '+name)
        require((prop(node,'disabled') is True)==(i==3), 'AX disabled differs: '+name)
def state(actual, values, requests):
    require(actual['values']==values and actual['requests']==requests, 'state/callback count differs')

@functools.lru_cache(maxsize=2)
def decoded(path): return read_png(path.read_bytes())

def image_colors(path, canvas, dpr, box, color):
    width,height,rows=decoded(path); x,y,w,h=box
    x0,y0=math.floor((canvas[0]+x)*dpr),math.floor((canvas[1]+y)*dpr)
    x1,y1=math.ceil((canvas[0]+x+w)*dpr),math.ceil((canvas[1]+y+h)*dpr)
    require(0<=x0<x1<=width and 0<=y0<y1<=height, 'PNG sample outside: '+str(path))
    rgb=bytes(color[:3]); count=sum(rows[j][4*i:4*i+3]==rgb for j in range(y0,y1) for i in range(x0,x1))
    return {'image_dimensions':[width,height],'rect_pixels':[x0,y0,x1-x0,y1-y0], 'rgb':list(rgb),'pixels':count}

def audit(artifacts, mode):
    for f in REPORTS+PNGS: require((artifacts/f).is_file() and not (artifacts/f).is_symlink(), 'missing artifact '+f)
    a,b,c=[json.loads((artifacts/f).read_text()) for f in REPORTS]
    require(all(not d.get('failure') and d.get('errors')==[] for d in (a,b,c)) and b.get('passed') is True, 'browser error or failed run')
    adapter=a['adapter']; info=(str(adapter.get('vendor',''))+' '+str(adapter.get('architecture',''))).lower()
    if mode=='metal': require(adapter.get('isFallbackAdapter') is False and 'apple' in info and 'metal' in info,'Apple Metal adapter differs')
    else: require(adapter.get('isFallbackAdapter') is True and 'swiftshader' in info,'SwiftShader adapter differs')
    require(a['reduced_motion'] is True,'reduced motion setting absent')
    acc=a['accessibility']; state(acc['state'], START,0); nodes(acc['nodes'],START)
    require(acc['tab_order_to_all']==['checkbox-demo-theme','checkbox-demo-rtl','checkbox-demo-large-text','checkbox-demo-all'], 'initial tab order')
    require(prop(acc['nodes'][0],'focused') is True and acc['invalid']['chrome_invalid'] is True and acc['invalid']['chrome_description']=='請勾選後再繼續。','initial focus or error description')
    paint=acc['paint']; pal=acc['state']['palette']
    require(paint['mixed_fill']==pal['primary'][:3] and paint['mixed_mark']==pal['on_primary'][:3] and paint['focus_ring']==pal['secondary'][:3] and paint['off_outline']==pal['on_surface_variant'][:3] and paint['checked_mark_pixels']>16, 'recorded normal paint differs')
    k=a['keyboard']; require(k['space']['id']=='checkbox-demo-all' and k['enter']['id']=='checkbox-demo-notes','keyboard target differs')
    state(k['space']['state'],ON,1); nodes(k['space']['nodes'],ON)
    state(k['enter']['state'],PART,2); nodes(k['enter']['nodes'],PART)
    require(prop(k['space']['nodes'][0],'focused') is True and prop(k['enter']['nodes'][1],'focused') is True, 'keyboard focus differs')
    require(k['next_tab']==['checkbox-demo-attachments','checkbox-demo-consent'] and k['reverse_tab']=='checkbox-demo-attachments','tab or disabled skip differs')
    p=a['pointer']; require(p['label_click']['target']=='checkbox-demo-notes-label' and p['label_click']['host']=='surface' and p['pointer_held']['host']=='surface','pointer target differs')
    for key in ('label_click','pointer_held'): state(p[key]['state'],ON,3)
    for key in ('mouse_release_outside','touch_cancel'): state(p[key],ON,3)
    require(p['pointer_held']['layer_rgb'] not in (p['pointer_held']['background_rgb'],paint['focus_layer']), 'pressed paint differs')
    state(p['box_click']['state'],OFF,4); nodes(p['nodes_after'],OFF)
    require(p['disabled_pointer']=='checkbox-demo-locked','disabled pointer differs')
    compact=a['compact']; require(compact['viewport']==[320,640] and compact['dark'] is True and compact['focus_restored']=='checkbox-demo-show','compact profile differs')
    inv,res=compact['invalid'],compact['resolved']; state(inv['state'],OFF,4); state(res['state'],ACCEPTED,5)
    require(inv['state']['rtl'] is True and inv['state']['text_scale']==2 and inv['layout']['label'][3]>=96 and inv['layout']['label'][3]>2*compact['wide_label_height'] and inv['layout']['art'][0]>inv['layout']['label'][0]+inv['layout']['label'][2], 'RTL or wrapping differs')
    require(inv['semantics']['chrome_invalid'] is True and inv['semantics']['chrome_description']=='請勾選後再繼續。' and res['semantics']['chrome_invalid'] is False and res['semantics']['chrome_description']=='', 'invalid transition differs')
    require(inv['help_ink_pixels']>24 and min(inv['line_ink_pixels'])>24 and res['check_ink_pixels']>16,'compact ink absent')
    f=b['forced_colors']; forced=f['forced']; fp=forced['paint']; pref=forced['preference']; syscol=pref['system_colors']; theme=pref['theme']
    require(f['normal']['mode']=='normal' and pref['mode']=='forced' and f['restored_mode']=='normal','forced mode restoration differs')
    nodes(forced['nodes'],START)
    require(prop(forced['nodes'][1],'focused') is True, 'forced focus differs')
    pair=syscol['selected_item'] if isinstance(syscol['selected_item'],dict) else {'background':theme['primary'],'foreground':theme['on_primary']}
    require(fp['selected_background']==pair['background'][:3] and fp['selected_foreground']==pair['foreground'][:3] and fp['selected_background']!=fp['selected_foreground'], 'forced selected pair differs')
    require(all(m['face_pixels']>100 and m['mark_pixels']>4 for m in forced['marks']) and len(forced['marks'])==2,'forced mark pixels absent')
    require(fp['focus_ring']==theme['focus'][:3] and fp['error_outline']==theme['error'][:3] and fp['unchecked_outline']==theme['on_surface'][:3] and fp['disabled_label_pixels']>0,'forced paint differs')
    if isinstance(syscol.get('disabled_text'),list): require(fp['disabled_outline']==syscol['disabled_text'][:3], 'GrayText differs')
    require(f['normal']['geometry']['row']==forced['geometry']['checked']['row'] and f['normal']['fill_pixels']>100, 'forced geometry or normal fill differs')
    require(c['steps']==['M395','M396'], 'error step list differs')
    pixel_proofs={}
    for key,profile in [('light','wide-light'),('dark','compact-dark-rtl-200')]:
        run=c[key]; require(run['profile']==profile and run['after_space']==['checked','checked','mixed'] and len(run['rows'])==3,'error profile differs')
        for i,row in enumerate(run['rows']):
            name=('未選取錯誤','已選取錯誤','部分選取錯誤')[i]; desc=('請確認未選取項目。','請確認已選取項目。','請確認部分選取項目。')[i]
            node=row['node']; require(node['role']['value']=='checkbox' and node['name']['value']==name and prop(node,'checked')==('false','true','mixed')[i] and prop(node,'invalid') in (True,'true') and node['description']['value']==desc,'error AX differs: '+name)
            require(row['error_pixels']>20 and (i==0 or row['on_error_pixels']>5),'reported error ink absent')
            path=artifacts/run['capture']; proof=image_colors(path,run['canvas'],run['dpr'],row['layout']['art'],run['error'])
            require(proof['pixels']>20,'decoded error color absent: '+profile+' '+name)
            if i: require(image_colors(path,run['canvas'],run['dpr'],row['layout']['art'],run['on_error'])['pixels']>5,'decoded mark color absent: '+name)
            pixel_proofs[profile+'/'+row['id']]=proof
    return {'status':'PASS','adapter_mode':mode,'adapter':adapter,'steps':['M278','M279','M280','M281','M394','M395','M396'],
            'input_sha256':{f:digest(artifacts/f) for f in REPORTS+PNGS},'decoded_error_pixels':pixel_proofs,
            'limits':['Offline reader of recorded reports and originals; input provenance requires a separate seal.', 'CDP emulated touch is not physical touch.', 'Mode restoration is recorded, not a pixel comparison of a restored screenshot.', 'Live screen-reader speech is not established.']}

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--artifacts',type=Path,required=True);p.add_argument('--adapter',choices=('metal','swiftshader'),required=True);p.add_argument('--compare-artifacts',type=Path);p.add_argument('--compare-adapter',choices=('metal','swiftshader'))
    a=p.parse_args(); result=audit(a.artifacts,a.adapter)
    if a.compare_artifacts:
        require(a.compare_adapter is not None, '--compare-adapter is required with --compare-artifacts')
        compared=audit(a.compare_artifacts,a.compare_adapter)
        result['comparison']={'status':compared['status'],'adapter_mode':a.compare_adapter,'input_sha256':compared['input_sha256'],'decoded_error_pixels':compared['decoded_error_pixels']}
    else:
        require(a.compare_adapter is None, '--compare-adapter requires --compare-artifacts')
    print(json.dumps(result,indent=2,ensure_ascii=False))
if __name__=='__main__': main()

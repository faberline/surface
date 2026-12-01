#!/usr/bin/env python3
"""Exact-source native Extended FAB variant endpoints, reduced motion."""
import argparse, importlib.util, json, sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
TOOLKIT = ROOT.parent / 'receipts/native-v01102-r5-02/native-toolkit'
sys.path.insert(0, str(TOOLKIT))
from gallery_transport import png_payload, read_png, require
from native_runtime import digest, launch, focus_by_tab, focused
from render_helpers import settle
import previous as old

spec = importlib.util.spec_from_file_location('pins', TOOLKIT / 'create-config.py')
pins = importlib.util.module_from_spec(spec); spec.loader.exec_module(pins)
COLORS = {
'light': [([233,221,255],[32,16,71]),([232,222,248],[30,25,43]),([255,217,227],[49,16,29]),([101,85,143],[255,255,255]),([98,91,113],[255,255,255]),([126,82,96],[255,255,255])],
'dark': [([77,61,117],[233,221,255]),([74,68,88],[232,222,248]),([99,59,72],[255,217,227]),([207,189,254],[54,39,93]),([203,194,219],[51,45,65]),([239,184,200],[74,37,50])]}

def check_inputs(config):
    require(digest(TOOLKIT/'config.json') == '116b092b7fd5497afc85d6be95e6e04cf0b743a1ec9fc38a918b5a290aa521b9','config changed')
    current = pins.source_check() | pins.stock_check(config['build'])
    require(all(config.get(k)==v for k,v in current.items()), 'source or binaries changed')

def shot(app, frame, path, expected, expected_ink, text_only):
    face=old.bounds(frame, old.FACE); node=old.node(frame, old.FACE)
    require(node['style']['background'][:3] == expected, 'DOM face color differs')
    require(old.node(frame,old.LABEL)['style']['foreground'][:3] == expected_ink, 'DOM label ink differs')
    if not text_only:
        require(old.node(frame,old.ICON)['fill_contour']['color'][:3] == expected_ink, 'DOM icon ink differs')
    path.write_bytes(png_payload(app.wire('Page.screenshot', {'scale':1,'max_side':1100})))
    w,h,rows=read_png(path.read_bytes()); require((w,h)==(1100,880),'PNG dimensions differ')
    def pixel(x,y): return list(rows[int(y)][int(x)*4:int(x)*4+3])
    x,y=face['x'],face['y']; width,height=face['width'],face['height']
    top=pixel(x+width/2,y+4); corner=pixel(x+2,y+2)
    inset=min(node['style']['corners']['top_left']/2+1.5,18)
    inside=pixel(x+inset,y+inset)
    require(old.color_near(top,expected,5) and old.color_near(inside,expected,5) and not old.color_near(corner,expected,10),'PNG face or contour differs')
    def count_ink(target):
        box=old.bounds(frame,target); count=0
        for py in range(max(0,int(box['y'])),min(h,int(box['y']+box['height']))):
            for px in range(max(0,int(box['x'])),min(w,int(box['x']+box['width']))):
                if old.color_near(pixel(px,py),expected_ink,30): count+=1
        require(count>=16,'PNG ink missing for '+target)
        return count
    label_count=count_ink(old.LABEL); icon_count=None if text_only else count_ink(old.ICON)
    return {'file':path.name,'sha256':digest(path),'face_top':top,'face_inside':inside,'corner':corner,'label_ink_pixels':label_count,'icon_ink_pixels':icon_count}

def main():
    parser=argparse.ArgumentParser(); parser.add_argument('--out',type=Path,required=True); args=parser.parse_args()
    out=args.out.resolve(); require(out.is_relative_to(ROOT) and out != ROOT, 'output must be a new directory inside native-matrix')
    config=json.loads((TOOLKIT/'config.json').read_text()); check_inputs(config)
    out.mkdir(mode=0o700); (out/'logs').mkdir()
    plan=SimpleNamespace(gallery=str(TOOLKIT/'native-bin/surface-material-gallery'),cli=str(TOOLKIT/'native-bin/surface-devtools'),out=out,logs=out/'logs')
    records=[]
    with launch(plan,'matrix',1100,880) as app:
        old.open_demo(app)
        for theme in ('light','dark'):
            if theme=='dark': old.act(app,'theme')
            for pi,palette in enumerate(old.PALETTES):
                old.act(app,'color-'+palette)
                for size in old.SIZES:
                    old.act(app,'size-'+size)
                    for text in (False,True):
                        if text: old.act(app,'text-only')
                        for lowered in (False,True):
                            if lowered: old.act(app,'lowered')
                            frame=settle(app); geom=old.layout_check(frame,size,text_only=text)
                            name=f'{theme}-{palette}-{size}-'+('text' if text else 'icon')+'-'+('lowered' if lowered else 'standard')
                            (out/(name+'.json')).write_text(json.dumps(frame,ensure_ascii=False,sort_keys=True)+'\n')
                            image=shot(app,frame,out/(name+'.png'),*COLORS[theme][pi],text)
                            records.append({'theme':theme,'palette':palette,'size':size,'text_only':text,'lowered':lowered,'geometry':geom,'shadows':old.node(frame,old.FACE)['box_shadows'],'frame':name+'.json','image':image})
                            if lowered:
                                require(records[-1]['shadows'] != records[-2]['shadows'], 'lowered shadow did not change')
                                old.act(app,'lowered')
                        if text: old.act(app,'text-only')
                    print('PASS',theme,palette,size,flush=True)
        focus_by_tab(app, old.ACTION)
        before = app.dom()
        require(focused(before) == old.ACTION, 'focus missing')
        require(old.find(before, 'extended-fab-status')[1] is None, 'action already activated')
        app.key('enter')
        after = old.node(settle(app), 'extended-fab-status')['text']
        require(after == '已新增 1 則筆記', 'Enter did not activate exactly once')
    require(len(records)==144,'matrix incomplete'); check_inputs(config)
    report={'source_commit':config['source_commit'],'source_tree':config['source_tree'],'config_sha256':digest(TOOLKIT/'config.json'),'gallery_sha256':digest(Path(plan.gallery)),'cli_sha256':digest(Path(plan.cli)),'reduced_motion':True,'records':records,'keyboard':{'before':None,'focused':old.ACTION,'after':after},'window_samples':plan.window_samples}
    (out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    (out/'SHA256SUMS').write_text(''.join(f'{digest(p)}  {p.relative_to(out)}\n' for p in sorted(out.rglob('*')) if p.is_file() and p.name!='SHA256SUMS'))
    print('PASS 144 native cases; output',out,flush=True)
if __name__=='__main__': main()

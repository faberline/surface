#!/usr/bin/env python3
"""Native Progress Gallery matrix. Does not build binaries or infer their provenance."""
import argparse, hashlib, json, math, re, subprocess, sys
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT/'tools'))
from gallery_transport import require, read_png
from native_runtime import launch, digest, same_box
from render_helpers import node, layout, settle, capture

CASES = {
 'progress-linear-flat': ('線形進度','linear','flat','default'),
 'progress-linear-wavy': ('波形線形進度','linear','wavy','default'),
 'progress-circular-flat': ('圓形進度','circular','flat','default'),
 'progress-circular-wavy': ('波形圓形進度','circular','wavy','default'),
 'progress-linear-custom': ('自訂色線形進度','linear','wavy','both'),
 'progress-circular-custom': ('自訂色圓形進度','circular','wavy','both'),
 'progress-circular-custom-flat': ('自訂色平直圓形進度','circular','flat','both'),
 'progress-circular-active-only': ('自訂前景圓形進度','circular','flat','active'),
 'progress-circular-track-only': ('自訂軌道圓形進度','circular','wavy','track'),
 'progress-thickness-linear-default': ('線形四進度','linear','flat','default'),
 'progress-thickness-linear-eight': ('線形八進度','linear','flat','default'),
 'progress-thickness-linear-wave': ('線形波形八進度','linear','wavy','default'),
 'progress-thickness-circular-default': ('圓形四進度','circular','flat','default'),
 'progress-thickness-circular-eight': ('圓形八進度','circular','flat','default'),
 'progress-thickness-circular-wave': ('圓形波形八進度','circular','wavy','default'),
}
DEFAULT={'light':([101,85,143],[232,222,248]),'dark':([207,189,254],[74,68,88])}
CUSTOM_ACTIVE=[0,96,80]; CUSTOM_TRACK=[178,223,219]

def git(source,*args):
    return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()

def check_inputs(a):
    require(re.fullmatch(r'[0-9a-f]{40}',a.commit) and re.fullmatch(r'[0-9a-f]{40}',a.tree) and re.fullmatch(r'[0-9a-f]{40}',a.parent),'full commit/tree/parent required')
    require(git(a.source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==[a.commit,a.tree,a.parent],'source HEAD/tree/parent differ')
    require(not git(a.source,'status','--porcelain','--untracked-files=all'),'source dirty')
    require(digest(a.source_manifest)==a.manifest_sha256,'source manifest digest differs')
    rows={}
    for line in a.source_manifest.read_text().splitlines():
        sha,name=line.split('  ',1); path=Path(name)
        require(re.fullmatch('[0-9a-f]{64}',sha) and not path.is_absolute() and '..' not in path.parts and name not in rows,'unsafe source manifest row')
        rows[name]=sha
    tracked=git(a.source,'ls-files','-z').split('\0'); tracked=[n for n in tracked if n]
    require(sorted(rows)==sorted(tracked),'manifest must cover exact tracked source')
    for name,sha in rows.items():
        path=a.source/name; require(path.is_file() and not path.is_symlink() and digest(path)==sha,'source mismatch '+name)
    require(digest(a.gallery)==a.gallery_sha256 and digest(a.cli)==a.cli_sha256,'binary digest differs')
    return {'commit':a.commit,'tree':a.tree,'parent':a.parent,'source_manifest_sha256':a.manifest_sha256,'source_files':len(rows),'gallery_sha256':a.gallery_sha256,'cli_sha256':a.cli_sha256}

def selected(frame,id):
    n=node(frame,id)
    for k in ('checked','selected'):
        if type(n.get(k)) is bool: return n[k]
    raise RuntimeError('missing selected state '+id)

def select(app,id,value):
    f=settle(app)
    if selected(f,id)!=value: app.activate(id); f=settle(app)
    require(selected(f,id)==value,'control mismatch '+id)
    return f

def ranges(seq):
    runs=[]
    for i in seq:
        if not runs or i>runs[-1][-1]+1: runs.append([i])
        else: runs[-1].append(i)
    return [[r[0],r[-1],len(r)] for r in runs]

def sample(rows,box,active,track,geometry):
    h=len(rows); w=len(rows[0])//4
    left,top=math.ceil(box['x']),math.ceil(box['y'])
    right,bottom=math.floor(box['x']+box['width']),math.floor(box['y']+box['height'])
    require(0<=left<right<=w and 0<=top<bottom<=h,'specimen outside PNG')
    def rgb(x,y): return rows[y][x*4:x*4+3]
    def close(pixel,color): return max(abs(a-b) for a,b in zip(pixel,color))<=12
    counts={}; scans={}; positions={}
    for name,color in [('active',active),('track',track)]:
        pts=[(x,y) for y in range(top,bottom) for x in range(left,right) if close(rgb(x,y),color)]
        counts[name]=len(pts)
        positions[name]=set(pts)
        # Scan selected vertical and horizontal lines. These are raster run lengths,
        # not a normal-to-curve stroke measurement for wavy or circular paint.
        xc=(left+right)//2; yc=(top+bottom)//2
        scans[name]={'vertical_center':ranges([y for y in range(top,bottom) if close(rgb(xc,y),color)]),'horizontal_center':ranges([x for x in range(left,right) if close(rgb(x,yc),color)])}
    require(counts['active']>=4,'active pixels missing')
    # In dark mode a 25% covered active edge can have the exact track RGB.
    # Require track paint away from that antialiased edge for a positive witness.
    active_pixels = positions['active']
    isolated_track = sum(
        not any((x + dx, y + dy) in active_pixels for dx in range(-2, 3) for dy in range(-2, 3))
        for x, y in positions['track']
    )
    return {'bounds_px':[left,top,right,bottom],'active_rgb':active,'track_rgb':track,'pixels':counts,'isolated_track_pixels':isolated_track,'centerline_raster_runs':scans,'thickness_scope':'centerline runs only; circular/wavy curve-normal stroke thickness is not established' if geometry!='linear-flat' else 'centerline runs only; inspect track band for exact stroke thickness'}

def semantics(frame,id,name,known):
    n=node(frame,id); require(n.get('role')=='Progress' and n.get('name')==name,'role/name mismatch '+id)
    require(n.get('tab_index') is None and n.get('action') is None,'indicator is not passive '+id)
    rng=n.get('range')
    if known: require(rng is not None and rng.get('min')==0 and rng.get('max')==1 and abs(rng.get('value',-1)-.25)<1e-9,'known range mismatch '+id)
    else: require(rng is None,'unknown stale range '+id)
    return {'role':n['role'],'name':n['name'],'range':rng,'tab_index':n.get('tab_index'),'action':n.get('action')}

def profile(a,pins,out,theme,known,compact):
    label=theme+'-'+('known' if known else 'unknown')+('-rtl-200' if compact else '-wide')
    folder=out/label; folder.mkdir(); (folder/'logs').mkdir()
    plan=SimpleNamespace(gallery=str(a.gallery),cli=str(a.cli),out=folder,logs=folder/'logs')
    width=320 if compact else 960; height=2000
    with launch(plan,label,width,height) as app:
        app.activate('section-1'); settle(app); app.activate('progress-demo-show'); settle(app)
        for id,val in [('theme',theme=='dark'),('progress-rtl',compact),('progress-scale',compact),('progress-motion',False)]: select(app,id,val)
        active_mode = 'progress-mode-known' if known else 'progress-mode-unknown'
        other_mode = 'progress-mode-unknown' if known else 'progress-mode-known'
        select(app, active_mode, True)
        require(not selected(settle(app), other_mode), 'progress mode is not exclusive')
        if known: select(app,'progress-value-25',True)
        frame=settle(app); (folder/'frame.json').write_text(json.dumps(frame,ensure_ascii=False,indent=2)+'\n')
        image=capture(app,plan,'gallery',frame=frame)
        w,h,rows=read_png((folder/image['name']).read_bytes()); require((w,h)==(width,height),'PNG viewport mismatch')
        results={}
        for id,(name,geometry,shape,colors) in CASES.items():
            sem=semantics(frame,id,name,known); measured=layout(frame,id); bounds=measured['bounds']
            require(same_box(measured['clip'],bounds),'clipped '+id)
            active,track=DEFAULT[theme]
            if colors in ('both','active'): active=CUSTOM_ACTIVE
            if colors in ('both','track'): track=CUSTOM_TRACK
            pixels=sample(rows,bounds,active,track,geometry+'-'+shape)
            # Unknown flat circular default/active-only explicitly omit track.
            absent=not known and geometry=='circular' and shape=='flat' and colors in ('default','active')
            if absent:
                nodes = frame['dom']['nodes']
                owner = next(i for i, entry in enumerate(nodes) if entry.get('stable_id') == id)
                paints = [entry['fill_contour']['color'][:3] for entry in nodes
                          if entry.get('parent') == owner and 'fill_contour' in entry]
                require(paints == [active] and pixels['isolated_track_pixels'] == 0,
                        'unexpected default unknown circular track ' + id)
            else:
                require(pixels['isolated_track_pixels'] >= 4, 'track pixels missing ' + id)
            results[id]={'geometry':geometry,'shape':shape,'color_override':colors,'semantics':sem,'layout':measured,'pixels':pixels}
    require(app.proc.returncode is not None,'Gallery not reaped')
    return {'profile':label,'theme':theme,'known':known,'viewport':[width,height],'rtl':compact,'text_scale':2 if compact else 1,'image':image,'frame':'frame.json','specimens':results,'window_samples':plan.window_samples,'reduced_motion':True}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for k in ('source','source-manifest','gallery','cli','out'): p.add_argument('--'+k,required=True,type=Path)
    for k in ('commit','tree','parent','manifest-sha256','gallery-sha256','cli-sha256'): p.add_argument('--'+k,required=True)
    a=p.parse_args(); a.source=a.source.resolve(strict=True); a.source_manifest=a.source_manifest.resolve(strict=True); a.gallery=a.gallery.resolve(strict=True); a.cli=a.cli.resolve(strict=True); a.out=a.out.resolve()
    pins=check_inputs(a); require(not a.out.exists(),'output already exists'); a.out.mkdir(parents=False,mode=0o700)
    results=[]
    for theme,known,compact in [('light',True,False),('light',False,False),('dark',True,False),('dark',False,False),('dark',True,True),('dark',False,True)]:
        results.append(profile(a,pins,a.out,theme,known,compact)); print('PASS',results[-1]['profile'],flush=True)
    require(check_inputs(a)==pins,'inputs changed during run')
    report={'pins':pins,'profiles':results,'coverage':'16 core combinations plus 8 compact RTL core combinations and 11 public Gallery style specimens per profile','limits':['static reduced-motion endpoints only','320 x 2000 is a tall narrow specimen capture, not short viewport scrolling','centerline raster runs do not establish circular or wavy normal stroke thickness','binary hashes bind inputs but do not by themselves prove binaries were built from source','no live screen-reader speech or physical device input']}
    (a.out/'report.json').write_text(json.dumps(report,ensure_ascii=False,indent=2)+'\n')
    (a.out/'SHA256SUMS').write_text(''.join(f'{digest(f)}  {f.relative_to(a.out)}\n' for f in sorted(a.out.rglob('*')) if f.is_file() and f.name!='SHA256SUMS'))
    print('CAPTURED',a.out,flush=True)
if __name__=='__main__': main()

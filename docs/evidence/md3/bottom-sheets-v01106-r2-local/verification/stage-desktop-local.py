#!/usr/bin/env python3
"""Seal exact-source Bottom Sheets local evidence. No application is launched."""
import argparse, hashlib, json, re, shutil, subprocess, sys, shlex
from pathlib import Path, PurePosixPath
ROOT=Path(__file__).resolve().parents[1];KIT=ROOT/'bottom-sheet-audit';SUFFIX=['M447','M448','M456','M457','M462','M463']
def need(v,m):
    if not v: raise ValueError(m)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def read(p):return json.loads(Path(p).read_text())
def git(src,*args):return subprocess.check_output(['git','--no-optional-locks','-C',str(src),*args],text=True).strip()
def copy(a,b):
    a=Path(a);b=Path(b);need(a.is_file() and not a.is_symlink(),'unsafe or missing file '+str(a));b.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(a,b)
def sums(root):
    root=Path(root).resolve(strict=True);rows={}
    for line in (root/'SHA256SUMS').read_text().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'malformed checksum');q=PurePosixPath(m[2]);need(not q.is_absolute() and '..' not in q.parts and '\\' not in m[2] and m[2] not in rows,'unsafe checksum path');rows[m[2]]=m[1]
        f=root.joinpath(*q.parts);need(f.resolve(strict=True).is_relative_to(root) and f.is_file() and not f.is_symlink() and sha(f)==m[1],'checksum differs: '+m[2])
    need(rows and set(rows)=={x.relative_to(root).as_posix() for x in root.rglob('*') if x.is_file() and x!=root/'SHA256SUMS'},'checksum inventory differs')

GPU_COMMANDS=(
    'cap cargo test --locked -p surface-wgpu --test it gpu_offscreen -- --ignored --nocapture',
    'cap cargo test --locked -p surface-wgpu --lib gpu_offscreen_raster_cache -- --ignored --nocapture',
)
GPU_REQUIRED=('gpu_offscreen_nested_rounded_scopes_clip_and_composite_once',
              'gpu_offscreen_rounded_scope_preserves_all_paint_lanes')

def verify_gpu(folder, pin, pin_path, expected, source):
    sums(folder)
    observation=read(folder/'observation.json');receipt=read(folder/'source-pin.json')
    reported=tuple(observation[key] for key in ('source_commit','source_tree','source_parent','source_manifest_sha256'))
    need(reported==expected and observation['source_files']==pin['source_files'],'GPU observation source differs')
    identity=receipt['identity']
    need(tuple(identity[key] for key in ('candidate','tree','parent','manifest_sha256'))==expected
         and identity['source_files']==pin['source_files'] and identity['gpu_script_sha256']==sha(source/'scripts/check-gpu.sh')
         and receipt['preparation_receipt_sha256']==sha(pin_path)
         and receipt['source_manifest_sha256']==expected[3],'GPU preparation/source pin differs')
    target=Path('/tmp/cargo-target',f'surface-{source.name}').resolve()
    need(receipt['target']==str(target) and receipt['command']==['/bin/sh','scripts/check-gpu.sh'],
         'GPU target or command differs')
    script=(source/'scripts/check-gpu.sh').read_text()
    commands=tuple(line.strip() for line in script.splitlines() if line.strip().startswith('cap cargo '))
    need(commands==GPU_COMMANDS and tuple(receipt['gpu_commands'])==GPU_COMMANDS
         and tuple(observation['gpu_commands'])==GPU_COMMANDS
         and observation['command']==['/bin/sh','scripts/check-gpu.sh'],'GPU command map differs')
    log=(folder/'gpu.log').read_text(errors='replace')
    summary_pattern=r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;'
    matches=list(re.finditer(summary_pattern,log))
    groups=[{'result':m[1],'passed':int(m[2]),'failed':int(m[3]),'ignored':int(m[4]),
             'measured':int(m[5]),'filtered_out':int(m[6])} for m in matches]
    names=[{'name':name,'result':result} for name,result in
           re.findall(r'^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)',log,re.M)]
    need(len(groups)==2 and observation['tests']==groups and observation['test_cases']==names
         and all(group['result']=='ok' and group['passed']>0 and group['failed']==0
                 and group['ignored']==0 for group in groups)
         and sum(group['passed'] for group in groups)==observation['executed_passed']==len(names)
         and all(case['result']=='ok' for case in names)
         and observation['printed_ignored']==sum(group['ignored'] for group in groups)
         and observation['printed_filtered_out']==sum(group['filtered_out'] for group in groups),
         'GPU executed groups/cases differ')
    need(all(any(case['name'].endswith(required) and case['result']=='ok' for case in names)
             for required in GPU_REQUIRED),'required rounded-scope GPU cases are missing')
    adapters=sorted({line.strip() for line in log.splitlines() if 'AdapterInfo' in line})
    integration=log[:matches[0].end()] if matches else ''
    need(adapters and adapters==observation['adapters']
         and all('backend: Metal' in line for line in adapters)
         and any('AdapterInfo' in line and 'backend: Metal' in line for line in integration.splitlines()),
         'raw GPU log does not prove a Metal adapter')
    need((folder/'gpu-offscreen.png').is_file() and not (folder/'gpu-offscreen.png').is_symlink(),
         'offscreen GPU capture is missing')
    need(observation['status']=='PASS' and observation['exit_code']==0
         and observation['window_samples']>0 and not observation['visible_owned_windows']
         and not observation['remaining_observed_processes'] and not observation['problems'],
         'GPU window/process guard differs')
    return {'executed_passed':observation['executed_passed'],
            'adapters':adapters,'window_samples':observation['window_samples']}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for k in ('source','pin','manifest','build','browser','browser-runner','native','direct','direct-build','gpu','out'):p.add_argument('--'+k,type=Path,required=True)
    a=p.parse_args();source=a.source.resolve(strict=True);out=a.out.resolve();need(source.is_relative_to(ROOT) and out.is_relative_to(ROOT/'receipts') and not out.exists(),'unsafe source or output')
    pin=read(a.pin);ident=(pin['candidate'],pin['tree'],pin['parent'],pin['manifest_sha256']);need(all(re.fullmatch('[0-9a-f]{40}',s) for s in ident[:3]) and re.fullmatch('[0-9a-f]{64}',ident[3]) and pin['source_files']==798 and pin['material_steps']==453 and pin['standard_main_commit']==ident[2] and pin['runtime']=='NOT_RUN' and pin['changed_paths'] and ident[:3]==('1d9611914e5316f65ec0e66b19532b784dcaa38d','0bb17d43568a3974438fdee6d0e24624962ab17a','1db887ccc747c57a1982aaf15f9886c44f71d144'),'invalid actual preparation receipt')
    need(git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(ident[:3]) and not git(source,'status','--porcelain','--untracked-files=all'),'source checkout differs');need(sha(a.manifest)==ident[3],'source manifest differs');rows={}
    for line in a.manifest.read_text().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'invalid source manifest');q=PurePosixPath(m[2]);need(not q.is_absolute() and '..' not in q.parts and '\\' not in m[2] and m[2] not in rows,'unsafe source row');f=source.joinpath(*q.parts);need(f.resolve(strict=True).is_relative_to(source) and f.is_file() and not f.is_symlink() and sha(f)==m[1],'source differs: '+m[2]);rows[m[2]]=m[1]
    need(len(rows)==798 and sorted(rows)==sorted(git(source,'ls-files').splitlines()),'source inventory differs')
    reg=lambda s:re.findall(r'"(M[0-9]+)"',s.split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0]);steps=reg((source/'e2e/src/material.rs').read_text());prior=reg(git(source,'show',ident[2]+':e2e/src/material.rs'));need(len(prior)==len(set(prior))==447 and steps==prior+SUFFIX and len(set(steps))==453,'registry differs from parent plus Bottom Sheets')
    check=(a.build/'check.log').read_text();tests=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',check);need(tests and 'provenance:' in check and all(x=='ok' and f=='0' for x,_,f,_ in tests),'stock checks differ');need((a.build/'build-pins/BUILD-COMPLETE').read_text().splitlines()==[ident[1],ident[3]],'stock build pins differ')
    build=read(a.build/'build.json');need(build['status']=='PASS' and build['mode']=='stock' and tuple(build[k] for k in ('candidate','tree','parent','manifest_sha256'))==ident and build['source_files']==798 and build['material_steps']==453,'stock build identity differs')
    need((a.build/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(a.build/'source-after.sha256').read_bytes(),'stock source checks differ')
    w=read(a.browser/'headless-window-observation.json');i=w['inputs'];need((i['source_commit'],i['source_tree'],i['source_parent'],i['source_manifest_sha256'],i['source_files'])==(*ident,798),'browser source differs')
    need(read(a.browser/'inputs-after.json')==i and i['build_complete_sha256']==sha(a.build/'build-pins/BUILD-COMPLETE') and i['native_manifest_sha256']==sha(a.build/'build-pins/native.sha256') and i['stock_manifest_sha256']==sha(a.build/'build-pins/stock.sha256'),'browser build pins differ')
    need(w['status']=='PASS' and w['case_pass'] and not w['problems'] and w['actual_steps']==steps and w['actual_step_count']==453 and w['checks']>0 and not w['visible_owned_windows'] and not w['remaining_observed_processes'] and w['window_samples']>0 and w['chrome_primary_samples']>0 and len(w['guard_events'])==1 and w['guard_events'][0]['allowed'],'browser guard differs')
    runner=read(a.browser_runner/'pins.json');need(runner['mode']=='bottom-sheets-desktop-r2-actual' and (runner['candidate'],runner['tree'],runner['parent'],runner['source_manifest_sha256'])==ident  and runner['material_steps']==steps and runner['parent_material_steps']==prior,'browser runner pins differ');need(set(runner['files'])=={'observer.py','run_browser.py','runtime_common.py','source.sha256'} and all(sha(a.browser_runner/k)==v for k,v in runner['files'].items()) and runner['files']['source.sha256']==ident[3],'browser runner bytes differ')
    browser_bytes=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'browser/readback.py'),str(a.browser/'artifacts')]);browser_reader=json.loads(browser_bytes);need(browser_reader['status']=='PASS','independent Browser reader failed')
    desktop_bytes=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'browser/readback-desktop.py'),str(a.browser/'artifacts')]);desktop_reader=json.loads(desktop_bytes);need(desktop_reader['status']=='PASS','independent desktop Browser reader failed')
    sums(a.native);native=read(a.native/'report.json');np=native['pins'];need((np['commit'],np['tree'],np['parent'],np['source_manifest_sha256'],np['source_files'])==(*ident,798),'native source differs');bins=dict(line.split() for line in (a.build/'build-pins/native.sha256').read_text().splitlines());need(bins.get(np['gallery_sha256'])=='surface-material-gallery' and bins.get(np['cli_sha256'])=='surface-devtools','native binary pins differ')
    cases=native['cases'];expected_profiles={'wide-light-detached-standard','wide-dark-rtl-detached-modal','compact-dark-rtl-attached-modal'};need(len(cases)==3 and {c['profile'] for c in cases}==expected_profiles,'native profiles differ')
    from PIL import Image
    for c in cases:
        folder=a.native/c['profile'];need(c['window_samples'] and not any(c['window_samples']) and not c['window_errors'] and c['closed_focus']=='bottom-sheet-demo-open' and c['anchors_mode'] and set(c['captures'])=={'partial','expanded','closed'},'native guard/focus differs')
        need(c['partial_panel']['name'] and c['partial_handle']['name'] and c['partial_close']['name'] and c['opener']['name'] and c['expanded_panel']['bounds']['height']>c['partial_panel']['bounds']['height'],'native semantics or bounds differ')
        for shot in c['captures'].values():
            paths=shot['transport_pngs'];need(set(paths)=={'Page.screenshot','CLI','MCP'} and all(v['sha256']==shot['sha256'] and sha(folder/v['name'])==shot['sha256'] for v in paths.values()),'native screenshot transport differs')
        detached=c['profile']!='compact-dark-rtl-attached-modal'; gap=16 if detached else 0
        need(c['desktop_detached'] is detached and c['expected_bottom_gap']==gap,'native placement differs')
        for key,panel_key in [('partial_layer_bounds','partial_panel'),('expanded_layer_bounds','expanded_panel')]:
            layer=c[key]; panel=c[panel_key]['bounds']
            need(abs(layer['y']+layer['height']-panel['y']-panel['height']-gap)<1,'native bottom gap differs')
            if c['presentation']=='modal':
                need(abs(layer['x'])<1 and abs(layer['y'])<1 and abs(layer['width']-c['viewport'][0])<1 and abs(layer['height']-c['viewport'][1])<1,'modal backdrop bounds differ')
        need(len(c['gap_pixel_probes'])==2,'gap probes missing')
        for probe in c['gap_pixel_probes']:
            x,y=probe['point']
            for scene in ('partial','expanded','closed'):
                with Image.open(folder/c['captures'][scene]['name']) as image:
                    need(list(image.convert('RGBA').getpixel((x,y)))==probe[scene],'saved gap pixel differs')
            if detached:
                for scene in ('partial','expanded'):
                    pixel=probe[scene]; closed=probe['closed']
                    if c['presentation']=='modal': need(all(pixel[i]<=closed[i] for i in range(3)) and sum(pixel[:3])<sum(closed[:3]),'modal gap is not dimmed')
                    else: need(pixel==closed,'standard gap differs from closed')
        with Image.open(folder/c['captures']['partial']['name']) as image:
            need(list(image.size)==c['viewport'],'native PNG dimensions differ');x,y=c['partial_paint_probe']['point'];need(list(image.convert('RGBA').getpixel((x,y)))==c['partial_paint_probe']['rgba'],'native saved pixel differs')
    dp=read(a.direct_build/'pins.json');need((dp['commit'],dp['tree'],dp['parent'],dp['manifest_sha256'])==ident,'direct source pins differ');need(sha(a.direct_build/'source.sha256')==ident[3] and sha(a.direct_build/'src/main.rs')==dp['fixture_source_sha256'],'direct source or fixture differs')
    reference=a.direct_build/'emphasized-reference.json';guard=a.direct.with_name(a.direct.name+'-guard.json');g=read(guard);binary_sha=(a.direct_build/'binary.sha256').read_text().split()[0];need(g['binary_sha256']==binary_sha and g['reference_sha256']==sha(reference)==dp['reference_sha256'] and g['status']==0 and g['samples'] and not any(g['samples']) and not g['errors'],'direct guard differs')
    direct_bytes=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'verify-direct-motion.py'),'--out',str(a.direct),'--guard',str(guard),'--binary-sha256',binary_sha]);direct_reader=json.loads(direct_bytes);need(direct_reader==read(a.direct.with_name(a.direct.name+'-independent.json')),'saved direct readback differs');dr=read(a.direct/'report.json');need(direct_reader['status']=='PASS' and len(dr['frames'])==15 and 'backend: Metal' in dr['adapter'],'direct reader differs')
    need(not a.gpu.is_symlink(),'GPU receipt path is a symlink')
    gpu=a.gpu.resolve(strict=True);need(gpu.is_relative_to(ROOT/'receipts') and gpu!=ROOT/'receipts','unsafe GPU receipt directory');gpu_result=verify_gpu(gpu,pin,a.pin,ident,source)
    out.mkdir(mode=0o700,parents=True)
    artifacts=a.browser/'artifacts';selected=[f for f in artifacts.iterdir() if f.is_file() and ((f.name.startswith('browser-material-bottom-sheet') and f.suffix=='.json') or (f.name.startswith('material-bottom-sheet-') and f.suffix=='.png'))];need(any(x.suffix=='.png' for x in selected) and len([x for x in selected if x.suffix=='.json'])>=2,'browser artifacts missing')
    for f in selected:copy(f,out/'browser/artifacts'/f.name)
    for name in ('invocation.json','runner.log','headless-window-observation.json','inputs-after.json'):copy(a.browser/name,out/'browser'/name)
    (out/'browser/independent.json').write_bytes(browser_bytes)
    (out/'browser/desktop-independent.json').write_bytes(desktop_bytes)
    for f in a.browser_runner.iterdir():
        if f.is_file() and not f.is_symlink() and f.name not in {'candidate-receipt.json','pins.json'}:
            copy(f,out/'verification/browser-runner'/f.name)
    (out/'verification/browser-runner/pins.json').write_text(json.dumps(runner,indent=2)+'\n')
    copy(a.native/'report.json',out/'native/report.json');copy(a.native/'SHA256SUMS',out/'native/raw-SHA256SUMS')
    for c in cases:
        for shot in c['captures'].values():
            for v in shot['transport_pngs'].values():copy(a.native/c['profile']/v['name'],out/'native'/c['profile']/v['name'])
    for f in a.direct.iterdir():
        if f.is_file() and (f.suffix=='.png' or f.name=='report.json'):copy(f,out/'direct'/f.name)
    copy(guard,out/'direct/guard.json');copy(a.direct.with_name(a.direct.name+'-guard.log'),out/'direct/guard.log');copy(a.direct.with_name(a.direct.name+'-independent.json'),out/'direct/original-independent.json');(out/'direct/independent.json').write_bytes(direct_bytes)
    for f in a.direct_build.rglob('*'):
        if f.is_file() and not f.is_symlink():copy(f,out/'direct-build'/f.relative_to(a.direct_build))
    for f in gpu.rglob('*'):
        if f.is_file():copy(f,out/'gpu'/f.relative_to(gpu))
    copy(ROOT/'trace-tools/run-surface-gpu.py',out/'verification/gpu/run-surface-gpu.py')
    copy(ROOT/'trace-tools/extended-fab/browser/tools/observer.py',out/'verification/gpu/observer.py')
    for name in ('check.log','native-build.log','web-build.log','commands.jsonl','build.json','source-before.sha256','source-after.sha256','build-pins/BUILD-COMPLETE','build-pins/native.sha256','build-pins/stock.sha256'):copy(a.build/name,out/'build'/name)
    public_preparation={key:pin[key] for key in ('candidate','tree','parent','manifest_sha256','source_files','material_steps','runtime','branch')}
    (out/'build/preparation.json').write_text(json.dumps(public_preparation,indent=2)+'\n')
    copy(a.manifest,out/'build/source.sha256')
    for name in ('build-desktop-stock.py','run-desktop-direct.sh','run-native-desktop.py','direct-motion.rs','guard-direct-motion.py','verify-direct-motion.py','stage-desktop-local.py','browser/readback.py','browser/readback-desktop.py','browser/prepare-desktop-runner.py','browser/emphasized-reference.json'):copy(KIT/name,out/'verification'/name)
    for f in (ROOT/'carousel-audit/matrix/tools').glob('*.py'):copy(f,out/'verification/carousel-matrix-tools'/f.name)
    copy(ROOT/'carousel-audit/matrix/matrix.py',out/'verification/carousel-matrix.py');copy(ROOT/'standard-fab-audit/direct-legacy/window_check.py',out/'verification/window_check.py')
    gpu_replay=gpu.with_name(gpu.name+'-replay')
    gpu_command=shlex.join([sys.executable,'-B',str(ROOT/'trace-tools/run-surface-gpu.py'),
        '--source',str(source),'--pin',str(a.pin.resolve()),'--manifest',str(a.manifest.resolve()),
        '--out',str(gpu_replay),'--target',str(Path('/tmp/cargo-target',f'surface-{source.name}').resolve())])
    (out/'README.md').write_text(f"""# Bottom Sheets local evidence

The preparation receipt and `build/source.sha256` pin the tested source.
`verification/build-desktop-stock.py` records the stock build and native/browser commands.
`verification/run-desktop-direct.sh` records the separate direct fixture commands.
These command scripts contain controller paths and need a fresh pinned checkout
and output paths before execution. Source-only hashes do not prove build provenance.

Replay saved pixel readers with Python and Pillow:

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readback.py browser/artifacts
python3 -B verification/verify-direct-motion.py --out direct --guard direct/guard.json --binary-sha256 BINARY_SHA256
```

Replay the sealed two-group offscreen Metal run with the exact source pins.
The command writes a fresh sibling receipt folder.
`gpu/` retains its raw log, capture, source pin, and inner checksum list.
`verification/gpu/` retains the shared runner and its window observer.

```sh
{gpu_command}
```

Use the binary SHA-256 recorded in `direct/guard.json`. Browser and direct
readers check saved pixels; they do not independently deliver input. The stock
native host uses reduced motion. The timed direct Metal capture is a separate
runtime path. Physical touch and spoken screen-reader output did not run.
""")
    result={'source':ident[0],'tree':ident[1],'parent':ident[2],'source_manifest_sha256':ident[3],'source_files':798,'rust':{'passed':sum(int(n) for _,n,_,_ in tests),'ignored':sum(int(n) for _,_,_,n in tests)},'browser':{'material_steps':453,'checks':w['checks'],'reader':browser_reader,'desktop_reader':desktop_reader},'native':{'profiles':sorted(expected_profiles),'transport_parity':True},'direct_metal':{'frames':15,'adapter':dr['adapter'],'reader':direct_reader},'gpu':gpu_result,'limits':['stock native run requests Reduce Motion; timed motion uses a separate direct Metal fixture','native single-pixel probes are not independent token-color proof','physical touch and spoken screen-reader output did not run']}
    (out/'receipts.json').write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n')
    def private_values(obj):
        if isinstance(obj,dict): return [s for k,v in obj.items() for s in private_values(k)+private_values(v)]
        if isinstance(obj,list): return [s for v in obj for s in private_values(v)]
        return [str(obj).encode()] if isinstance(obj,(str,int)) and len(str(obj))>=10 else []
    forbidden=private_values(pin.get('stitch_screens',{}));need(len(pin.get('stitch_screens',{}))>=3 and forbidden,'three private board identifiers required for leak check')
    for file in out.rglob('*'):
        if file.is_file():
            data=file.read_bytes();need(not any(secret in data for secret in forbidden),'private board metadata in public file: '+str(file.relative_to(out)))
    (out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out).as_posix()}\n' for f in sorted(out.rglob('*')) if f.is_file() and f!=out/'SHA256SUMS'));print(json.dumps({'status':'PASS','archive_sha256':sha(out/'SHA256SUMS')}))
if __name__=='__main__':main()

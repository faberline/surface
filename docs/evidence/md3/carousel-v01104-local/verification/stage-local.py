#!/usr/bin/env python3
"""Stage exact-source Carousel runtime receipts; no product or Git writes."""
import argparse, hashlib, json, re, shutil, subprocess, sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]; KIT=ROOT/'carousel-audit'
PINS=('a92bb9b57362035ea47f9a21fe9c129b3ae70040','a05f69125f89198a8eeae8d0ae96e2b9ee9ab744','b80c9a1b893b55edec72f19a9f443e9344191198','0c989430a68595c051d46436c45238bfdb1db47c682e996f935108cd199b2f23')
R2KIT=ROOT/'carousel-r2-audit'
def read(p): return json.loads(Path(p).read_text())
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def git(p,*args): return subprocess.check_output(['git','--no-optional-locks','-C',str(p),*args],text=True).strip()
def copy(src,dst):
 src=Path(src); dst=Path(dst); assert src.is_file() and not src.is_symlink(),src; dst.parent.mkdir(parents=True,exist_ok=True); shutil.copyfile(src,dst)
def sums(folder):
 folder=Path(folder).resolve(); rows=(folder/'SHA256SUMS').read_text().splitlines(); assert rows
 for line in rows:
  h,name=line.split('  ',1); p=folder/name; assert p.resolve(strict=True).is_relative_to(folder) and p.is_file() and not p.is_symlink() and sha(p)==h,name


def reproduction(out, browser_runner):
 verification=out/'verification'
 for name in ('run-actual.sh','run-gpu.py','stage-local.py','browser/pin.py'):
  copy(R2KIT/name,verification/name)
 copy(KIT/'matrix/matrix.py',verification/'matrix/matrix.py')
 for f in sorted(browser_runner.iterdir()):
  if f.is_file() and not f.is_symlink(): copy(f,verification/'browser/r2-runner'/f.name)
 for name in ('matrix/tools','browser/readers'):
  for f in sorted((KIT/name).iterdir()):
   if f.is_file() and not f.is_symlink():
    copy(f,verification/name/f.name)
 for name in ('prepare.py','verify.py','guard.py','window_check.py','gallery_transport.py','Cargo.toml.in','src/main.rs'):
  copy(KIT/'direct-horizontal'/name,verification/'direct-horizontal'/name)
 copy(ROOT/'trace-tools/extended-fab/browser/tools/observer.py',verification/'observer.py')
 (out/'README.md').write_text("""# Material 3 Carousel local evidence

The source, tree, parent and complete source hash list are in the build
receipts. Build that source with the repository Rust instructions.

```sh
CARGO_BUILD_JOBS=2 cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress
```

The native matrix uses one headless Gallery at a time. Each layout keeps
two scenes with Page.screenshot, CLI and MCP PNGs. The Browser invocation
and the original guard records show the exact executable and input hashes.
The direct Metal fixture runs both Full Screen axes and saves the offscreen
frames. The optional GPU report records its exact command and case counts.

The saved scripts refer to the controller's local source and build paths.
Set paths to the frozen checkout, tools and a fresh output before replay.
`verification/run-actual.sh` is the original kit reference and has earlier source paths.
Use the recorded R2 invocation and fresh source and build pins for replay.
The direct source, prepared lockfile and fixture guard are also included.

```sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readers/readback.py browser/artifacts
python3 -B verification/direct-horizontal/verify.py --out direct --guard direct/carousel-v01104-r2-actual-direct-guard.json
```

The browser reader requires Pillow. Physical touch hardware and live
screen-reader speech did not run.
""")

def main():
 p=argparse.ArgumentParser()
 for name in ('source','pin','manifest','build','browser','native','direct','direct-build','browser-runner','out'): p.add_argument('--'+name,required=True,type=Path)
 p.add_argument('--gpu',type=Path); a=p.parse_args(); out=a.out.resolve(); assert out.is_relative_to(ROOT/'receipts') and not out.exists()
 assert a.pin.resolve()==(ROOT/'receipts/carousel-v01104-r2-actual-preparation.json').resolve() and a.manifest.resolve()==(ROOT/'receipts/carousel-v01104-r2-actual-source.sha256').resolve()
 pin=read(a.pin); assert (pin['candidate'],pin['tree'],pin['parent'],pin['manifest_sha256'])==PINS and pin['source_files']==789 and pin['material_steps']==443
 assert git(a.source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(PINS[:3]) and not git(a.source,'status','--porcelain','--untracked-files=all')
 assert sha(a.manifest)==PINS[3]; rows=a.manifest.read_text().splitlines(); assert len(rows)==789
 names=[]
 for row in rows:
  h,name=row.split('  ',1); q=a.source/name; assert q.resolve(strict=True).is_relative_to(a.source.resolve()) and not q.is_symlink() and sha(q)==h; names.append(name)
 assert sorted(names)==sorted(git(a.source,'ls-files').splitlines()) and len(set(names))==789
 raw=(a.source/'e2e/src/material.rs').read_text().split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0]; steps=re.findall(r'"(M[0-9]+)"',raw); parent_raw=git(a.source,'show',PINS[2]+':e2e/src/material.rs').split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0]; inherited=re.findall(r'"(M[0-9]+)"',parent_raw); assert len(inherited)==len(set(inherited))==437 and steps==inherited+['M431','M432','M435','M436','M437','M438']
 check=(a.build/'check.log').read_text(); tests=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',check); assert tests and 'provenance:' in check and all(x=='ok' and f=='0' for x,_,f,_ in tests)
 assert (a.build/'build-pins/BUILD-COMPLETE').read_text().splitlines()==[PINS[1],PINS[3]]
 window=read(a.browser/'headless-window-observation.json'); inputs=window['inputs']; assert (inputs['source_commit'],inputs['source_tree'],inputs['source_parent'],inputs['source_manifest_sha256'],inputs['source_files'])==(*PINS,789)
 after=read(a.browser/'inputs-after.json'); assert after==inputs and inputs['build_complete_sha256']==sha(a.build/'build-pins/BUILD-COMPLETE') and inputs['native_manifest_sha256']==sha(a.build/'build-pins/native.sha256') and inputs['stock_manifest_sha256']==sha(a.build/'build-pins/stock.sha256')
 runner_pin=read(a.browser_runner/'candidate-receipt.json'); assert (runner_pin['candidate'],runner_pin['tree'],runner_pin['parent'],runner_pin['manifest_sha256'])==PINS
 runner_seal=read(a.browser_runner/'pins.json'); assert runner_seal['mode']=='r2-actual' and (runner_seal['candidate'],runner_seal['tree'],runner_seal['parent'],runner_seal['source_manifest_sha256'])==PINS and runner_seal['material_steps']==steps and runner_seal['receipt_sha256']==sha(a.pin)
 assert set(runner_seal['files'])=={'candidate-receipt.json','observer.py','run_browser.py','runtime_common.py','source.sha256'} and all(sha(a.browser_runner/name)==value for name,value in runner_seal['files'].items()) and runner_seal['files']['source.sha256']==PINS[3]
 assert window['status']=='PASS' and window['case_pass'] and not window['problems'] and window['actual_step_count']==443 and window['actual_steps']==steps and not window['visible_owned_windows'] and not window['remaining_observed_processes'] and window['window_samples']>0 and window['chrome_primary_samples']>0 and len(window['guard_events'])==1 and window['guard_events'][0]['allowed']
 native=read(a.native/'report.json'); n=native['pins']; assert (n['commit'],n['tree'],n['parent'],n['source_manifest_sha256'],n['source_files'])==(*PINS,789); sums(a.native)
 nativepins=dict(line.split() for line in (a.build/'build-pins/native.sha256').read_text().splitlines()); assert nativepins[n['gallery_sha256']]=='surface-material-gallery' and nativepins[n['cli_sha256']]=='surface-devtools'
 arrangements={'multi-browse','uncontained','mixed-aspect','hero-start','hero-center','full-screen-vertical'}; cases=native['cases']; assert {(c['profile'],c['arrangement']) for c in cases}=={(profile,arr) for profile in ('wide-light','compact-dark-rtl-200') for arr in arrangements} and len(cases)==12
 for case in cases:
  assert case['window_samples'] and not any(case['window_samples']); folder=a.native/(case['profile']+'-'+case['arrangement']); assert set(case['scenes'])=={'scene','artwork'}
  for scene in case['scenes'].values():
   paths=scene['transport_pngs']; assert set(paths)=={'Page.screenshot','CLI','MCP'} and {sha(folder/item['name']) for item in paths.values()}=={scene['sha256']} and all(item['sha256']==scene['sha256'] for item in paths.values())
 directpins=read(a.direct_build/'pins.json'); assert (directpins['commit'],directpins['tree'],directpins['parent'],directpins['source_manifest_sha256'],directpins['source_files'])==(*PINS,789)
 guard=a.direct.with_name(a.direct.name+'-guard.json'); g=read(guard); assert g['binary_sha256']==(a.direct_build/'binary.sha256').read_text().split()[0] and g['status']==0 and g['samples'] and not any(g['samples']) and not g['errors']
 replay=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'direct-horizontal/verify.py'),'--out',str(a.direct),'--guard',str(guard)]); d=json.loads(replay); assert d==read(a.direct.with_name(a.direct.name+'-independent.json')); assert d['status']=='PASS' and set(d['axes'])=={'horizontal','vertical'} and 'Metal' in d['adapter']
 gpu={'status':'NOT_RUN'}
 if a.gpu:
  sums(a.gpu); gpu=read(a.gpu/'observation.json'); assert (gpu['status'],gpu['source_commit'],gpu['source_tree'],gpu['source_manifest_sha256'])==('PASS',PINS[0],PINS[1],PINS[3]); assert gpu['tests'] and sum(x['passed'] for x in gpu['tests'])>0 and all(x['failed']==0 and x['ignored']==0 for x in gpu['tests']) and gpu['window_samples']>0 and not gpu['visible_owned_windows'] and not gpu['remaining_observed_processes']; gpu_log=(a.gpu/'gpu.log').read_text(); logged=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',gpu_log); assert logged and [(int(n),int(f),int(i)) for _,n,f,i in logged]==[(x['passed'],x['failed'],x['ignored']) for x in gpu['tests']] and all(x[0]=='ok' for x in logged) and list(a.gpu.glob('*.png'))
 out.mkdir(parents=True)
 art=a.browser/'artifacts'
 dest=out/'browser/artifacts'
 selected=sorted([*art.glob('browser-material-carousel*.json'),*art.glob('material-carousel-*.png')])
 assert len([x for x in selected if x.suffix=='.json'])>=4 and any(x.suffix=='.png' for x in selected)
 # The artwork reader samples the inherited Tabs contrast captures to verify palette restoration.
 palette_paths=[art/'material-tabs-increased-contrast.json']
 palette_paths.extend(art/f'material-tabs-contrast-{mode}-{profile}.png'
                      for mode in ('normal','increased') for profile in ('wide-light','compact-dark-rtl-200'))
 assert all(path.is_file() for path in palette_paths)
 selected.extend(palette_paths)
 for f in selected: copy(f,dest/f.name)
 for name in ('invocation.json','runner.log','headless-window-observation.json','inputs-after.json'): copy(a.browser/name,out/'browser'/name)
 independent=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'browser/readers/readback.py'),str(dest)]); browser_read= json.loads(independent); assert browser_read['status']=='PASS'; (out/'browser/independent.json').write_bytes(independent)
 for case in cases:
  folder=a.native/(case['profile']+'-'+case['arrangement']); target=out/'native'/folder.name
  for scene in case['scenes'].values():
   for image in scene['transport_pngs'].values():
    copy(folder/image['name'],target/image['name'])
 copy(a.native/'report.json',out/'native/report.json'); copy(a.native/'SHA256SUMS',out/'native/raw-SHA256SUMS')
 for f in a.direct.iterdir():
  if f.is_file() and (f.suffix=='.png' or f.name=='report.json'): copy(f,out/'direct'/f.name)
 for f in (guard,a.direct.with_name(a.direct.name+'-independent.json'),a.direct.with_name(a.direct.name+'-source-after.log')): copy(f,out/'direct'/f.name)
 (out/'direct/replay.json').write_bytes(replay)
 for f in a.direct_build.rglob('*'):
  if f.is_file() and not f.is_symlink(): copy(f,out/'direct-build'/f.relative_to(a.direct_build))
 for name in ('check.log','native-build.log','web-build.log','source-before.log','source-after.log','build-pins/BUILD-COMPLETE','build-pins/native.sha256','build-pins/stock.sha256'): copy(a.build/name,out/'build'/name)
 copy(a.manifest,out/'build/source.sha256'); copy(a.pin,out/'build/preparation.json')
 if a.gpu:
  for f in a.gpu.iterdir():
   if f.is_file() and (f.name in ('observation.json','gpu.log','SHA256SUMS') or f.suffix=='.png'): copy(f,out/'gpu'/f.name)
 reproduction(out, a.browser_runner.resolve(strict=True))
 result={'source':PINS[0],'tree':PINS[1],'parent':PINS[2],'source_manifest_sha256':PINS[3],'rust':{'passed':sum(int(n) for _,n,_,_ in tests),'ignored':sum(int(n) for _,_,_,n in tests)},'browser':{'material_steps':443,'checks':window['checks'],'reader':browser_read},'native':{'cases':12,'shots_per_case':2,'transport_parity':True},'direct_metal':d,'gpu':gpu}
 (out/'receipts.json').write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n'); (out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out)}\n' for f in sorted(out.rglob('*')) if f.is_file() and f.name!='SHA256SUMS')); print(json.dumps({'status':'PASS','sha256':sha(out/'SHA256SUMS'),'gpu':gpu['status']}))
if __name__=='__main__': main()

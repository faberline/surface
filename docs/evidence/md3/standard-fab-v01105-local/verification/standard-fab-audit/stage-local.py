#!/usr/bin/env python3
"""Stage future exact-source Standard FAB evidence; no build or app launch."""
import argparse, hashlib, json, re, shutil, subprocess, sys
from pathlib import Path, PurePosixPath
ROOT=Path(__file__).resolve().parents[1]; KIT=ROOT/'standard-fab-audit'
SUFFIX=['M433','M434','M454','M455']
def need(v,m):
    if not v: raise ValueError(m)
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def read(p): return json.loads(Path(p).read_text())
def git(source,*args): return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def copy(a,b):
    a=Path(a);b=Path(b);need(a.is_file() and not a.is_symlink(),'missing/unsafe input '+str(a));b.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(a,b)
def sums(root):
    root=Path(root).resolve(strict=True); lines=(root/'SHA256SUMS').read_text().splitlines();need(lines,'empty checksums'); names=[]
    for line in lines:
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'invalid checksum');q=PurePosixPath(m[2]);need(not q.is_absolute() and '..' not in q.parts and '\\' not in m[2] and m[2] not in names,'unsafe checksum path'); names.append(m[2]);f=root.joinpath(*q.parts);need(f.resolve(strict=True).is_relative_to(root) and f.is_file() and not f.is_symlink() and sha(f)==m[1],'checksum differs: '+m[2])
    need(set(names)=={x.relative_to(root).as_posix() for x in root.rglob('*') if x.is_file() and x!=root/'SHA256SUMS'},'checksum inventory differs')


def verify_transport(folder, shot):
    transports = shot['transport_pngs']
    need(set(transports) == {'Page.screenshot', 'CLI', 'MCP'}, 'screenshot transports differ')
    for capture in transports.values():
        need(capture['sha256'] == shot['sha256'] == sha(folder / capture['name']),
             'transport bytes differ: ' + capture['name'])


def verify_browser_runner(runner, pin, pin_path, expected, steps):
    receipt = read(runner / 'pins.json')
    reported = (receipt['candidate'], receipt['tree'], receipt['parent'],
                receipt['source_manifest_sha256'])
    need(receipt['mode'] == 'standard-fab-actual' and reported == expected
         and receipt['receipt_sha256'] == sha(pin_path)
         and receipt['source_files'] == pin['source_files'] and receipt['material_steps'] == steps,
         'Browser runner identity differs')
    files = receipt['files']
    need(set(files) == {'observer.py', 'run_browser.py', 'runtime_common.py',
                        'candidate-receipt.json', 'source.sha256'}, 'Browser runner files differ')
    need(all(sha(runner / name) == digest for name, digest in files.items()),
         'Browser runner bytes differ')
    need(files['candidate-receipt.json'] == sha(pin_path)
         and files['source.sha256'] == expected[3], 'Browser runner source records differ')


def verify_gpu(folder, pin, pin_path, expected):
    sums(folder)
    observation = read(folder / 'observation.json')
    receipt = read(folder / 'source-pin.json')
    reported = tuple(observation[key] for key in (
        'source_commit', 'source_tree', 'source_parent', 'source_manifest_sha256'))
    need(reported == expected and observation['source_files'] == pin['source_files'],
         'GPU source identity differs')
    identity = receipt['identity']
    need(tuple(identity[key] for key in ('candidate', 'tree', 'parent', 'manifest_sha256')) == expected
         and receipt['preparation_receipt_sha256'] == sha(pin_path)
         and receipt['source_manifest_sha256'] == expected[3], 'GPU source pin differs')
    need(observation['status'] == 'PASS' and observation['exit_code'] == 0
         and observation['window_samples'] > 0 and not observation['visible_owned_windows']
         and not observation['remaining_observed_processes'] and not observation['problems'],
         'GPU guard differs')
    groups = observation['tests']
    cases = observation['test_cases']
    executed = sum(group['passed'] for group in groups)
    need(len(groups) == 2 and all(group['result'] == 'ok' and group['passed'] > 0
                               and group['failed'] == group['ignored'] == 0 for group in groups)
         and observation['executed_passed'] == executed == len(cases)
         and all(case['result'] == 'ok' for case in cases), 'GPU executed cases differ')
    adapters = observation['adapters']
    need(adapters and all('backend: Metal' in adapter for adapter in adapters), 'GPU adapter differs')
    return {'executed_passed': executed, 'adapters': adapters,
            'window_samples': observation['window_samples']}


def verify_direct(build, raw, expected):
    pins = read(build / 'pins.json')
    identity = tuple(pins[key] for key in ('commit', 'tree', 'parent', 'source_manifest_sha256'))
    need(identity == expected and pins['source_files'] == 793, 'direct source pins differ')
    want = {
        'Cargo.toml': pins['cargo_toml_sha256'],
        'Cargo.lock': pins['cargo_lock_sha256'],
        'seed.Cargo.lock': pins['seed_lock_sha256'],
        'src/main.rs': pins['fixture_main_sha256'],
        'pins.json': sha(build / 'pins.json'),
    }
    lines = (build / 'locks.sha256').read_text().splitlines()
    records = {name: value for value, name in (line.split('  ', 1) for line in lines)}
    need(len(lines) == len(want) and records == want
         and all(sha(build / name) == value for name, value in want.items()), 'fixture seal differs')
    need(sha(build / 'source.sha256') == expected[3]
         and pins['normalized_dependencies_match_workspace'] is True, 'fixture source or lock differs')
    guard = raw.with_name(raw.name + '-guard.json')
    observation = read(guard)
    binary_sha = (build / 'binary.sha256').read_text().split()[0]
    need(observation['binary_sha256'] == binary_sha and observation['status'] == 0
         and observation['samples'] and not any(observation['samples'])
         and not observation['errors'], 'direct guard differs')
    output = subprocess.check_output([
        sys.executable, '-E', '-B', str(KIT / 'direct-legacy/verify.py'),
        '--out', str(raw), '--guard', str(guard),
    ])
    report = json.loads(output)
    need(report == read(raw.with_name(raw.name + '-independent.json'))
         and report['status'] == 'PASS' and len(report['cases']) == 48
         and 'backend: Metal' in report['adapter'], 'direct reader differs')
    return guard, output, report


def main():
    p=argparse.ArgumentParser(description=__doc__)
    for k in ('source','pin','manifest','build','browser','native','direct','direct-build','gpu','out'):p.add_argument('--'+k,required=True,type=Path)
    a=p.parse_args();source=a.source.resolve(strict=True);out=a.out.resolve();need(source==ROOT/'standard-fab-v01105-actual' and out.is_relative_to(ROOT/'receipts') and not out.exists(),'expected the isolated actual checkout and a fresh receipt directory')
    need(a.pin.resolve()==ROOT/'receipts/standard-fab-v01105-actual-preparation.json'
         and a.manifest.resolve()==ROOT/'receipts/standard-fab-v01105-actual-source.sha256',
         'expected exact actual source pins')
    pin=read(a.pin); expected=(pin['candidate'],pin['tree'],pin['parent'],pin['manifest_sha256']);need(all(re.fullmatch('[0-9a-f]{40}',x) for x in expected[:3]) and re.fullmatch('[0-9a-f]{64}',expected[3]) and pin['source_files']==793 and pin['material_steps']==447,'preparation pins differ')
    need(git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(expected[:3]) and not git(source,'status','--porcelain','--untracked-files=all'),'source checkout differs')
    need(sha(a.manifest)==expected[3],'manifest pin differs'); rows={}
    for line in a.manifest.read_text().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(m is not None,'invalid source row');q=PurePosixPath(m[2]);need(not q.is_absolute() and '..' not in q.parts and m[2] not in rows,'unsafe source row');f=source.joinpath(*q.parts);need(f.resolve(strict=True).is_relative_to(source) and f.is_file() and not f.is_symlink() and sha(f)==m[1],'source differs: '+m[2]);rows[m[2]]=m[1]
    need(len(rows)==793 and sorted(rows)==sorted(git(source,'ls-files').splitlines()),'source inventory differs')
    reg=lambda text:re.findall(r'"(M[0-9]+)"',text.split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0]);steps=reg((source/'e2e/src/material.rs').read_text()); parent=reg(git(source,'show',expected[2]+':e2e/src/material.rs'));need(len(parent)==len(set(parent))==443 and steps==parent+SUFFIX,'registry differs from exact parent')
    log=(a.build/'check.log').read_text(); tests=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log);need(tests and 'provenance:' in log and all(s=='ok' and f=='0' for s,_,f,_ in tests),'stock check evidence differs')
    need((a.build/'build-pins/BUILD-COMPLETE').read_text().splitlines()==[expected[1],expected[3]],'stock build pins differ')
    w=read(a.browser/'headless-window-observation.json');i=w['inputs'];need((i['source_commit'],i['source_tree'],i['source_parent'],i['source_manifest_sha256'],i['source_files'])==(*expected,793),'browser source differs')
    need(read(a.browser/'inputs-after.json')==i and i['build_complete_sha256']==sha(a.build/'build-pins/BUILD-COMPLETE') and i['native_manifest_sha256']==sha(a.build/'build-pins/native.sha256') and i['stock_manifest_sha256']==sha(a.build/'build-pins/stock.sha256'),'browser build/after differs')
    need(w['status']=='PASS' and w['case_pass'] and not w['problems'] and w['actual_steps']==steps and w['actual_step_count']==447 and not w['visible_owned_windows'] and not w['remaining_observed_processes'] and w['window_samples']>0 and w['chrome_primary_samples']>0 and len(w['guard_events'])==1 and w['guard_events'][0]['allowed'],'browser guard differs')
    runner = KIT / 'browser/runner-actual-01'
    verify_browser_runner(runner, pin, a.pin, expected, steps)
    sums(a.native);n=read(a.native/'report.json');np=n['pins'];need((np['source_commit'],np['source_tree'],np['source_parent'],np['source_manifest_sha256'],np['source_files'])==(*expected,793),'native pins differ')
    bins=dict(line.split() for line in (a.build/'build-pins/native.sha256').read_text().splitlines());need(bins.get(np['gallery_sha256'])=='surface-material-gallery' and bins.get(np['cli_sha256'])=='surface-devtools','native binaries differ')
    need({x['theme'] for x in n['profiles']}=={'light','dark'} and len(n['profiles'])==2,'native profiles differ')
    for profile in n['profiles']:
        records=profile['records'];need(len(records)==36 and {(x['palette'],x['size'],x['lowered']) for x in records}=={(palette,size,low) for palette in ('tonal-primary','tonal-secondary','tonal-tertiary','primary','secondary','tertiary') for size in ('regular','medium','large') for low in (False,True)},'native matrix differs')
        need(profile['window_samples'] and not any(profile['window_samples']) and profile['expressive_enter_status']=='已新增 1 則筆記' and profile['legacy']['disabled_activation']=='rejected','native guards/actions differ')
        folder = a.native / profile['theme']
        for record in records:
            verify_transport(folder, record['shot'])
        legacy = profile['legacy']
        need(legacy['fixed_regular_primary_enabled_disabled'], 'fixed legacy scene differs')
        verify_transport(folder, legacy['focused_capture'])
    guard, direct, d = verify_direct(a.direct_build, a.direct, expected)
    browser=subprocess.check_output([sys.executable,'-E','-B',str(KIT/'browser/readback.py'),str(a.browser/'artifacts')]);b=json.loads(browser);need(b['status']=='PASS' and b['browser'].startswith('Chrome/'),'browser reader differs')
    gpu = verify_gpu(a.gpu, pin, a.pin, expected)
    out.mkdir(parents=True,mode=0o700)
    for f in (a.browser/'artifacts').iterdir():
        if f.is_file() and (f.name in ('browser-material-baseline-fab.json','browser-material-fab-contrast.json') or f.name.startswith(('material-baseline-fab-','material-fab-contrast-','fab-increased-','fab-legacy-forced-')) and f.suffix=='.png'):copy(f,out/'browser/artifacts'/f.name)
    for name in ('invocation.json','runner.log','headless-window-observation.json','inputs-after.json'):copy(a.browser/name,out/'browser'/name)
    (out/'browser/independent.json').write_bytes(browser)
    for name in ('observer.py', 'run_browser.py', 'runtime_common.py', 'source.sha256'):
        copy(runner / name, out / 'verification/browser-runner' / name)
    public_runner = read(runner / 'pins.json')
    public_runner['files'].pop('candidate-receipt.json')
    (out / 'verification/browser-runner/pins.json').write_text(json.dumps(public_runner, indent=2) + '\n')
    copy(a.native/'report.json',out/'native/report.json');copy(a.native/'SHA256SUMS',out/'native/raw-SHA256SUMS')
    for profile in n['profiles']:
        folder=a.native/profile['theme'];dest=out/'native'/profile['theme']
        for r in profile['records']:
            if r['size']=='regular' and not r['lowered']:
                for item in r['shot']['transport_pngs'].values():
                    copy(folder/item['name'],dest/item['name'])
                copy(folder/r['frame'],dest/r['frame'])
        shot=profile['legacy']['focused_capture']
        for item in shot['transport_pngs'].values():
            copy(folder/item['name'],dest/item['name'])
        copy(folder / f"{profile['theme']}-legacy-focused.json",
             dest / f"{profile['theme']}-legacy-focused.json")
    copy(a.direct/'report.json',out/'direct/report.json');copy(guard,out/'direct/guard.json');(out/'direct/independent.json').write_bytes(direct)
    copy(a.direct.with_name(a.direct.name + '-guard.log'), out / 'direct/guard.log')
    for c in read(a.direct/'report.json')['cases']:
        for name in c['images'].values():
            copy(a.direct/name,out/'direct'/name)
    for f in a.direct_build.rglob('*'):
        if f.is_file() and not f.is_symlink():copy(f,out/'direct-build'/f.relative_to(a.direct_build))
    for file in a.gpu.rglob('*'):
        if file.is_file():
            copy(file, out / 'gpu' / file.relative_to(a.gpu))
    copy(ROOT / 'trace-tools/run-surface-gpu.py', out / 'verification/gpu/run-surface-gpu.py')
    copy(ROOT / 'trace-tools/extended-fab/browser/tools/observer.py',
         out / 'verification/gpu/observer.py')
    for name in ('check.log','native-build.log','web-build.log','source-before.log','source-after.log','build-pins/BUILD-COMPLETE','build-pins/native.sha256','build-pins/stock.sha256'):copy(a.build/name,out/'build'/name)
    copy(a.manifest,out/'build/source.sha256')
    public_preparation = {key: value for key, value in pin.items() if key != 'stitch_screens'}
    (out / 'build/preparation.json').write_text(json.dumps(public_preparation, indent=2) + '\n')
    for file in (KIT/'browser/readback.py',KIT/'direct-legacy/verify.py',KIT/'direct-legacy/gallery_transport.py',KIT/'matrix/run.py',Path(__file__)):copy(file,out/'verification'/file.parent.name/file.name)
    for file in (KIT/'matrix/tools').glob('*.py'): copy(file,out/'verification/matrix/tools'/file.name)
    for name in ('guard.py','window_check.py','prepare.py','src/main.rs'):
        copy(KIT/'direct-legacy'/name,out/'verification/direct-legacy'/name)
    for name in ('run-actual.sh','run-direct-actual.sh','browser/prepare-standard-fab-runner.py'):
        copy(KIT/name,out/'verification'/name)
    (out/'README.md').write_text(
        """# Material 3 Standard FAB local evidence

The complete source manifest and stock build receipts are under `build/`.
Run the tools against that exact checkout. The run files name their original
absolute paths. Set local checkout and output paths before replaying a run.

```sh
CARGO_BUILD_JOBS=2 cap sh scripts/check.sh
cap cargo build --locked -p surface-material-gallery -p surface-devtools -p surface-e2e --features surface-material-gallery/devtools
cap cargo xtask web build material-gallery --no-compress
CARGO_BUILD_JOBS=2 sh scripts/check-gpu.sh
shasum -a 256 -c SHA256SUMS
python3 -B verification/browser/readback.py browser/artifacts
python3 -B verification/direct-legacy/verify.py --out direct --guard direct/guard.json
```

The stock Native report covers 72 Expressive profiles and two fixed
baseline specimens. Saved representative captures retain all three transports.
The direct directory retains the original 48 legacy Metal cases. The GPU
directory records the separately executed offscreen GPU tests. The Browser
reader requires Pillow. Physical touch and spoken screen-reader output did not run.
""")
    result={'source':expected[0],'tree':expected[1],'parent':expected[2],'source_manifest_sha256':expected[3],'rust':{'passed':sum(int(v) for _,v,_,_ in tests),'ignored':sum(int(v) for _,_,_,v in tests)},'browser':{'material_steps':447,'checks':w['checks'],'reader':b},'native':{'expressive_cases':72,'legacy_profiles':2,'transport_parity':True},'direct_metal':{'cases':48,'adapter':d['adapter']},'gpu':gpu,'limits':['the public archive retains representative stock native frames and all 48 direct Metal cases','physical touch and live screen-reader speech did not run']}
    (out/'receipts.json').write_text(json.dumps(result,indent=2,ensure_ascii=False)+'\n');(out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out).as_posix()}\n' for f in sorted(out.rglob('*')) if f.is_file() and f!=out/'SHA256SUMS'));print(json.dumps({'status':'PASS','sha256':sha(out/'SHA256SUMS')}))
if __name__=='__main__':main()

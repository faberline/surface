#!/usr/bin/env python3
"""Guard the exact-source Surface offscreen GPU checks; no execution on --help."""
import argparse, hashlib, json, os, re, runpy, shutil, subprocess, sys, time
from pathlib import Path, PurePosixPath

ROOT=Path(__file__).resolve().parents[1]
OBSERVER=ROOT/'trace-tools/extended-fab/browser/tools/observer.py'
GROUP_COMMANDS=(
    'cap cargo test --locked -p surface-wgpu --test it gpu_offscreen -- --ignored --nocapture',
    'cap cargo test --locked -p surface-wgpu --lib gpu_offscreen_raster_cache -- --ignored --nocapture',
)
REQUIRED=('gpu_offscreen_nested_rounded_scopes_clip_and_composite_once','gpu_offscreen_rounded_scope_preserves_all_paint_lanes')

def need(ok,message):
    if not ok: raise ValueError(message)
def sha(path):
    digest=hashlib.sha256()
    with Path(path).open('rb') as f:
        for chunk in iter(lambda:f.read(1024*1024),b''):digest.update(chunk)
    return digest.hexdigest()
def git(source,*args):return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def verify_source(source,pin,manifest):
    expected=(pin['candidate'],pin['tree'],pin['parent']);need(all(re.fullmatch('[0-9a-f]{40}',s) for s in expected),'invalid source IDs')
    need(git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(expected) and not git(source,'status','--porcelain','--untracked-files=all'),'source checkout differs')
    need(re.fullmatch('[0-9a-f]{64}',pin['manifest_sha256']) is not None and sha(manifest)==pin['manifest_sha256'],'manifest pin differs');rows={}
    for line in manifest.read_text().splitlines():
        match=re.fullmatch(r'([0-9a-f]{64})  (.+)',line);need(match is not None,'invalid manifest row');name=match[2];q=PurePosixPath(name)
        need(q.as_posix()==name and not q.is_absolute() and '..' not in q.parts and '\\' not in name and name not in rows,'unsafe manifest path');f=source.joinpath(*q.parts)
        need(f.resolve(strict=True).is_relative_to(source) and f.is_file() and not f.is_symlink() and sha(f)==match[1],'source bytes differ: '+name);rows[name]=match[1]
    need(len(rows)==pin['source_files'] and list(rows)==sorted(rows) and sorted(rows)==sorted(x for x in git(source,'ls-files','-z').split('\0') if x),'source inventory differs')
    script=(source/'scripts/check-gpu.sh').read_text();commands=tuple(line.strip() for line in script.splitlines() if line.strip().startswith('cap cargo '))
    need(commands==GROUP_COMMANDS,'GPU command map differs; review before adapting runner')
    return {'candidate':expected[0],'tree':expected[1],'parent':expected[2],'manifest_sha256':pin['manifest_sha256'],'source_files':len(rows),'gpu_script_sha256':sha(source/'scripts/check-gpu.sh')}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for k in ('source','pin','manifest','out','target'):p.add_argument('--'+k,required=True,type=Path)
    p.add_argument('--deadline-seconds',type=int,default=900);a=p.parse_args();need(1<=a.deadline_seconds<=3600,'invalid deadline')
    source=a.source.resolve(strict=True);pin_path=a.pin.resolve(strict=True);manifest=a.manifest.resolve(strict=True);out=a.out.resolve();target=a.target.resolve()
    need(source.is_relative_to(ROOT) and out.is_relative_to(ROOT/'receipts') and out!=ROOT/'receipts' and not out.exists(),'source or output path differs')
    need(target==Path('/tmp/cargo-target',f'surface-{source.name}').resolve() and not target.is_relative_to(ROOT),'target must match /tmp/cargo-target/surface-<source-directory>')
    pin=json.loads(pin_path.read_text());identity=verify_source(source,pin,manifest)
    env=os.environ.copy();env['PATH']=os.pathsep.join([str(Path.home()/'.cargo/bin'),str(Path.home()/'.local/bin'),'/opt/homebrew/bin',env.get('PATH','')]);need(shutil.which('cap',path=env['PATH']) is not None,'cap command unavailable')
    env.update({'CARGO_BUILD_JOBS':'2','CARGO_HOME':'/tmp/cargo-home-surface-md3','CARGO_TARGET_DIR':str(target),'CARGO_BUILD_BUILD_DIR':str(target/'build'),'CARGO_PROFILE_DEV_DEBUG':'0','CARGO_PROFILE_TEST_DEBUG':'0','CARGO_INCREMENTAL':'0','DEVELOPER_DIR':'/Library/Developer/CommandLineTools','SURFACE_GPU_EVIDENCE':str(out/'gpu-offscreen.png')})
    for key in ('DISPLAY','WAYLAND_DISPLAY','WAYLAND_SOCKET'):env.pop(key,None)
    env['SDKROOT']=subprocess.check_output(['xcrun','--sdk','macosx','--show-sdk-path'],env=env,text=True).strip()
    out.mkdir(mode=0o700,parents=False);(out/'guard-ledger').mkdir();guard=runpy.run_path(str(OBSERVER));windows=guard['WindowOwners']();samples=0;problems=[];owned={};survivors={};code=None
    (out/'source-pin.json').write_text(json.dumps({'identity':identity,'preparation_receipt_sha256':sha(pin_path),'source_manifest_sha256':sha(manifest),'target':str(target),'command':['/bin/sh','scripts/check-gpu.sh'],'gpu_commands':GROUP_COMMANDS},indent=2)+'\n')
    with (out/'gpu.log').open('xb') as log:
        child=subprocess.Popen(['/bin/sh','scripts/check-gpu.sh'],cwd=source,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
        observer=guard['Observer'](out,windows,Path('/usr/bin/false'),Path('/usr/bin/false'),child.pid)
        try:
            deadline=time.monotonic()+a.deadline_seconds
            while child.poll() is None:
                owned=observer.sample();samples+=1
                if observer.visible or time.monotonic()>=deadline:
                    problems.append('visible owned window' if observer.visible else 'deadline exceeded');guard['terminate_owned'](child,owned);break
                time.sleep(.05)
        except BaseException:
            problems.append('window observation interrupted');guard['terminate_owned'](child,owned);raise
        finally:
            code=child.wait(timeout=12);survivors=observer.sample();end=time.monotonic()+5
            while survivors and time.monotonic()<end:
                time.sleep(.05);survivors=observer.sample()
            if survivors:problems.append('owned processes survived');guard['terminate_owned'](child,survivors)
    need(verify_source(source,pin,manifest)==identity,'source changed during GPU run')
    log=(out/'gpu.log').read_text(errors='replace');pattern=r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;'
    matches=list(re.finditer(pattern,log));groups=[]
    for match in matches:
        groups.append({'result':match[1],'passed':int(match[2]),'failed':int(match[3]),'ignored':int(match[4]),'measured':int(match[5]),'filtered_out':int(match[6])})
    names=re.findall(r'^test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)',log,re.M)
    adapters=sorted({line.strip() for line in log.splitlines() if 'AdapterInfo' in line});integration=log[:matches[0].end()] if matches else ''
    passed=(code==0 and samples>0 and not problems and not observer.visible and not survivors and len(groups)==2 and all(g['result']=='ok' and g['passed']>0 and g['failed']==0 for g in groups) and sum(g['passed'] for g in groups)==sum(status=='ok' for _,status in names) and not any(status=='FAILED' for _,status in names) and any('AdapterInfo' in line and 'backend: Metal' in line for line in integration.splitlines()) and all('backend: Metal' in x for x in adapters) and all(any(name.endswith(x) and status=='ok' for name,status in names) for x in REQUIRED))
    report={'status':'PASS' if passed else 'FAIL','source_commit':identity['candidate'],'source_tree':identity['tree'],'source_parent':identity['parent'],'source_manifest_sha256':identity['manifest_sha256'],'source_files':identity['source_files'],'command':['/bin/sh','scripts/check-gpu.sh'],'gpu_commands':GROUP_COMMANDS,'tests':groups,'test_cases':[{'name':n,'result':v} for n,v in names],'executed_passed':sum(g['passed'] for g in groups),'printed_ignored':sum(g['ignored'] for g in groups),'printed_filtered_out':sum(g['filtered_out'] for g in groups),'adapters':adapters,'window_samples':samples,'visible_owned_windows':observer.visible,'remaining_observed_processes':sorted(survivors),'problems':problems,'exit_code':code,'limits':['ignored and filtered tests are not counted as executed passes','the integration log must identify a Metal adapter; the lib group is recorded independently']}
    (out/'observation.json').write_text(json.dumps(report,indent=2)+'\n');(out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out).as_posix()}\n' for f in sorted(out.rglob('*')) if f.is_file() and f.name!='SHA256SUMS'));print(json.dumps(report,indent=2));return 0 if passed else 1
if __name__=='__main__':sys.exit(main())

#!/usr/bin/env python3
"""Verify and stage exact Badge local evidence, without launching an app."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
KIT = ROOT/'badge-audit'
RECEIPTS = ROOT/'receipts'

def need(ok, message):
    if not ok: raise ValueError(message)
def sha(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def read(path): return json.loads(Path(path).read_text())
def git(source, *args): return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def copy(source, dest):
    need(source.is_file() and not source.is_symlink(), 'missing or unsafe file: '+str(source))
    dest.parent.mkdir(parents=True, exist_ok=True); shutil.copyfile(source, dest)
def replay(script, *args):
    value = json.loads(subprocess.check_output([sys.executable,'-E','-B',str(script),*map(str,args)]))
    need(value['status'] == 'PASS', 'reader failed: '+script.name)
    return value
def identity(obj): return tuple(obj[k] for k in ('candidate','tree','parent','manifest_sha256'))

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for key in ('source','pin','manifest','build','browser','browser-runner','native','motion','motion-build','pointer','pointer-build','gpu','out'):
        p.add_argument('--'+key, type=Path, required=True)
    a=p.parse_args()
    for k in ('source','pin','manifest','build','browser','browser_runner','native','motion','motion_build','pointer','pointer_build','gpu'):
        setattr(a,k,getattr(a,k).resolve(strict=True))
    out=a.out.resolve(); need(out.parent==RECEIPTS and out.name.startswith('badge-') and not out.exists(), 'choose a fresh Badge receipt output')
    need(a.source.parent==ROOT and a.pin.parent==a.manifest.parent==RECEIPTS, 'source or private receipt path differs')
    pin=read(a.pin); ident=identity(pin)
    need(all(re.fullmatch('[0-9a-f]{40}',x) for x in ident[:3]) and re.fullmatch('[0-9a-f]{64}',ident[3])
         and pin['runtime']=='NOT_RUN' and pin['predecessor_commit']==ident[2] and pin['changed_paths']==['Cargo.lock','Cargo.toml'], 'preparation identity differs')
    need(git(a.source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(ident[:3])
         and not git(a.source,'status','--porcelain','--untracked-files=all')
         and git(a.source,'diff','--name-only',ident[2],ident[0]).splitlines()==pin['changed_paths'], 'source checkout differs')
    need(sha(a.manifest)==ident[3], 'manifest digest differs'); rows={}
    for line in a.manifest.read_text().splitlines():
        match=re.fullmatch(r'([0-9a-f]{64})  (.+)',line); need(match is not None,'bad manifest row')
        name=match[2]; q=PurePosixPath(name); f=a.source.joinpath(*q.parts)
        need(not q.is_absolute() and '..' not in q.parts and '\\' not in name and name not in rows and f.is_file()
             and not f.is_symlink() and f.resolve().is_relative_to(a.source) and sha(f)==match[1], 'source mismatch: '+name)
        rows[name]=match[1]
    need(len(rows)==pin['source_files'] and sorted(rows)==sorted(x for x in git(a.source,'ls-files','-z').split('\0') if x), 'source inventory differs')
    reg=lambda s:re.findall(r'"(M[0-9]+)"',s.split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0])
    steps=reg((a.source/'e2e/src/material.rs').read_text()); prior=reg(git(a.source,'show',ident[2]+':e2e/src/material.rs'))
    need(steps==prior and len(steps)==len(set(steps))==pin['material_steps'] and {'M403','M404','M407','M408'}.issubset(steps), 'registry differs')
    build=read(a.build/'build.json'); need(build['status']=='PASS' and build['mode']=='stock' and identity(build)==ident and build['source_files']==pin['source_files'] and build['material_steps']==len(steps), 'stock build pin differs')
    need((a.build/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(a.build/'source-after.sha256').read_bytes(), 'stock source checks differ')
    need((a.build/'build-pins/BUILD-COMPLETE').read_text().splitlines()==[ident[1],ident[3]], 'stock seal differs')
    log=(a.build/'check.log').read_text(errors='replace'); tests=re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
    need(tests and 'provenance:' in log and all(s=='ok' and failed=='0' for s,_,failed,_ in tests), 'full checks failed')
    runner=read(a.browser_runner/'pins.json'); need(runner['mode']=='badge-exact' and (runner['candidate'],runner['tree'],runner['parent'],runner['source_manifest_sha256'])==ident and runner['material_steps']==steps, 'browser runner identity differs')
    need(all((a.browser_runner/n).is_file() and sha(a.browser_runner/n)==digest for n,digest in runner['files'].items()) and 'candidate-receipt.json' not in runner['files'], 'runner seal differs')
    obs=read(a.browser/'headless-window-observation.json'); inp=obs['inputs']
    need((inp['source_commit'],inp['source_tree'],inp['source_parent'],inp['source_manifest_sha256'],inp['source_files'])==(*ident,pin['source_files']) and read(a.browser/'inputs-after.json')==inp, 'browser source differs')
    need(inp['build_complete_sha256']==sha(a.build/'build-pins/BUILD-COMPLETE') and inp['native_manifest_sha256']==sha(a.build/'build-pins/native.sha256') and inp['stock_manifest_sha256']==sha(a.build/'build-pins/stock.sha256'), 'browser build differs')
    need(obs['status']=='PASS' and obs['case_pass'] and not obs['problems'] and obs['actual_steps']==steps and obs['actual_step_count']==len(steps) and obs['checks']>0 and obs['window_samples']>0 and obs['chrome_primary_samples']>0 and not obs['visible_owned_windows'] and not obs['remaining_observed_processes'] and len(obs['guard_events'])==1 and obs['guard_events'][0]['allowed'], 'browser guard differs')
    br=replay(KIT/'verify-browser.py',a.browser/'artifacts')
    spec=importlib.util.spec_from_file_location('bottom_stage',ROOT/'bottom-sheet-audit/stage-local.py'); helper=importlib.util.module_from_spec(spec); spec.loader.exec_module(helper)
    helper.sums(a.native); native=read(a.native/'report.json'); np=native['pins']
    need((np['commit'],np['tree'],np['parent'],np['source_manifest_sha256'],np['source_files'])==(*ident,pin['source_files']), 'native source differs')
    binaries=dict(line.split() for line in (a.build/'build-pins/native.sha256').read_text().splitlines())
    need(binaries.get(np['gallery_sha256'])=='surface-material-gallery' and binaries.get(np['cli_sha256'])=='surface-devtools', 'native binaries differ')
    nr=replay(KIT/'verify-stock.py','--out',a.native)
    direct=[]
    for kind,folder,bd,reader in [('motion',a.motion,a.motion_build,'verify-direct.py'),('pointer',a.pointer,a.pointer_build,'verify-pointer.py')]:
        bp=read(bd/'build.json'); need(bp['status']=='PASS' and bp['mode']==kind and identity(bp)==ident and bp['source_files']==pin['source_files'],kind+' build pin differs')
        need((bd/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(bd/'source-after.sha256').read_bytes() and sha(bd/'src/main.rs')==bp['fixture_source_sha256'],kind+' source differs')
        fixture=KIT/('direct-gallery.rs' if kind=='motion' else 'direct-pointer.rs')
        binary=Path(bp['binary']).resolve(strict=True)
        need(sha(fixture)==bp['fixture_source_sha256'] and binary.is_relative_to(Path('/tmp/cargo-target').resolve()) and sha(binary)==bp['binary_sha256'],kind+' fixture or binary differs')
        guard=folder.with_name(folder.name+'-guard.json'); gr=read(guard)
        need(gr['binary_sha256']==bp['binary_sha256']==gr['binary_sha256_after'] and gr['status']==0 and gr['samples'] and not any(gr['samples']) and not gr['errors'] and not gr['visible_owned_windows'] and not gr['remaining_observed_processes'],kind+' guard differs')
        need(gr['observer_sha256']==sha(ROOT/'trace-tools/extended-fab/browser/tools/observer.py'),kind+' observer differs')
        dr=replay(KIT/reader,'--out',folder,'--guard',guard,'--binary-sha256',bp['binary_sha256'])
        need('backend: Metal' in read(folder/'report.json')['adapter'],kind+' adapter differs')
        direct.append((kind,folder,bd,guard,dr))
    gpu=helper.verify_gpu(a.gpu,pin,a.pin,ident,a.source)
    # Only explicit files are published. All other original inputs stay private.
    out.mkdir(mode=0o700)
    artifacts=a.browser/'artifacts'; selected=[f for f in artifacts.iterdir() if f.is_file() and ((f.name.startswith('browser-material-badge') and f.suffix=='.json') or (f.name.startswith('material-badge-') and f.suffix=='.png'))]
    need(len([x for x in selected if x.suffix=='.json'])==3 and any(x.suffix=='.png' for x in selected),'Badge Browser originals missing')
    for f in selected: copy(f,out/'browser/artifacts'/f.name)
    for name in ('invocation.json','runner.log','headless-window-observation.json','inputs-after.json'): copy(a.browser/name,out/'browser'/name)
    (out/'browser/independent.json').write_text(json.dumps(br,indent=2,ensure_ascii=False)+'\n')
    for f in a.browser_runner.iterdir():
        if f.is_file(): copy(f,out/'verification/browser-runner'/f.name)
    for f in a.native.rglob('*'):
        if f.is_file(): copy(f,out/'native'/f.relative_to(a.native))
    (out/'native/independent.json').write_text(json.dumps(nr,indent=2,ensure_ascii=False)+'\n')
    for kind,folder,bd,guard,dr in direct:
        for f in folder.iterdir():
            if f.is_file() and (f.suffix=='.png' or f.name=='report.json'): copy(f,out/'direct'/kind/f.name)
        copy(guard,out/'direct'/kind/'guard.json'); copy(folder.with_name(folder.name+'-guard.log'),out/'direct'/kind/'guard.log')
        (out/'direct'/kind/'independent.json').write_text(json.dumps(dr,indent=2,ensure_ascii=False)+'\n')
        for name in ('build.json','commands.jsonl','build.log','metadata.log','fixture.sha256','Cargo.toml','Cargo.lock','seed.Cargo.lock','src/main.rs','source-before.sha256','source-after.sha256'): copy(bd/name,out/'direct-build'/kind/name)
    for f in a.gpu.rglob('*'):
        if f.is_file(): copy(f,out/'gpu'/f.relative_to(a.gpu))
    for name in ('build.json','commands.jsonl','check.log','native-build.log','web-build.log','source-before.sha256','source-after.sha256','build-pins/BUILD-COMPLETE','build-pins/native.sha256','build-pins/stock.sha256'): copy(a.build/name,out/'build'/name)
    copy(a.manifest,out/'build/source.sha256')
    for name in ('build-exact.py','run-stock.py','verify-stock.py','verify-browser.py','direct-gallery.rs','direct-pointer.rs','guard-direct-exact.py','verify-direct.py','verify-pointer.py','prepare-exact-browser.py','stage-local.py'): copy(KIT/name,out/'verification'/name)
    for f in (ROOT/'carousel-audit/matrix/tools').glob('*.py'): copy(f,out/'verification/carousel-matrix-tools'/f.name)
    copy(ROOT/'carousel-audit/matrix/matrix.py',out/'verification/carousel-matrix.py')
    copy(ROOT/'trace-tools/run-surface-gpu.py',out/'verification/gpu/run-surface-gpu.py')
    copy(ROOT/'trace-tools/extended-fab/browser/tools/observer.py',out/'verification/gpu/observer.py')
    safe={k:pin[k] for k in ('candidate','tree','parent','manifest_sha256','source_files','material_steps','version')}
    (out/'build/preparation.json').write_text(json.dumps(safe,indent=2)+'\n')
    (out/'receipts.json').write_text(json.dumps({'status':'PASS','source':safe,'browser_checks':obs['checks'],'native_reader':'PASS','direct_readers':'PASS','gpu':gpu,'rust_suites':len(tests)},indent=2)+'\n')
    files=sorted(f for f in out.rglob('*') if f.is_file())
    def private_strings(value):
        if isinstance(value, dict):
            return [s for v in value.values() for s in private_strings(v)]
        if isinstance(value, list):
            return [s for v in value for s in private_strings(v)]
        return [value.encode()] if isinstance(value,str) and len(value)>=10 else []
    forbidden=private_strings(pin.get('badge_stitch',{}))
    forbidden.extend(private_strings(pin.get('badge_stitch_receipt_sha256','')))
    need(forbidden, 'private design identifiers unavailable for leak check')
    for f in files:
        data=f.read_bytes()
        need(not any(item in data for item in forbidden), 'private design metadata found in staged file: '+str(f.relative_to(out)))
    (out/'SHA256SUMS').write_text(''.join(f'{sha(f)}  {f.relative_to(out).as_posix()}\n' for f in files))
    print(json.dumps({'status':'PASS','out':str(out),'files':len(files),'sha256sums_sha256':sha(out/'SHA256SUMS')}))

if __name__=='__main__': main()

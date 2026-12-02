#!/usr/bin/env python3
"""Stage only completed exact Radio v0.1.111 evidence; never launch runtime."""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

ROOT=Path(__file__).resolve().parents[2]
KIT=ROOT/'radio-audit'
RECEIPTS=ROOT/'receipts'
if hashlib.sha256((ROOT/'snackbar-audit/stage-local.py').read_bytes()).hexdigest() != 'cc36fb793b9f6e8cea323d9efd91f54f9b3c6bf3705891d78ee1440edebcac91':
    raise ValueError('shared staging helpers differ')
shared=runpy.run_path(str(ROOT/'snackbar-audit/stage-local.py'))
need,sha,read,git=(shared[x] for x in ('need','sha','read','git'))
copy,copy_tree=shared['copy'],shared['copy_tree_files']
write_sums,verify_sums=shared['write_sums'],shared['verify_sums']
registry,replay=shared['registry'],shared['replay']
IDENT=('f85687dd4c135b323a12af4d36e2ea84c63f72e1','f605ee07d1807e421a19a32281a1dff0f96e05cd',
       '1a63eaf0bf8ae1c6200522f400fc5711f0b69e64','7cad89a766368ae3eba76175f651dd4de4f7d63c947d8fdd4d92941e9a177185')
RUNNER=KIT/'runner-exact-v01111'
RUNNER_HASHES={'observer.py':'e3ad0e83d9c4f0527707ebd084346e60cdf39e8112c797fc421d8fe98ff2a69c',
 'run_browser.py':'2edf142485f2c053dcbede7dadf42569a67bec351715458bd3deaf5e5bebe3bc',
 'runtime_common.py':'b43d80ef97c5c8a8f5265413443432b6525960b46b2aaae8e9e9a700fd638c46',
 'verify-radio-browser.py':'31d4e4ec4a0a49816fa280fbb1f6e53198617b1a9f2a9023369700bcc6f10c16',
 'png_reader.py':'33ac58b833575dd5290fb37d3380a86c9196824965a8f3cb6265d177e79da2a0','source.sha256':IDENT[3]}
TOOL_HASHES={'direct-motion.rs':'9de9d8646b88a029de3d58747b1a9d22e8ddeaf916c9f4278d00adf8e8d472ba',
 'verify-direct-motion.py':'0b5f9fa510df450f5ed48316ee24ed39495ca5970d86cba92636b0aef3c521fd',
 'run-native-forced.py':'1ff2a1bc2b65e28ad299b13466c08b3d81762edb863eac5b5bc0fe122f30357c',
 'verify-native-actual.py':'ed1cedfcdd9080c763cea12cd8d5d470e70c234942a1f6ba2f306c851e9c02d9'}
MATRIX_HASHES={'tools/gallery_transport.py':'aeaca5176d9e11bf313c5281d053a2aa8f5efb86a70060258dab8ebff5c99166',
 'tools/native_runtime.py':'e5b67d8078473480037d519f46fed4d8e59db754d8663fa1fabcfbb3d5f71814',
 'tools/window_check.py':'fd0f0b651544fddabaa26e0df5995620fb427b43d001f85c70daa9773a713262',
 'tools/render_helpers.py':'96a64e486ead99d06279c4f1017f70a189f7b3c1ffe13030a99e21f7b8178254',
 'matrix.py':'4f81ec0d7aae1994261229103a6c2f63512fe99dce77e7beff08a52159f04b5b'}

def motion_build_seal(folder):
    first=folder/'SHA256SUMS'; second=folder/'build-receipt.sha256'
    need(first.read_bytes()==second.read_bytes(),'motion build seals differ')
    rows={}
    for line in first.read_text().splitlines():
        match=re.fullmatch(r'([0-9a-f]{64})  (.+)',line)
        need(match is not None,'malformed motion build seal')
        digest,name=match.groups(); relative=Path(name); path=folder/relative
        need(not relative.is_absolute() and '..' not in relative.parts and '\\' not in name
             and name not in rows and path.is_file() and not path.is_symlink()
             and path.resolve().is_relative_to(folder) and sha(path)==digest,'motion build seal differs: '+name)
        rows[name]=digest
    actual={p.relative_to(folder).as_posix() for p in folder.rglob('*') if p.is_file() and not p.is_symlink()
            and p.name not in {'SHA256SUMS','build-receipt.sha256'}}
    need(rows and set(rows)==actual,'motion build inventory differs')

def source_check(source,manifest,pin):
    need(tuple(pin[k] for k in ('candidate','tree','parent','manifest_sha256'))==IDENT and
         pin.get('scope')=='radio-button' and pin.get('version')=='0.1.111' and pin.get('source_files')==801
         and pin.get('material_steps')==455 and pin.get('runtime')=='NOT_RUN','preparation identity differs')
    need(git(source,'branch','--show-current')=='codex/radio-v01111' and
         git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(IDENT[:3])
         and not git(source,'status','--porcelain','--untracked-files=all'),'source not exact clean candidate')
    need(set(git(source,'diff','--name-only',IDENT[2],IDENT[0]).splitlines())=={'Cargo.toml','Cargo.lock','examples/material-gallery/src/main.rs'},'changed paths differ')
    need(all(sha(RUNNER/name)==value for name,value in RUNNER_HASHES.items()),'runner bytes differ')
    spec=importlib.util.spec_from_file_location('radio_runtime',RUNNER/'runtime_common.py')
    mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod)
    info=mod.verify_source(source,manifest,IDENT[0],IDENT[1],IDENT[2],IDENT[3])
    return info['material_steps']

def native_check(folder,kind,binary_hashes):
    verify_sums(folder); report=read(folder/'report.json'); pin=report['pins']
    need(tuple(pin.get(k) for k in ('commit','tree','parent','source_manifest_sha256'))==IDENT
         and pin.get('source_files')==801 and (pin.get('gallery_sha256'),pin.get('cli_sha256'))==binary_hashes,'Native source or binary differs')
    cases=report['cases'] if kind=='native' else report['profiles']
    names=({'wide-light-ltr','compact-dark-rtl-200'} if kind=='native' else
           {'wide-light-field-pair','compact-dark-rtl-200-field-pair','wide-light-radio-selected-pair','compact-dark-rtl-200-radio-selected-pair'})
    need(len(cases)==len(names) and {c['profile'] for c in cases}==names,'Native profiles differ')
    shots=[]
    for case in cases:
        need(case.get('process_exited') is True and case.get('window_samples') and not case.get('window_errors')
             and all(type(v) in (int,float) and v==0 for v in case['window_samples']),'Native guard differs')
        if kind=='native':
            captures=case['captures'].values()
            need(case['captures']['selected_focused']['focus']=='radio-demo-weekly' if case['profile']=='wide-light-ltr'
                 else case['captures']['selected_long_label']['focus']=='radio-demo-weekly','Native focus differs')
            captures=[item['screenshot'] for item in captures]
        else:
            need(report.get('status')=='PASS' and case['focus']=='radio-demo-weekly','forced profile status/focus differs')
            captures=[case['capture']]
        for shot in captures:
            transport=shot['transport_pngs']; need(set(transport)=={'Page.screenshot','CLI','MCP'},'transport set differs')
            for item in transport.values():
                path=folder/case['profile']/item['name']
                need(item['sha256']==shot['sha256'] and path.is_file() and not path.is_symlink() and sha(path)==shot['sha256'],'PNG parity differs')
            shots.append((case['profile'],shot))
    need(len(shots)==(5 if kind=='native' else 4),'Native screenshot count differs')
    return shots

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('source','pin','manifest','build','build-root','browser','native','forced','motion','motion-build','gpu','out'):
        p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--private-receipt',type=Path,action='append',required=True,help='private design receipt to scan, never copied')
    a=p.parse_args()
    for name in ('source','pin','manifest','build','build_root','browser','native','forced','motion','motion_build','gpu'):
        setattr(a,name,getattr(a,name).resolve(strict=True))
    a.private_receipt=[x.resolve(strict=True) for x in a.private_receipt]
    expected={'source':'radio-v01111-actual','pin':'radio-v01111-actual-preparation.json','manifest':'radio-v01111-actual-source.sha256',
              'build':'radio-v01111-actual-build','browser':'radio-v01111-actual-browser','native':'radio-v01111-actual-native',
              'forced':'radio-v01111-actual-forced','motion':'radio-v01111-actual-motion','motion_build':'radio-v01111-actual-motion-build','gpu':'radio-v01111-actual-gpu'}
    need(all(getattr(a,k).name==v for k,v in expected.items()),'only exact actual evidence names are accepted')
    need(a.source.parent==ROOT and all(getattr(a,k).parent==RECEIPTS for k in expected if k!='source'),'input outside durable receipts')
    out=a.out.resolve(); need(out.parent==RECEIPTS and out.name.startswith('radio-v01111-local-') and not out.exists(),'output must be a fresh Radio receipt')
    pin=read(a.pin); steps=source_check(a.source,a.manifest,pin)
    need(all(sha(KIT/name)==digest for name,digest in TOOL_HASHES.items())
         and all(sha(ROOT/'carousel-audit/matrix'/name)==digest for name,digest in MATRIX_HASHES.items())
         and sha(ROOT/'radio-qualification-run-native.py')=='505c6a9ce477fe77b6fe4dba5b239a09675e5d6e6a6e13b86671331bb1dd5839'
         and sha(ROOT/'bottom-sheet-audit/stage-local.py')=='a18b82fef1efb8ba6321b8c5fdf9858094e196e666ab7a4906b161d93225421d',
         'verification tools differ')
    need(all(x.parent==RECEIPTS and x.is_file() and not x.is_symlink() for x in a.private_receipt)
         and {pin.get('private_design_sha256'),pin.get('private_design_readback_sha256')}.issubset({sha(x) for x in a.private_receipt}),
         'private saved design and live readback receipts differ')
    need((a.build/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(a.build/'source-after.sha256').read_bytes(),'stock source snapshots differ')
    shared['verify_named_manifest'](a.build,'build-receipt.sha256')
    build=read(a.build/'build.json'); need(build.get('status')=='PASS' and build.get('mode')=='stock'
         and build.get('version')=='0.1.111' and build.get('source_files')==801 and build.get('material_steps')==455
         and tuple(build.get(k) for k in ('candidate','tree','parent','manifest_sha256'))==IDENT,'stock build receipt differs')
    spec=importlib.util.spec_from_file_location('radio_runtime',RUNNER/'runtime_common.py'); runtime=importlib.util.module_from_spec(spec);spec.loader.exec_module(runtime)
    stock=a.build_root.resolve(strict=True)
    need(stock==Path('/tmp/cargo-target/surface-radio-v01111-actual/radio-v01111-actual-build').resolve(),'stock build root differs')
    args=argparse.Namespace(build_root=stock,e2e=stock/'stock/debug/surface-e2e',gallery=stock/'native/surface-material-gallery',
                            devtools=stock/'native/surface-devtools',web_root=stock/'stock/web/release')
    binding=runtime.verify_build(args,{'source_tree':IDENT[1],'source_manifest_sha256':IDENT[3]})
    need(all(binding[k]==sha(a.build/'build-pins'/name) for k,name in (
         ('build_complete_sha256','BUILD-COMPLETE'),('native_manifest_sha256','native.sha256'),
         ('stock_manifest_sha256','stock.sha256'))),'stock build receipt seals differ')
    binary_hashes=(sha(args.gallery),sha(args.devtools))
    tests=__import__('re').findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',(a.build/'check.log').read_text(errors='replace'))
    commands=[json.loads(line) for line in (a.build/'commands.jsonl').read_text().splitlines()]
    need(tests and 'provenance:' in (a.build/'check.log').read_text(errors='replace')
         and all(status=='ok' and failed=='0' for status,_,failed,_ in tests)
         and commands==[['cap','sh','scripts/check.sh'],
             ['cap','cargo','build','--locked','-p','surface-material-gallery','-p','surface-devtools','-p','surface-e2e','--features','surface-material-gallery/devtools'],
             ['cap','cargo','xtask','web','build','material-gallery','--no-compress','--out',str(stock/'stock/web/release/material-gallery')]],'stock commands or tests incomplete')
    obs=read(a.browser/'headless-window-observation.json'); bi=obs['inputs']
    need(tuple(bi.get(k) for k in ('source_commit','source_tree','source_parent','source_manifest_sha256'))==IDENT
         and bi.get('source_files')==801 and read(a.browser/'inputs-after.json')==bi
         and all(bi.get(k)==binding[k] for k in ('build_complete_sha256','native_manifest_sha256','stock_manifest_sha256'))
         and obs.get('status')=='PASS' and obs.get('case_pass') is True and obs.get('actual_steps')==steps
         and obs.get('actual_step_count')==455 and obs.get('checks',0)>0 and obs.get('window_samples',0)>0
         and obs.get('chrome_primary_samples',0)>0 and not obs.get('problems') and not obs.get('visible_owned_windows')
         and not obs.get('remaining_observed_processes') and len(obs.get('guard_events',[]))==1
         and obs['guard_events'][0].get('allowed') is True,'Browser full-suite proof differs')
    browser_reader=replay(RUNNER/'verify-radio-browser.py','--artifacts',a.browser/'artifacts')
    normal=native_check(a.native,'native',binary_hashes); forced=native_check(a.forced,'forced',binary_hashes)
    native_independent=RECEIPTS/'radio-v01111-actual-native-independent.json'
    need(native_independent.is_file() and not native_independent.is_symlink(),'Native independent receipt missing')
    native_reader=json.loads(subprocess.check_output([sys.executable,'-E','-B',str(KIT/'verify-native-actual.py'),
                        '--source',str(a.source),'--manifest',str(a.manifest),'--native-receipt',str(a.native),
                        '--forced-receipt',str(a.forced)]))
    need(native_reader==read(native_independent) and native_reader.get('status')=='PASS'
         and native_reader.get('qualification_eligible') is True,'Native independent reader differs')
    mb=read(a.motion_build/'build.json'); motion_build_seal(a.motion_build)
    need(mb.get('status')=='PASS' and tuple(mb.get(k) for k in ('candidate','tree','parent','manifest_sha256'))==IDENT
         and (a.motion_build/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(a.motion_build/'source-after.sha256').read_bytes()
         and sha(a.motion_build/'src/main.rs')==mb['motion_fixture_sha256']==sha(KIT/'direct-motion.rs')
         and (a.motion_build/'seed.Cargo.lock').read_bytes()==(a.source/'Cargo.lock').read_bytes(),'motion build differs')
    binary=Path(mb['motion_binary']).resolve(strict=True); binary_sha=mb['motion_binary_sha256']
    need(binary.is_relative_to(Path('/tmp/cargo-target').resolve()) and sha(binary)==binary_sha,'motion binary differs')
    guard=a.motion.with_name(a.motion.name+'-guard.json'); independent=a.motion.with_name(a.motion.name+'-independent.json')
    guard_data=read(guard)
    need(sha(KIT/'guard-direct-v01111.py')=='84ceb74f76002314dfd3cf74f94749b7e19e3c3db1d81a7d5b21d660aaf08bb1'
         and guard_data.get('observer_sha256')==RUNNER_HASHES['observer.py'],'motion observer or guard tool differs')
    motion_reader=replay(KIT/'verify-direct-motion.py','--out',a.motion,'--guard',guard,'--binary-sha256',binary_sha)
    need(motion_reader==read(independent) and motion_reader.get('guard_mode')=='strong','motion independent proof differs')
    spec=importlib.util.spec_from_file_location('gpu_helper',ROOT/'bottom-sheet-audit/stage-local.py');gpu=importlib.util.module_from_spec(spec);spec.loader.exec_module(gpu)
    gpu_result=gpu.verify_gpu(a.gpu,pin,a.pin,IDENT,a.source)
    private={sha(a.pin).encode()}; private.update(v.encode() for k,v in pin.items() if 'private' in k and isinstance(v,str) and len(v)>=8)
    for receipt in a.private_receipt: private.update(shared['private_values'](read(receipt)))
    need(all(private),'private scan inputs missing')
    reproduce=Path(__file__).with_name('REPRODUCE.md')
    need(sha(reproduce)=='40a785ae3f6d8296f45b4e1a74f0ebf1c41a74b45284afa508410dbf6e81ca3d','reproduction guide differs')
    out.mkdir(mode=0o700)
    copy(reproduce,out/'README.md')
    for name in ('browser-material-radio.json','browser-material-radio-forced.json','material-radio-contrast-forced.png','material-radio-contrast-normal.png','material-radio-compact-dark-rtl-200.png','material-radio-wide-focused.png','material-radio-wide-held.png','material-radio-wide-horizontal.png'):
        copy(a.browser/'artifacts'/name,out/'browser/artifacts'/name)
    for name in ('runner.log','invocation.json','headless-window-observation.json','inputs-after.json'): copy(a.browser/name,out/'browser'/name)
    (out/'browser/independent.json').write_text(json.dumps(browser_reader,indent=2)+'\n')
    for name in RUNNER_HASHES: copy(RUNNER/name,out/'verification/browser-runner'/name)
    for folder,shots,name in ((a.native,normal,'native'),(a.forced,forced,'forced')):
        copy_tree(folder,out/name,exclude={'SHA256SUMS'});copy(folder/'SHA256SUMS',out/name/'original-SHA256SUMS')
    copy(native_independent,out/'native/independent.json')
    for item in a.motion.iterdir():
        if item.is_file() and not item.is_symlink() and (item.suffix=='.png' or item.name=='report.json'): copy(item,out/'motion'/item.name)
    copy(guard,out/'motion/guard.json');copy(independent,out/'motion/independent.json')
    copy_tree(a.motion_build,out/'motion/build');copy_tree(a.build,out/'build');copy(a.manifest,out/'build/source.sha256')
    copy_tree(a.gpu,out/'gpu',exclude={'source-pin.json','SHA256SUMS'})
    for name in ('direct-motion.rs','guard-direct-v01111.py','verify-direct-motion.py','run-native-forced.py','verify-native-actual.py'): copy(KIT/name,out/'verification/radio-audit'/name)
    for name in MATRIX_HASHES: copy(ROOT/'carousel-audit/matrix'/name,out/'verification/carousel-audit/matrix'/name)
    copy(ROOT/'radio-qualification-run-native.py',out/'verification/radio-qualification-run-native.py')
    copy(Path(__file__).resolve(),out/'verification/stage-local.py')
    (out/'receipt.json').write_text(json.dumps({'status':'PASS','scope':'radio-button','source':{'commit':IDENT[0],'tree':IDENT[1],'parent':IDENT[2],'manifest_sha256':IDENT[3],'files':801},
        'material_steps':455,'browser_checks':obs['checks'],'native_screenshot_sets':len(normal),'forced_screenshot_sets':len(forced),
        'motion_frames':5,'gpu':gpu_result,'private_design':'saved before coding',
        'limits':['Browser touch is emulated.','Native forced colors use injected palettes, not OS notifications.','Physical touch and spoken accessibility were not established.']},indent=2)+'\n')
    for folder in ('browser','native','forced','motion','build','gpu','verification/browser-runner'): write_sums(out/folder)
    for item in (p for p in out.rglob('*') if p.is_file() and not p.is_symlink()):
        need(not any(v in item.relative_to(out).as_posix().encode() or v in item.read_bytes() for v in private),'private data found: '+str(item.relative_to(out)))
    write_sums(out); digest=verify_sums(out)
    print(json.dumps({'status':'PASS','scope':'radio-button','archive_sha256':digest,'out':str(out)}))

if __name__=='__main__': main()

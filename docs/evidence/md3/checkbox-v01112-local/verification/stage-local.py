#!/usr/bin/env python3
"""Stage only completed exact Checkbox v0.1.112 evidence; never launch runtime."""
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
KIT=ROOT/'checkbox-audit'
RECEIPTS=ROOT/'receipts'
if hashlib.sha256((ROOT/'snackbar-audit/stage-local.py').read_bytes()).hexdigest() != 'cc36fb793b9f6e8cea323d9efd91f54f9b3c6bf3705891d78ee1440edebcac91':
    raise ValueError('shared staging helpers differ')
shared=runpy.run_path(str(ROOT/'snackbar-audit/stage-local.py'))
need,sha,read,git=(shared[x] for x in ('need','sha','read','git'))
copy,copy_tree=shared['copy'],shared['copy_tree_files']
write_sums,verify_sums=shared['write_sums'],shared['verify_sums']
registry,replay=shared['registry'],shared['replay']
IDENT=('c43fa92e6cd37e133f279405bfa1d4f3688ddcb6','8a9e03d9927b221a5f0c51d61020298bad152d9a',
       '41d0836ab314ab1a945f0c83e301a46e27e83f5f','3fd18963d2b17ea185e9e2d1a73618af2a421ae78a0c47d87a7a8abb55c639bf')
RUNNER=KIT/'runner-exact-v01112'
RUNNER_HASHES={'pins.json':'2559944559f85f8e5883d407283160631393bfdecbb84efe6152d38e257921ed',
 'observer.py':'e3ad0e83d9c4f0527707ebd084346e60cdf39e8112c797fc421d8fe98ff2a69c',
 'run_browser.py':'2edf142485f2c053dcbede7dadf42569a67bec351715458bd3deaf5e5bebe3bc',
 'runtime_common.py':'235cc8b499e82dbe0d9fa8e2503506536da0ceae5dc5dc0cf7f4e220076b08f3',
 'png_reader.py':'33ac58b833575dd5290fb37d3380a86c9196824965a8f3cb6265d177e79da2a0','source.sha256':IDENT[3]}
TOOL_HASHES={'verify-browser.py':'53d84a1b6b86a6a31b2f99e928889e947cdba1fa3347e98272ca440f77dae14c',
 'run-native-forced.py':'32496e67c57a10f711dd329fe087fb0f8256c5c155df4ba901cc5992e113f776'}
MATRIX_HASHES={'tools/gallery_transport.py':'aeaca5176d9e11bf313c5281d053a2aa8f5efb86a70060258dab8ebff5c99166',
 'tools/native_runtime.py':'e5b67d8078473480037d519f46fed4d8e59db754d8663fa1fabcfbb3d5f71814',
 'tools/window_check.py':'fd0f0b651544fddabaa26e0df5995620fb427b43d001f85c70daa9773a713262',
 'tools/render_helpers.py':'96a64e486ead99d06279c4f1017f70a189f7b3c1ffe13030a99e21f7b8178254',
 'matrix.py':'4f81ec0d7aae1994261229103a6c2f63512fe99dce77e7beff08a52159f04b5b'}

def source_check(source,manifest,pin):
    need(tuple(pin[k] for k in ('candidate','tree','parent','manifest_sha256'))==IDENT and
         pin.get('scope')=='checkbox' and pin.get('version')=='0.1.112' and pin.get('source_files')==801
         and pin.get('material_steps')==455 and pin.get('runtime')=='NOT_RUN','preparation identity differs')
    need(git(source,'branch','--show-current')=='codex/checkbox-v01112' and
         git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==list(IDENT[:3])
         and not git(source,'status','--porcelain','--untracked-files=all'),'source not exact clean candidate')
    need(set(git(source,'diff','--name-only',IDENT[2],IDENT[0]).splitlines())=={'Cargo.toml','Cargo.lock'},'changed paths differ')
    need(all(sha(RUNNER/name)==value for name,value in RUNNER_HASHES.items()),'runner bytes differ')
    spec=importlib.util.spec_from_file_location('radio_runtime',RUNNER/'runtime_common.py')
    mod=importlib.util.module_from_spec(spec); spec.loader.exec_module(mod)
    verify_sums(RUNNER)
    info=mod.verify_source(source,manifest,IDENT[0],IDENT[1],IDENT[2],IDENT[3])
    pins=read(RUNNER/'pins.json'); need(pins['material_steps']==info['material_steps'] and len(info['material_steps'])==455,'ordered runner registry differs')
    return info['material_steps']

def native_check(folder,kind,binary_hashes,source_files=801):
    verify_sums(folder); report=read(folder/'report.json'); pin=report['pins']
    need(report.get('status')=='PASS' and tuple(pin.get(k) for k in ('commit','tree','parent','source_manifest_sha256'))==IDENT
         and pin.get('source_files')==source_files and (pin.get('gallery_sha256'),pin.get('cli_sha256'))==binary_hashes,'Native source or binary differs')
    cases=report['cases'] if kind=='native' else report['profiles']
    expected={'wide-light-ltr','compact-dark-rtl-200'}
    if kind=='native': need(len(cases)==2 and {c['profile'] for c in cases}==expected,'Native profiles differ')
    else: need(len(cases)==4 and {(c['profile'],c['variant']) for c in cases}=={(x,y) for x in expected for y in ('field-pair','radio-selected-pair')},'Forced profiles differ')
    shots=[]
    for case in cases:
        need(case.get('process_exited') is True and case.get('window_samples') and not case.get('window_errors')
             and all(type(v) in (int,float) and v==0 for v in case['window_samples']),'Native guard differs')
        folder_name=case['profile'] if kind=='native' else case['profile']+'-'+case['variant']
        if kind=='native':
            caps=case['captures']
            if case['profile']=='wide-light-ltr':
                need(set(caps)=={'mixed_focused','space_checked','enter_unchecked'} and all(caps[k]['focus']=='checkbox-demo-all' for k in caps),'wide captures/focus differs')
                rows=case['initial_rows']; need(rows['checkbox-demo-all']['mixed'] is True and rows['checkbox-demo-locked']['disabled'] is True and rows['checkbox-demo-consent']['invalid'] is True and rows['checkbox-demo-consent']['description_text_node']=='請勾選後再繼續。' and case['after_space']['checkbox-demo-all']['checked'] is True and case['after_space']['checkbox-demo-all']['mixed'] is False and case['after_enter']['checkbox-demo-all']['checked'] is False, 'wide semantics differ')
                captures=[caps[k]['screenshot'] for k in caps]
            else:
                need(case['viewport']==[320,960] and case['rtl'] is True and case['dark'] is True and case['text_scale']==2 and caps['consent_error']['focus']=='checkbox-demo-consent','compact profile differs')
                errors=caps['error_values']; need(set(errors)=={'checkbox-error-unchecked','checkbox-error-checked','checkbox-error-mixed'},'error captures differ')
                need(all(errors[k]['focus']==k for k in errors),'error focus differs')
                rows=case['error_rows']; need(all(rows[k]['role']=='Checkbox' and rows[k]['invalid'] is True and rows[k]['described_by_text']==k+'-hint' for k in errors), 'error semantics differ')
                need(rows['checkbox-error-unchecked']['checked'] is False and rows['checkbox-error-checked']['checked'] is True and rows['checkbox-error-mixed']['mixed'] is True, 'error values differ')
                captures=[caps['consent_error']['screenshot']]+[errors[k]['screenshot'] for k in sorted(errors)]
            for shot in captures:
                trans=shot['transport_pngs']; need(set(trans)=={'Page.screenshot','CLI','MCP'},'transport set differs')
                for item in trans.values():
                    path=folder/folder_name/item['name']; need(path.is_file() and not path.is_symlink() and item['sha256']==shot['sha256']==sha(path),'Native PNG parity differs')
                shots.append((folder_name,shot['name']))
        else:
            need(case['status']=='PASS' and len(case['captures'])==5 and len(case['window_samples'])>0,'forced profile differs')
            need(set(c['name'] for c in case['captures'])=={'mixed-focused.png','space-checked.png','checkbox-error-unchecked.png','checkbox-error-checked.png','checkbox-error-mixed.png'},'forced capture set differs')
            need(case['error_navigation'] is None, 'forced error navigation failed')
            raw=read(folder/folder_name/case['raw_index']); need(raw['error_navigation'] is None and len(raw['captures'])==5 and raw['captures'][0]['focus']=='checkbox-demo-all' and raw['captures'][1]['focus']=='checkbox-demo-all' and all(r['focus']==r['name'][:-4] for r in raw['captures'][2:]), 'forced recorded focus differs')
            for shot in case['captures']:
                trans=shot['transport_pngs']; hashes=shot['sha256']; need(set(trans)==set(hashes)=={'Page.screenshot','CLI','MCP'} and len(set(hashes.values()))==1,'forced transport differs')
                for method,name in trans.items():
                    path=folder/folder_name/name; need(path.is_file() and not path.is_symlink() and sha(path)==hashes[method],'forced PNG parity differs')
                shots.append((folder_name,shot['name']))
    need(len(shots)==(7 if kind=='native' else 20),'Native capture count differs')
    return shots

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('source','pin','manifest','build','build-root','browser','native','forced','gpu','out'):
        p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--private-receipt',type=Path,action='append',required=True,help='private design receipt to scan, never copied')
    a=p.parse_args()
    for name in ('source','pin','manifest','build','build_root','browser','native','forced','gpu'):
        setattr(a,name,getattr(a,name).resolve(strict=True))
    a.private_receipt=[x.resolve(strict=True) for x in a.private_receipt]
    expected={'source':'checkbox-v01112-actual','pin':'checkbox-v01112-actual-preparation.json','manifest':'checkbox-v01112-actual-source.sha256',
              'build':'checkbox-v01112-actual-build','browser':'checkbox-v01112-actual-browser','native':'checkbox-v01112-actual-native',
              'forced':'checkbox-native-forced-v01112-actual','gpu':'checkbox-v01112-actual-gpu'}
    need(all(getattr(a,k).name==v for k,v in expected.items()),'only exact actual evidence names are accepted')
    need(a.source.parent==ROOT and all(getattr(a,k).parent==RECEIPTS for k in expected if k!='source'),'input outside durable receipts')
    out=a.out.resolve(); need(out.parent==RECEIPTS and out.name.startswith('checkbox-v01112-local-') and not out.exists(),'output must be a fresh Checkbox receipt')
    pin=read(a.pin); steps=source_check(a.source,a.manifest,pin)
    need(all(sha(KIT/name)==digest for name,digest in TOOL_HASHES.items())
         and all(sha(ROOT/'carousel-audit/matrix'/name)==digest for name,digest in MATRIX_HASHES.items())
         and sha(ROOT/'checkbox-qualification-run-native.py')=='1eb45f735257fec92ebee5c68dbf08149689ee31a416abd4b60e6ec91b91c10b'
         and sha(ROOT/'bottom-sheet-audit/stage-local.py')=='a18b82fef1efb8ba6321b8c5fdf9858094e196e666ab7a4906b161d93225421d',
         'verification tools differ')
    need(all(x.parent==RECEIPTS and x.is_file() and not x.is_symlink() for x in a.private_receipt)
         and pin.get('private_design_readback_sha256') in {sha(x) for x in a.private_receipt} and {x.name for x in a.private_receipt}=={'stitch-checkbox-v01112-preflight-read.json','stitch-checkbox-native-palette-live-saved.json','stitch-checkbox-native-palette-live-read.json'},
         'private saved design and live readback receipts differ')
    need((a.build/'source-before.sha256').read_bytes()==a.manifest.read_bytes()==(a.build/'source-after.sha256').read_bytes(),'stock source snapshots differ')
    shared['verify_named_manifest'](a.build,'build-receipt.sha256')
    build=read(a.build/'build.json'); need(build.get('status')=='PASS' and build.get('mode')=='stock'
         and build.get('version')=='0.1.112' and build.get('source_files')==801 and build.get('material_steps')==455
         and tuple(build.get(k) for k in ('candidate','tree','parent','manifest_sha256'))==IDENT,'stock build receipt differs')
    spec=importlib.util.spec_from_file_location('radio_runtime',RUNNER/'runtime_common.py'); runtime=importlib.util.module_from_spec(spec);spec.loader.exec_module(runtime)
    stock=a.build_root.resolve(strict=True)
    need(stock==Path('/tmp/cargo-target/surface-checkbox-v01112-actual/checkbox-v01112-actual-build').resolve(),'stock build root differs')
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
    browser_reader=replay(KIT/'verify-browser.py','--artifacts',a.browser/'artifacts','--adapter','metal')
    normal=native_check(a.native,'native',binary_hashes); forced=native_check(a.forced,'forced',binary_hashes)
    spec=importlib.util.spec_from_file_location('gpu_helper',ROOT/'bottom-sheet-audit/stage-local.py');gpu=importlib.util.module_from_spec(spec);spec.loader.exec_module(gpu)
    gpu_result=gpu.verify_gpu(a.gpu,pin,a.pin,IDENT,a.source)
    private={sha(a.pin).encode()}; private.update(v.encode() for k,v in pin.items() if 'private' in k and isinstance(v,str) and len(v)>=8)
    for receipt in a.private_receipt: private.update(shared['private_values'](read(receipt)))
    need(all(private),'private scan inputs missing')
    reproduce=Path(__file__).with_name('REPRODUCE.md')
    need(sha(reproduce)=='1d4957b709f2c1c393c8ad0bad8eb5e2ac8a21ef4b96581e6f233b5b36a70833','reproduction guide differs')
    out.mkdir(mode=0o700)
    copy(reproduce,out/'README.md')
    for name in ('browser-material-checkbox.json','browser-material-checkbox-forced.json','browser-material-checkbox-error-variants.json','material-checkbox-wide-focused.png','material-checkbox-wide-held.png','material-checkbox-compact-invalid.png','material-checkbox-compact-resolved.png','material-checkbox-contrast-normal.png','material-checkbox-forced.png','material-checkbox-errors-wide-light.png','material-checkbox-errors-compact-dark-rtl-200.png'):
        copy(a.browser/'artifacts'/name,out/'browser/artifacts'/name)
    for name in ('runner.log','invocation.json','headless-window-observation.json','inputs-after.json'): copy(a.browser/name,out/'browser'/name)
    (out/'browser/independent.json').write_text(json.dumps(browser_reader,indent=2)+'\n')
    for name in RUNNER_HASHES: copy(RUNNER/name,out/'verification/browser-runner'/name)
    for folder,shots,name in ((a.native,normal,'native'),(a.forced,forced,'forced')):
        copy_tree(folder,out/name,exclude={'SHA256SUMS'});copy(folder/'SHA256SUMS',out/name/'original-SHA256SUMS')
    copy_tree(a.build,out/'build');copy(a.manifest,out/'build/source.sha256')
    copy_tree(a.gpu,out/'gpu',exclude={'source-pin.json','SHA256SUMS'})
    for name in TOOL_HASHES: copy(KIT/name,out/'verification/checkbox-audit'/name)
    for name in MATRIX_HASHES: copy(ROOT/'carousel-audit/matrix'/name,out/'verification/carousel-audit/matrix'/name)
    copy(ROOT/'checkbox-qualification-run-native.py',out/'verification/checkbox-qualification-run-native.py')
    copy(Path(__file__).resolve(),out/'verification/stage-local.py')
    (out/'receipt.json').write_text(json.dumps({'status':'PASS','scope':'checkbox','source':{'commit':IDENT[0],'tree':IDENT[1],'parent':IDENT[2],'manifest_sha256':IDENT[3],'files':801},
        'material_steps':455,'browser_checks':obs['checks'],'native_screenshot_sets':len(normal),'forced_screenshot_sets':len(forced),
        'motion_scope':'existing workspace Runtime/display-list timeline tests; no direct motion fixture','gpu':gpu_result,'private_design':'saved before coding',
        'limits':['Browser touch is emulated.','Native forced colors use injected palettes, not OS notifications.','Physical touch and spoken accessibility were not established.']},indent=2)+'\n')
    for folder in ('browser','native','forced','build','gpu','verification/browser-runner'): write_sums(out/folder)
    for item in (p for p in out.rglob('*') if p.is_file() and not p.is_symlink()):
        need(not any(v in item.relative_to(out).as_posix().encode() or v in item.read_bytes() for v in private),'private data found: '+str(item.relative_to(out)))
    write_sums(out); digest=verify_sums(out)
    print(json.dumps({'status':'PASS','scope':'checkbox','archive_sha256':digest,'out':str(out)}))

if __name__=='__main__': main()

#!/usr/bin/env python3
"""Stage and independently read back portable q107 Extended FAB ripple evidence."""
import argparse, hashlib, json, os, re, runpy, shutil, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath
TMP=Path('/tmp').resolve(); ROOT=Path(__file__).resolve().parent
Q107='d3ba601f0b12c6372347efae56d51e9581628687'; TREE='c1315d72519ad5c2e4578e58e7b7718ce5ce5b4a'
MANIFEST='319235d9260f2e6760cedcde70b5a86570e44e1b08195956258f2de639b41350'; FILES=726
CONTROLLER='f2f0d30a5082e354c825b51c3e2ad5328b36f282ed2bedee41dc171272b87bee'
BASE='32c2dab4729ae142cae8d998462b7ffe6cb14859'; BASE_TREE='6f90f8e4237e443173ef2914a780851c26061d80'
BASE_MANIFEST='033a664471ed8b8ace146c7621882a04620dc3c269d1841fed763442fff6e38b'; BASE_FILES=726
BASE_PACKAGE_SHA='e90c2ddb9926e67577b67a7b1b929993bb7bd4a3bcc60fd48437d3a8dedbbb17'
BASE_URL='https://github.com/faberline/surface/tree/3cab95486ceeee764e0763f1f25351149e170665/docs/evidence/md3/card-ripple-v01106-runtime'
STEPS=[str(i) for i in range(1,424) if i!=23]; RECEIPT='verified-extended-fab-ripple-stock.json'
RIPPLE_REPORT='browser-material-extended-fab-ripple.json'
PHASES=('baseline','early','held','cancelled','reduced-baseline','reduced-pressed')
PREFIX='material-extended-fab-ripple-compact-dark-rtl-200-'
FOCUSED={
 'lowered_shadows_follow_interaction_and_disabled_stays_flat',
 'fading_label_is_clipped_to_the_face_during_a_width_change',
 'pointer_keyboard_and_accessibility_use_one_action_with_exact_feedback',
 'compact_large_fab_contains_the_wrapped_chinese_label_and_icon',
 'collapse_keeps_identity_and_hidden_exit_cannot_take_input',
 'exact_size_and_palette_tokens_in_light_and_dark',
}
HEX=re.compile(r'^[0-9a-f]{64}$')
def need(ok,msg):
    if not ok: raise ValueError(msg)
def sha(p):
    with Path(p).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def data(p):return json.loads(Path(p).read_text())
def git(repo,*args):return subprocess.check_output(['git','-C',str(repo),*args],text=True,env=dict(os.environ,GIT_OPTIONAL_LOCKS='0')).strip()
def rows(p,sorted_required=True):
    out={}; names=[]
    for line in Path(p).read_text().splitlines():
        h,n=line.split('  ',1); q=PurePosixPath(n)
        need(HEX.fullmatch(h) and not q.is_absolute() and '..' not in q.parts and q.as_posix()==n and n not in out,'bad manifest row '+n)
        out[n]=h; names.append(n)
    need(names and (not sorted_required or names==sorted(names)),'manifest is empty or unsorted'); return out
def verify_files(root,manifest):
    root=Path(root).resolve(strict=True)
    for n,h in manifest.items():
        p=root/n; need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root) and sha(p)==h,'file differs: '+str(p))
def cp(a,b):
    b=Path(b);b.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(a,b)
def base_check(package,seal,url):
    package=package.resolve(strict=True);need(seal==BASE_PACKAGE_SHA and url==BASE_URL,'q106 accepted package seal or immutable URL differs')
    need(sha(package/'SHA256SUMS')==seal,'q106 package seal differs');idx=rows(package/'SHA256SUMS');verify_files(package,idx)
    need(idx.get('source/source.sha256')==BASE_MANIFEST,'q106 index lacks accepted source manifest')
    pins=data(package/'pins.json')['source']
    need((pins['commit'],pins['tree'],pins['files'],pins['manifest_sha256'])==(BASE,BASE_TREE,BASE_FILES,BASE_MANIFEST),'q106 source pins differ')
    tool=package/'card_evidence.py';need(tool.is_file(),'q106 portable verifier is missing')
    proc=subprocess.run([sys.executable,'-E','-B',str(tool),'verify','--out',str(package),'--seal',seal],check=True,capture_output=True,text=True)
    result=json.loads(proc.stdout);need(result,'q106 readback returned no result')
    return {'package_sha256':seal,'evidence_url':url,'source_commit':BASE,'source_tree':BASE_TREE,'source_files':BASE_FILES,'source_manifest_sha256':BASE_MANIFEST,'recursive_verifier_sha256':sha(tool),'recursive_readback':result,'recursive_readback_sha256':hashlib.sha256(json.dumps(result,sort_keys=True).encode()).hexdigest(),'index_sha256':sha(package/'SHA256SUMS')}
def source_check(root,manifest_path):
    r=rows(manifest_path);need(sha(manifest_path)==MANIFEST and len(r)==FILES,'q107 source manifest differs')
    repo=root/'surface';commit,tree=git(repo,'rev-parse','HEAD','HEAD^{tree}').splitlines()
    need((commit,tree)==(Q107,TREE) and not git(repo,'--no-optional-locks','status','--porcelain'),'q107 source is not exact clean R3 candidate')
    verify_files(repo,r);need(git(repo,'merge-base','--is-ancestor',BASE,Q107)=='','q106 base is not ancestor')
    return r
def browser_check(kit,config,run,original):
    kit=kit.resolve(strict=True);tool_rows=rows(kit/'TEMPLATES.sha256',False);verify_files(kit,tool_rows)
    sys.path.insert(0,str(kit));m=runpy.run_path(str(kit/'browser.py'))
    pins=m['inputs'](argparse.Namespace(config=config,config_sha256=sha(config)))
    need((pins['source_commit'],pins['source_tree'],pins['source_sha256'],pins['source_files'])==(Q107,TREE,MANIFEST,FILES),'Browser source pins differ')
    result=m['verify_run'](run,data(run/'headless-window-observation.json'),pins,original)
    need(data(run/RECEIPT)==json.loads(json.dumps(result)) and result['material_steps']==422 and result['extended_fab_ripple'] and result['card_ripple'],'stock Browser Extended FAB evidence is missing')
    report=data(run/'artifacts'/RIPPLE_REPORT)
    need(report['browser']==result['browser'] and report['profile']=='compact-dark-rtl-200' and report['errors']==[],'Extended FAB ripple report differs')
    expected={f'{PREFIX}{phase}.png' for phase in PHASES}
    need({p.name for p in (run/'artifacts').glob(PREFIX+'*.png')}==expected,'six original Extended FAB ripple PNGs differ')
    return result,tool_rows

def native_captures(report):
    desktop=report['desktop']; compact=report['compact']
    captures=list(desktop['palette_images'])+[desktop['lowered'],desktop['actions']['focus_shot'],desktop['actions']['hide_shot'],compact['expanded_image'],compact['collapsed_image'],compact['text_only_image']]
    return captures
def native_check(run,toolkit,binary_manifest):
    verify_files(toolkit,rows(toolkit/'TEMPLATES.sha256',False));manifest=rows(binary_manifest)
    need(set(manifest)=={'surface-devtools','surface-material-gallery'},'native binary manifest inventory differs')
    need((run/'native-binaries.sha256').read_bytes()==Path(binary_manifest).read_bytes(),'native run binary manifest differs')
    sums=rows(run/'SHA256SUMS');verify_files(run,sums);need((run/'compare.log').is_file() and (run/'compare.log').stat().st_size==0,'native repeats are not byte-identical')
    source=run/'source.sha256';need(sha(source)==MANIFEST,'native run source manifest differs')
    captures_by_run=[]
    for repeat in ('first','second'):
        folder=run/repeat;report=data(folder/'native-extended-fab-report.json')
        need(report['source_manifest_sha256']==MANIFEST and report['headless_renderer']=='WGPU native macOS','native report source or renderer differs')
        need(report['gallery_sha256']==manifest['surface-material-gallery'] and report['cli_sha256']==manifest['surface-devtools'],'native report binary hashes differ')
        for profile in ('desktop','compact'):
            window=report[profile]['onscreen_windows'];need(window=={'before':0,'after':0} and report[profile]['process_reaped'],'native window or process cleanup proof differs')
        captures=native_captures(report);need(len(captures)==18,'expected 18 native capture poses per repeat')
        names=set()
        for capture in captures:
            name=capture['file'];need(name not in names and capture['transport_parity'] is True,'native transport parity or unique image name missing');names.add(name)
            image=folder/name;need(image.is_file() and sha(image)==capture['sha256'],'native original PNG hash differs')
        actual={p.name for p in folder.glob('*.png')};need(actual==names,'native PNG inventory differs')
        captures_by_run.append(names)
    need(captures_by_run[0]==captures_by_run[1],'native repeat capture names differ')
    return {'repeats':2,'capture_poses_per_repeat':18,'canonical_pngs':36,'three_transport_byte_parity':'passed per report','visible_windows':0,'focus_and_disabled':'passed','repeat_comparison':'byte-identical'}
def build_check(build,bcfg,check_script):
    need((build/'BUILD-COMPLETE').is_file(),'q107 stock build is incomplete')
    need((build/'BUILD-COMPLETE').read_text().splitlines()==[TREE,MANIFEST],'build source marker differs')
    need((build/'source-before.log').read_bytes()==(build/'source-after.log').read_bytes(),'source changed during build')
    stock=rows(build/'stock.sha256');native=rows(build/'native/SHA256SUMS');gpu=rows(build/'gpu.sha256');verify_files(build/'gpu',gpu)
    need(sha(build/'stock.sha256')==data(bcfg)['build_sha256'],'Browser stock manifest differs')
    need(native.keys()=={'surface-devtools','surface-material-gallery'},'native binary manifest inventory differs')
    checks=(build/'check.log').read_text(errors='replace');results=re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',checks,re.M)
    need(results and all(s=='ok' and failed=='0' for s,_,failed,_ in results),'workspace test suites missing or failed')
    script=Path(check_script).read_text();need(len(re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',script,re.M))==3,'source check script lacks three Wasm checks')
    need('test consumer_contract_compiles ... ok' in checks and len(re.findall(r"Finished `dev` profile",checks))>=3,'workspace Wasm/consumer evidence is missing')
    focused=(build/'extended-fab-tests.log').read_text(errors='replace');seen=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',focused,re.M))
    need(seen==FOCUSED,'six focused Extended FAB tests did not pass')
    for name,count,filtered in (('offscreen.log',16,8),('text-selection.log',2,0)):
        log=(build/'gpu'/name).read_text(errors='replace');found=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        need('backend: Metal' in log and len(found)==count and f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out;' in log,'Metal original differs: '+name)
    need({p.name for p in (build/'gpu').glob('*.log')}=={'offscreen.log','text-selection.log'},'unexpected Metal log inventory')
    return {'workspace_test_binaries':len(results),'wasm_checks':3,'focused_tests':sorted(seen),'metal_tests':18,'native_binaries':2}
def verify_package(out,seal):
    out=Path(out).resolve(strict=True);idx=out/'SHA256SUMS';need(sha(idx)==seal,'package seal differs');expected=rows(idx)
    actual={p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file() and p!=idx};need(actual==set(expected),'package file inventory differs');verify_files(out,expected)
    pins=data(out/'pins.json');need((pins['source']['commit'],pins['source']['tree'],pins['source']['manifest_sha256'])==(Q107,TREE,MANIFEST),'q107 package pins differ')
    need(pins['controller']['manifest_sha256']==CONTROLLER and sha(out/'controller/task/CONTROLLER-r3.sha256')==CONTROLLER,'q107 controller seal differs')
    task=out/'controller/task'; controller_manifest=task/'CONTROLLER-r3.sha256'; controller_rows=rows(controller_manifest,False)
    verify_files(task,controller_rows)
    need({p.name for p in task.iterdir() if p.is_file()}==set(controller_rows)|{'CONTROLLER-r3.sha256'},'controller task archive inventory differs')
    template_dir=out/'controller'; template_rows=rows(template_dir/'TEMPLATES.sha256',False); verify_files(template_dir,template_rows)
    need({p.name for p in template_dir.iterdir() if p.is_file()}==set(template_rows)|{'TEMPLATES.sha256'},'controller template archive inventory differs')
    base=data(out/'base/q106-reference.json');need((base['source_commit'],base['source_tree'],base['source_files'],base['source_manifest_sha256'])==(BASE,BASE_TREE,BASE_FILES,BASE_MANIFEST),'q106 base pointer differs')
    need(base['package_sha256']==BASE_PACKAGE_SHA and base['evidence_url']==BASE_URL and sha(out/'base/q106-source.sha256')==BASE_MANIFEST and sha(out/'base/q106-SHA256SUMS')==BASE_PACKAGE_SHA,'q106 source/index pointer differs')
    need(rows(out/'base/q106-SHA256SUMS').get('source/source.sha256')==BASE_MANIFEST,'q106 archived index points to another manifest')
    need(base['recursive_readback_sha256']==hashlib.sha256(json.dumps(base['recursive_readback'],sort_keys=True).encode()).hexdigest(),'q106 readback digest differs')
    source=out/'source';manifest=rows(source/'source.sha256');need(len(manifest)==FILES and sha(source/'source.sha256')==MANIFEST and sha(source/'forward.patch')==pins['source']['patch_sha256'],'q107 source manifest/patch differs')
    build=out/'build';bcfg=out/'browser/config.json';bkit=out/'browser/tools';br=out/'browser/run';nr=out/'native/run'
    with tempfile.TemporaryDirectory(prefix='surface-md3-q107-offline-',dir=TMP) as td:
        repo=Path(td)/'repo';subprocess.run(['git','clone','--quiet','--no-checkout',str(source/'source.bundle'),str(repo)],check=True,capture_output=True,text=True)
        need(git(repo,'rev-parse',Q107)==Q107,'q107 bundle commit missing');git(repo,'switch','--quiet','--detach',Q107)
        need(git(repo,'rev-parse','HEAD^{tree}')==TREE and set(git(repo,'ls-files').splitlines())==set(manifest),'q107 bundle tree or file list differs');verify_files(repo,manifest)
        need(sha(repo/'scripts/check.sh')==sha(build/'workspace-check.sh'),'workspace check script differs from source')
        git(repo,'switch','--quiet','--detach',BASE);need(git(repo,'rev-parse','HEAD^{tree}')==BASE_TREE,'q106 base tree differs')
        git(repo,'apply','--index',str(source/'forward.patch'));need(git(repo,'write-tree')==TREE,'q107 patch replay differs')
    need(sha(bcfg)==pins['browser']['config_sha256'],'Browser config digest differs')
    build_result=build_check(build,bcfg,build/'workspace-check.sh');need(sha(build/'native/SHA256SUMS')==pins['build']['native_manifest_sha256'],'native manifest pin differs')
    verify_files(bkit,rows(bkit/'TEMPLATES.sha256',False));sys.path.insert(0,str(bkit));bm=runpy.run_path(str(bkit/'browser.py'))
    inputs=data(br/'invocation.json')['inputs'];need(inputs==data(br/'inputs-after.json'),'Browser inputs changed during run')
    need((inputs['source_commit'],inputs['source_tree'],inputs['source_sha256'],inputs['source_files'],inputs['config_sha256'])==(Q107,TREE,MANIFEST,FILES,sha(bcfg)),'archived Browser source/config pins differ')
    browser_result=bm['verify_run'](br,data(br/'headless-window-observation.json'),inputs,Path(pins['browser']['original_run']))
    need(data(br/RECEIPT)==json.loads(json.dumps(browser_result)) and browser_result['material_steps']==422 and browser_result['extended_fab_ripple'],'archived Browser evidence differs')
    native_result=native_check(nr,out/'native/tools',build/'native/SHA256SUMS')
    return {'files':len(expected),'seal':seal,'source_replay':'passed','base':base,'browser_steps':422,'browser_checks':browser_result['checks'],'extended_fab_ripple':browser_result['extended_fab_ripple'],'native':native_result,'build':build_result}
def stage(a):
    root=a.task_root.resolve(strict=True);out=a.out.resolve();need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),'inputs and fresh output must stay under /tmp')
    src=root/'surface';manifest_path=root/f'source-q107-{a.revision}.sha256';source_rows=source_check(root,manifest_path)
    base=base_check(a.q106_package,a.q106_package_sha256,a.q106_evidence_url)
    bkit=Path((root/'browser-stock-path').read_text().strip()).resolve(strict=True);nkit=Path((root/'native-kit-path').read_text().strip()).resolve(strict=True)
    bcfg=a.browser_config.resolve(strict=True);br=a.browser_run.resolve(strict=True);nr=a.native_run.resolve(strict=True);original=a.original_run.resolve(strict=True)
    browser_result,btools=browser_check(bkit,bcfg,br,original)
    build=root/f'build-{a.revision}';build_result=build_check(build,bcfg,src/'scripts/check.sh');native_result=native_check(nr,nkit,build/'native/SHA256SUMS')
    controller_file=root/f'CONTROLLER-{a.controller_revision}.sha256';need(sha(controller_file)==CONTROLLER,'q107 controller manifest seal differs');controller_rows=rows(controller_file,False);verify_files(root,controller_rows)
    template_rows=rows(ROOT/'TEMPLATES.sha256',False);verify_files(ROOT,template_rows)
    with tempfile.TemporaryDirectory(prefix='surface-md3-q107-package-',dir=TMP) as td:
        p=Path(td)/'package';(p/'source').mkdir(parents=True);git(src,'bundle','create',str(p/'source/source.bundle'),'HEAD')
        patch=subprocess.check_output(['git','-C',str(src),'diff','--binary','--full-index',BASE,Q107]);(p/'source/forward.patch').write_bytes(patch);cp(manifest_path,p/'source/source.sha256')
        (p/'base').mkdir();(p/'base/q106-reference.json').write_text(json.dumps(base,indent=2,sort_keys=True)+'\n');cp(a.q106_package/'source/source.sha256',p/'base/q106-source.sha256');cp(a.q106_package/'SHA256SUMS',p/'base/q106-SHA256SUMS')
        (p/'build').mkdir()
        for n in ('BUILD-COMPLETE','source-before.log','source-after.log','stock.sha256','check.log','native.log','web.log','extended-fab-tests.log'):cp(build/n,p/'build'/n)
        for n in ('fmt.log','native-check.log','wasm-check.log'):
            if (build/n).is_file():cp(build/n,p/'build'/n)
        cp(src/'scripts/check.sh',p/'build/workspace-check.sh');cp(build/'native/SHA256SUMS',p/'build/native/SHA256SUMS');cp(build/'gpu.sha256',p/'build/gpu.sha256');shutil.copytree(build/'gpu',p/'build/gpu')
        (p/'browser').mkdir();cp(bcfg,p/'browser/config.json');(p/'browser/tools').mkdir()
        for n in btools:cp(bkit/n,p/'browser/tools'/n)
        cp(bkit/'TEMPLATES.sha256',p/'browser/tools/TEMPLATES.sha256');(p/'browser/run').mkdir()
        for n in ('invocation.json','inputs-after.json','headless-window-observation.json','runner.log',RECEIPT):cp(br/n,p/'browser/run'/n)
        shutil.copytree(br/'artifacts',p/'browser/run/artifacts');shutil.copytree(br/'guard-ledger',p/'browser/run/guard-ledger')
        (p/'native').mkdir();(p/'native/tools').mkdir()
        for n in rows(nkit/'TEMPLATES.sha256',False):cp(nkit/n,p/'native/tools'/n)
        cp(nkit/'TEMPLATES.sha256',p/'native/tools/TEMPLATES.sha256');shutil.copytree(nr,p/'native/run')
        (p/'pins.json').write_text(json.dumps({'source':{'commit':Q107,'tree':TREE,'files':FILES,'manifest_sha256':MANIFEST,'base_commit':BASE,'base_tree':BASE_TREE,'base_manifest_sha256':BASE_MANIFEST,'patch_sha256':sha(p/'source/forward.patch')},'base':base,'build':{'result':build_result,'stock_manifest_sha256':sha(build/'stock.sha256'),'native_manifest_sha256':sha(build/'native/SHA256SUMS'),'gpu_manifest_sha256':sha(build/'gpu.sha256')},'browser':{'config_sha256':sha(bcfg),'original_run':str(original),'result':browser_result},'native':{'result':native_result},'controller':{'manifest_sha256':CONTROLLER}},indent=2,sort_keys=True)+'\n')
        cp(manifest_path,p/'source/source.sha256');cp(Path(__file__),p/'extended_fab_evidence.py');cp(ROOT/'README.md',p/'README.md');(p/'controller').mkdir();cp(ROOT/'TEMPLATES.sha256',p/'controller/TEMPLATES.sha256');cp(Path(__file__),p/'controller/extended_fab_evidence.py');cp(ROOT/'README.md',p/'controller/README.md');(p/'controller/task').mkdir();cp(controller_file,p/'controller/task/CONTROLLER-r3.sha256')
        for name in controller_rows:cp(root/name,p/'controller/task'/name)
        cp(ROOT/'requirements.txt',p/'controller/requirements.txt')
        files=sorted((x for x in p.rglob('*') if x.is_file()),key=lambda x:x.relative_to(p).as_posix());(p/'SHA256SUMS').write_text(''.join(f'{sha(x)}  {x.relative_to(p).as_posix()}\n' for x in files));seal=sha(p/'SHA256SUMS');verify_package(p,seal);os.replace(p,out)
    return {'package':str(out),'seal':seal,'browser_steps':422,'browser_checks':browser_result['checks'],'native':native_result,'build':build_result}
def main():
    ap=argparse.ArgumentParser();sp=ap.add_subparsers(dest='cmd',required=True);s=sp.add_parser('stage')
    string={'revision','controller-revision','q106-package-sha256','q106-evidence-url'}
    for n in ('task-root','revision','controller-revision','q106-package','q106-package-sha256','q106-evidence-url','browser-config','browser-run','native-run','original-run','out'):
        s.add_argument('--'+n,required=True,type=Path if n not in string else str)
    v=sp.add_parser('verify');v.add_argument('--out',required=True,type=Path);v.add_argument('--seal',required=True)
    a=ap.parse_args();print(json.dumps(stage(a) if a.cmd=='stage' else verify_package(a.out,a.seal),indent=2,ensure_ascii=False))
if __name__=='__main__':main()

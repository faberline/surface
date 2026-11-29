#!/usr/bin/env python3
"""Stage and read back portable q106 Card press-ripple evidence."""
import argparse, hashlib, json, os, re, runpy, shutil, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath
TMP=Path('/tmp').resolve(); ROOT=Path(__file__).resolve().parent
Q106='32c2dab4729ae142cae8d998462b7ffe6cb14859'; TREE='6f90f8e4237e443173ef2914a780851c26061d80'
MANIFEST='033a664471ed8b8ace146c7621882a04620dc3c269d1841fed763442fff6e38b'; FILES=726
CONTROLLER='1e9f667bc34c8d0cbef43e1fa88a1b4cc6d82e9aa47f25a72fa9da11b370a290'
BASE='2937b0030d191330b88fbbf44952d74244e53193'; BASE_TREE='4bc1dc327af4b8e3a6e7d124f519ec08586c0b23'
BASE_FILES=726; BASE_MANIFEST='1d4f52a28e1f08dcc373f84d6892af9622beb3ae449eef6b8e9886d978271dfc'
BASE_PACKAGE_SHA='378e36f05f5e832aad072f94ccb1ec2a77484ddf98076559b6afc43616fb837c'
BASE_URL='https://github.com/faberline/surface/tree/b35eec9144f6fd14282a129f6c793c059cdbf21c/docs/evidence/md3/tabs-offscreen-v01105-runtime'
BASE_COVERAGE='https://github.com/faberline/surface/tree/a4143a2754d48d718ec7dafc88a967f4f58ef60e/docs/evidence/md3/tabs-offscreen-v01105-coverage'
STEPS=[str(i) for i in range(1,423) if i!=23]; RECEIPT='verified-card-ripple-stock.json'
HEX=re.compile(r'^[0-9a-f]{64}$'); URL=re.compile(r'^https://github\.com/faberline/surface/tree/([0-9a-f]{40})/docs/evidence/.+$')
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
    package=package.resolve(strict=True); need(seal==BASE_PACKAGE_SHA and url==BASE_URL,'q105 accepted package seal or immutable URL differs')
    need(sha(package/'SHA256SUMS')==seal,'q105 package seal differs')
    idx=rows(package/'SHA256SUMS'); verify_files(package,idx)
    need(idx.get('source/source.sha256')==BASE_MANIFEST,'q105 index lacks exact accepted source manifest')
    pins=data(package/'pins.json')['source']
    need((pins['commit'],pins['tree'],pins['files'],pins['manifest_sha256'])==(BASE,BASE_TREE,BASE_FILES,BASE_MANIFEST),'q105 source pins differ')
    need(URL.fullmatch(url or '') is not None,'q105 evidence URL must be immutable GitHub tree URL')
    tool=package/'tabs_ax_evidence.py'; need(tool.is_file(),'q105 portable verifier absent')
    proc=subprocess.run([sys.executable,'-E','-B',str(tool),'verify','--out',str(package),'--seal',seal],check=True,capture_output=True,text=True)
    result=json.loads(proc.stdout); need(result,'q105 readback gave no result')
    return {'package_sha256':seal,'evidence_url':url,'source_commit':BASE,'source_tree':BASE_TREE,'source_files':BASE_FILES,'source_manifest_sha256':BASE_MANIFEST,'recursive_verifier_sha256':sha(tool),'recursive_readback':result,'recursive_readback_sha256':hashlib.sha256(json.dumps(result,sort_keys=True).encode()).hexdigest(),'index_sha256':sha(package/'SHA256SUMS'),'coverage_url':BASE_COVERAGE}
def source_check(root,manifest_path,base_bundle=None):
    rows_now=rows(manifest_path); need(sha(manifest_path)==MANIFEST and len(rows_now)==FILES,'q106 manifest differs')
    repo=root/'surface'; commit,tree=git(repo,'rev-parse','HEAD','HEAD^{tree}').splitlines()
    need((commit,tree)==(Q106,TREE) and not git(repo,'--no-optional-locks','status','--porcelain'),'q106 source is not exact clean candidate')
    verify_files(repo,rows_now)
    need(git(repo,'merge-base','--is-ancestor',BASE,Q106)=='','q105 base is not ancestor')
    return rows_now

def browser_check(kit,config,run,original):
    kit=kit.resolve(strict=True); tools=rows(kit/'TEMPLATES.sha256',False);verify_files(kit,tools)
    sys.path.insert(0,str(kit)); m=runpy.run_path(str(kit/'browser.py'))
    pins=m['inputs'](argparse.Namespace(config=config,config_sha256=sha(config)))
    need((pins['source_commit'],pins['source_tree'],pins['source_sha256'],pins['source_files'])==(Q106,TREE,MANIFEST,FILES),'Browser source pins differ')
    result=m['verify_run'](run,data(run/'headless-window-observation.json'),pins,original)
    need(data(run/RECEIPT)==json.loads(json.dumps(result)) and result['material_steps']==421 and result['card_ripple'],'stock Browser Card proof absent')
    report=data(run/'artifacts/browser-material-card-ripple.json')
    need(report['steps']==['M421','M422'] and report['errors']==[],'Card report steps differ')
    expected={f'material-card-ripple-{profile}-{phase}.png' for profile in ('wide-light','compact-dark-rtl-200') for phase in ('baseline','early','held')}
    need({p.name for p in (run/'artifacts').glob('material-card-ripple-*.png')}==expected,'six original Card PNGs differ')
    return result,tools,pins

def native_check(run,config,toolkit,binary_manifest):
    # Native kit has no offline verifier command. Recheck its sealed run directly.
    verify_files(toolkit,rows(toolkit/'TEMPLATES.sha256',False))
    need(config.is_file(),'native config is missing')
    sums=rows(run/'SHA256SUMS');verify_files(run,sums)
    reports=[]
    for repeat in ('first','second'):
        folder=run/repeat; report=data(folder/'native-card-report.json')
        need(report['source_manifest_sha256']==MANIFEST and report['headless_renderer']=='WGPU native macOS','native report source/renderer differs')
        cfg=data(config); binaries=rows(binary_manifest)
        need(report['gallery_sha256']==binaries['surface-material-gallery'] and report['cli_sha256']==binaries['surface-devtools'],'native report binary hashes differ')
        need(report['desktop']['onscreen_windows']==report['compact']['onscreen_windows']==0 and report['desktop']['process_reaped'] and report['compact']['process_reaped'],'native visible window or process cleanup check failed')
        captures=list(report['desktop']['captures'].values())+[report['compact']['capture']]
        need(len(captures)==7 and all(x['transport_parity'] and x['onscreen_windows']==0 for x in captures),'native expected seven original poses and transport parity')
        need(report['desktop']['keyboard']['focus_restored']=='card-demo-show' and report['compact']['tab_to_primary'],'native focus journey missing')
        for item in captures:
            png=folder/item['file'];need(png.is_file() and sha(png)==item['sha256'],'native screenshot original differs')
            for suffix in ('-api.png','-mcp.png'):
                transport=folder/'original-transports'/(Path(item['file']).stem+suffix)
                need(transport.is_file() and transport.read_bytes()==png.read_bytes(),'native PNG transport mismatch')
        reports.append(report)
    need((run/'compare.log').is_file() and not (run/'compare.log').stat().st_size,'native repeated runs differ')
    return {'repeats':2,'poses_per_repeat':7,'transport_pngs':42,'visible_windows':0,'focus':'passed'}
def build_check(build,bcfg,ncfg,check_script=None):
    need((build/'BUILD-COMPLETE').is_file(),'build is incomplete')
    marker=(build/'BUILD-COMPLETE').read_text().splitlines(); need(marker==[TREE,MANIFEST],'build source marker differs')
    need((build/'source-before.log').read_bytes()==(build/'source-after.log').read_bytes(),'source changed during build')
    stock=rows(build/'stock.sha256'); native=rows(build/'native/SHA256SUMS'); gpu=rows(build/'gpu.sha256');verify_files(build/'gpu',gpu)
    need(sha(build/'stock.sha256')==data(bcfg)['build_sha256'] and sha(build/'native/SHA256SUMS')==data(ncfg)['binary_sha256'],'build config hashes differ')
    need(native=={'surface-devtools':native.get('surface-devtools'),'surface-material-gallery':native.get('surface-material-gallery')} and all(HEX.fullmatch(x or '') for x in native.values()),'native binary manifest inventory differs')
    checks=(build/'check.log').read_text(errors='replace'); results=re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',checks,re.M)
    need(results and all(s=='ok' and f=='0' for s,_,f,_ in results),'workspace test result missing or failed')
    need((build/'native.log').is_file() and (build/'web.log').is_file(),'native or WebAssembly asset build receipt is missing')
    focused=build/'card-tests.log'
    if focused.is_file(): need('test result: ok.' in focused.read_text(errors='replace') and '0 failed;' in focused.read_text(errors='replace'),'focused Card tests failed')
    script=Path(check_script or (build/'workspace-check.sh')).read_text()
    need(len(re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',script,re.M))==3 and len(re.findall(r"Finished `dev` profile",checks))>=3 and 'test consumer_contract_compiles ... ok' in checks,'workspace Wasm checks or consumer contract are not recorded')
    for name,count,filtered in (('offscreen.log',16,8),('text-selection.log',2,0)):
        log=(build/'gpu'/name).read_text(errors='replace'); found=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        need('backend: Metal' in log and len(found)==count and f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out;' in log,'Metal test receipt differs: '+name)
    gpu_names={'offscreen.log','text-selection.log'}; need({p.name for p in (build/'gpu').glob('*.log')}==gpu_names,'Metal originals differ')
    return {'workspace_test_binaries':len(results),'wasm_commands':3,'gpu_logs':sorted(gpu_names),'native_binaries':len(native)}
def verify_package(out,seal):
    out=Path(out).resolve(strict=True); idx=out/'SHA256SUMS'; need(sha(idx)==seal,'package seal differs'); expected=rows(idx)
    actual={p.relative_to(out).as_posix() for p in out.rglob('*') if p.is_file() and p!=idx}; need(actual==set(expected),'package inventory differs');verify_files(out,expected)
    pins=data(out/'pins.json'); need(pins['source']['commit']==Q106 and pins['source']['tree']==TREE and pins['source']['manifest_sha256']==MANIFEST,'package source pins differ')
    base=data(out/'base/q105-reference.json'); need((base['source_commit'],base['source_tree'],base['source_files'],base['source_manifest_sha256'])==(BASE,BASE_TREE,BASE_FILES,BASE_MANIFEST),'q105 base pointer differs')
    need(base['package_sha256']==BASE_PACKAGE_SHA and base['evidence_url']==BASE_URL and base['coverage_url']==BASE_COVERAGE and sha(out/'base/q105-source.sha256')==BASE_MANIFEST and sha(out/'base/q105-SHA256SUMS')==base['package_sha256'],'q105 source or index pointer differs')
    need(rows(out/'base/q105-SHA256SUMS').get('source/source.sha256')==BASE_MANIFEST,'q105 archived index has wrong source manifest')
    need(base['recursive_readback_sha256']==hashlib.sha256(json.dumps(base['recursive_readback'],sort_keys=True).encode()).hexdigest(),'q105 readback digest differs')
    source=out/'source'; manifest=rows(source/'source.sha256'); need(len(manifest)==FILES and sha(source/'source.sha256')==MANIFEST,'q106 source manifest differs')
    with tempfile.TemporaryDirectory(prefix='surface-md3-q106-offline-',dir=TMP) as td:
        repo=Path(td)/'repo'; subprocess.run(['git','clone','--quiet','--no-checkout',str(source/'source.bundle'),str(repo)],check=True,capture_output=True,text=True)
        need(git(repo,'rev-parse',Q106)==Q106,'bundle lacks q106 commit');git(repo,'switch','--quiet','--detach',Q106)
        need(git(repo,'rev-parse','HEAD^{tree}')==TREE and set(git(repo,'ls-files').splitlines())==set(manifest),'q106 bundle tree or paths differ');verify_files(repo,manifest)
        need(sha(repo/'scripts/check.sh')==sha(out/'build/workspace-check.sh'),'archived workspace check script differs from pinned source')
        git(repo,'switch','--quiet','--detach',BASE);need(git(repo,'rev-parse','HEAD^{tree}')==BASE_TREE,'q105 base tree differs')
        git(repo,'apply','--index',str(source/'forward.patch'));need(git(repo,'write-tree')==TREE,'q106 forward patch replay differs')
    bcfg=out/'browser/config.json'; ncfg=out/'native/config.json'; build=out/'build'; bkit=out/'browser/tools'; nr=out/'native/run'; br=out/'browser/run'
    need(sha(bcfg)==pins['browser']['config_sha256'] and sha(ncfg)==pins['native']['config_sha256'],'archived config digests differ')
    build_result=build_check(build,bcfg,ncfg)
    native_cfg=data(ncfg); need(native_cfg['binary_sha256']==sha(build/'native/SHA256SUMS'),'archived native binary pin differs')
    verify_files(bkit,rows(bkit/'TEMPLATES.sha256',False))
    sys.path.insert(0,str(bkit)); bm=runpy.run_path(str(bkit/'browser.py'))
    bi=data(br/'invocation.json')['inputs'];need(bi==data(br/'inputs-after.json'),'Browser inputs changed during run')
    need((bi['source_commit'],bi['source_tree'],bi['source_sha256'],bi['source_files'])==(Q106,TREE,MANIFEST,FILES) and bi['config_sha256']==sha(bcfg),'archived Browser source/config pins differ')
    result=bm['verify_run'](br,data(br/'headless-window-observation.json'),bi,Path(pins['browser']['original_run']))
    need(data(br/RECEIPT)==json.loads(json.dumps(result)) and result['material_steps']==421 and result['card_ripple'],'archived Browser proof differs')
    native_result=native_check(nr,ncfg,out/'native/tools',build/'native/SHA256SUMS')
    return {'files':len(expected),'seal':seal,'source_replay':'passed','base':base,'browser_steps':421,'browser_checks':result['checks'],'card_ripple':result['card_ripple'],'native':native_result,'build':build_result}
def stage(a):
    root=a.task_root.resolve(strict=True); out=a.out.resolve(); need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),'inputs and fresh output must be in /tmp')
    src=root/'surface'
    manifest=root/f'source-q106-{a.revision}.sha256'; srcrows=source_check(root,manifest)
    base=base_check(a.q105_package,a.q105_package_sha256,a.q105_evidence_url)
    bkit=Path((root/'browser-stock-path').read_text().strip()).resolve(strict=True);nkit=Path((root/'native-kit-path').read_text().strip()).resolve(strict=True)
    bc=a.browser_config.resolve(strict=True);nc=a.native_config.resolve(strict=True);br=a.browser_run.resolve(strict=True); nr=a.native_run.resolve(strict=True); original=a.original_run.resolve(strict=True)
    bresult,btools,bpins=browser_check(bkit,bc,br,original)
    # Require native config to state exact source, build binary, and its own config seal.
    build=root/f'build-{a.revision}'; npins=data(nc); need((npins['source_commit'],npins['source_tree'],npins['source_files'])==(Q106,TREE,FILES),'native config source differs')
    need(npins['binary_sha256']==sha(build/'native/SHA256SUMS'),'native config binary pin differs')
    build_result=build_check(build,bc,nc,src/'scripts/check.sh'); nresult=native_check(nr,nc,nkit,build/'native/SHA256SUMS')
    # Verify source hash inventory and controller before constructing archive.
    controller_rows=rows(root/'CONTROLLER-r4.sha256',False); need(sha(root/'CONTROLLER-r4.sha256')==CONTROLLER,'controller seal differs'); verify_files(root,controller_rows)
    with tempfile.TemporaryDirectory(prefix='surface-md3-q106-package-',dir=TMP) as td:
        p=Path(td)/'package'; (p/'source').mkdir(parents=True);git(src,'bundle','create',str(p/'source/source.bundle'),'HEAD')
        patch=subprocess.check_output(['git','-C',str(src),'diff','--binary','--full-index',BASE,Q106]);(p/'source/forward.patch').write_bytes(patch);cp(manifest,p/'source/source.sha256')
        (p/'base').mkdir();(p/'base/q105-reference.json').write_text(json.dumps(base,indent=2,sort_keys=True)+'\n');cp(a.q105_package/'source/source.sha256',p/'base/q105-source.sha256');cp(a.q105_package/'SHA256SUMS',p/'base/q105-SHA256SUMS')
        (p/'build').mkdir();
        for n in ('BUILD-COMPLETE','source-before.log','source-after.log','stock.sha256','check.log','native.log','web.log'): cp(build/n,p/'build'/n)
        cp(src/'scripts/check.sh',p/'build/workspace-check.sh')
        for n in ('fmt.log','native-check.log','wasm-check.log','card-tests.log'):
            if (build/n).is_file(): cp(build/n,p/'build'/n)
        cp(build/'native/SHA256SUMS',p/'build/native/SHA256SUMS');cp(build/'gpu.sha256',p/'build/gpu.sha256');shutil.copytree(build/'gpu',p/'build/gpu')
        (p/'browser').mkdir();cp(bc,p/'browser/config.json');(p/'browser/tools').mkdir()
        for n in btools:cp(bkit/n,p/'browser/tools'/n)
        cp(bkit/'TEMPLATES.sha256',p/'browser/tools/TEMPLATES.sha256');(p/'browser/run').mkdir()
        for n in ('invocation.json','inputs-after.json','headless-window-observation.json','runner.log',RECEIPT):cp(br/n,p/'browser/run'/n)
        shutil.copytree(br/'artifacts',p/'browser/run/artifacts');shutil.copytree(br/'guard-ledger',p/'browser/run/guard-ledger')
        (p/'native').mkdir();cp(nc,p/'native/config.json');(p/'native/tools').mkdir()
        for n in rows(nkit/'TEMPLATES.sha256',False):cp(nkit/n,p/'native/tools'/n)
        cp(nkit/'TEMPLATES.sha256',p/'native/tools/TEMPLATES.sha256');shutil.copytree(nr,p/'native/run')
        (p/'pins.json').write_text(json.dumps({'source':{'commit':Q106,'tree':TREE,'files':FILES,'manifest_sha256':MANIFEST,'base_commit':BASE,'base_tree':BASE_TREE,'base_manifest_sha256':BASE_MANIFEST,'patch_sha256':sha(p/'source/forward.patch')},'base':base,'build':{'result':build_result,'stock_manifest_sha256':sha(build/'stock.sha256'),'native_manifest_sha256':sha(build/'native/SHA256SUMS'),'gpu_manifest_sha256':sha(build/'gpu.sha256')},'browser':{'config_sha256':sha(bc),'original_run':str(original),'result':bresult},'native':{'config_sha256':sha(nc),'result':nresult}},indent=2,sort_keys=True)+'\n')
        cp(manifest,p/'source/source.sha256');cp(Path(__file__),p/'card_evidence.py');cp(ROOT/'README.md',p/'README.md');(p/'controller').mkdir();cp(ROOT/'TEMPLATES.sha256',p/'controller/TEMPLATES.sha256');cp(Path(__file__),p/'controller/card_evidence.py');cp(ROOT/'README.md',p/'controller/README.md')
        files=sorted((x for x in p.rglob('*') if x.is_file()),key=lambda x:x.relative_to(p).as_posix());(p/'SHA256SUMS').write_text(''.join(f'{sha(x)}  {x.relative_to(p).as_posix()}\n' for x in files));seal=sha(p/'SHA256SUMS');verify_package(p,seal);os.replace(p,out)
    return {'package':str(out),'seal':seal,'browser_steps':421,'native':nresult,'build':build_result}
def main():
    ap=argparse.ArgumentParser();sp=ap.add_subparsers(dest='cmd',required=True);s=sp.add_parser('stage')
    for n in ('task-root','revision','q105-package','q105-package-sha256','q105-evidence-url','browser-config','native-config','browser-run','native-run','original-run','out'):s.add_argument('--'+n,required=True,type=Path if n not in ('revision','q105-package-sha256','q105-evidence-url') else str)
    v=sp.add_parser('verify');v.add_argument('--out',required=True,type=Path);v.add_argument('--seal',required=True)
    a=ap.parse_args();print(json.dumps(stage(a) if a.cmd=='stage' else verify_package(a.out,a.seal),indent=2,ensure_ascii=False))
if __name__=='__main__':main()

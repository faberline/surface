#!/usr/bin/env python3
"""Stage and independently read back curated q97 actual runtime evidence."""
import argparse,hashlib,json,os,re,shutil,subprocess,sys,tempfile
from pathlib import Path
COMMIT='a512757ca3220862235cfd8fd1cf49be8b84e3d4'
TREE='e8497ae03dcf1414bfd88236e322387bca936194'
PARENT='e33a4b7b57a2cfdaba1d80034738976ab4e12997'
SOURCE_SHA='734d8af6f97de49ee7223c099f3341f446845e845368eb6c75a2a473a9f06e5d'
DESIGN_SHA='a9e151fa35b302aafb2b70583fa4bedace0c020c4e1362ee4f6fb5e8a4770f2f'
ROOT=Path(__file__).resolve().parent

def need(v,m):
 if not v: raise ValueError(m)
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p): return json.loads(p.read_text())
def dump(p,x): p.write_text(json.dumps(x,sort_keys=True,indent=2,ensure_ascii=False)+'\n')
def run(args):
 r=subprocess.run([str(a) for a in args],capture_output=True,text=True);need(r.returncode==0,'input verifier failed: '+r.stderr[-2000:])
def inventory(root):
 rows=[]
 for p in sorted(root.rglob('*')):
  need(not p.is_symlink(),'symlink forbidden')
  if p.is_file() and p!=root/'SHA256SUMS': rows.append(f'{sha(p)}  {p.relative_to(root).as_posix()}')
 return rows

def verify(root,seal):
 root=root.resolve(strict=True); need(re.fullmatch('[0-9a-f]{64}',seal) and sha(root/'SHA256SUMS')==seal,'seal differs')
 need((root/'SHA256SUMS').read_text().splitlines()==inventory(root),'snapshot inventory differs')
 pins=data(root/'pins.json'); need(pins=={'commit':COMMIT,'tree':TREE,'parent':PARENT,'source_sha256':SOURCE_SHA,'source_files':735},'source pins differ')
 raw=(root/'source.commit').read_bytes(); need(hashlib.sha1(b'commit '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==COMMIT,'commit object differs')
 lines=raw.split(b'\n\n',1)[0].splitlines(); need([x for x in lines if x.startswith(b'tree ')]==[b'tree '+TREE.encode()] and [x for x in lines if x.startswith(b'parent ')]==[b'parent '+PARENT.encode()],'commit ancestry differs')
 need(sha(root/'source.sha256')==SOURCE_SHA and len((root/'source.sha256').read_text().splitlines())==735,'source manifest differs')
 need(data(root/'design.json')=={'html_sha256':DESIGN_SHA,'scope':'Tab label fitting'},'design differs')
 sys.path.insert(0,str(root/'reader'));from verify_label_fitting import verify_label_fitting
 report=data(root/'browser/browser-material-tab-label-fitting.json');need(verify_label_fitting(root/'browser',report['browser'])==data(root/'browser-result.json'),'browser PNG readback differs')
 suite=data(root/'browser-suite.json');need(suite['material_steps']==417 and suite['checks']>=417 and suite['browser']==report['browser'] and suite['headless_and_window_checks']=='passed','full suite receipt differs')
 n=data(root/'native-summary.json');need(set(n['profiles'])=={'wide-light-fixed','compact-dark-rtl-200'},'native profiles differ')
 from PIL import Image
 for profile,item in n['profiles'].items():
  need(item['selected_tab']=='tabs-demo-history' and item['selected_panel']=='tabs-demo-history-panel' and item['focus_retained']=='tabs-demo-history' and item['window_samples'] and all(x==0 for x in item['window_samples'].values()),'native state differs')
  need(set(item['captures'])=={'initial','history_selected'},'native states differ')
  for c in item['captures'].values():
   path=root/'native'/c['name'];need(sha(path)==c['sha256'],'native PNG differs')
   with Image.open(path) as image: need(image.format=='PNG' and list(image.size)==c['size'],'native image dimensions differ')
   need(c['repeat_sha256']==[c['sha256']]*2 and set(c['transport_sha256'])=={'CLI','MCP','Page.screenshot'} and all(x==c['sha256'] for x in c['transport_sha256'].values()),'native parity differs')
 print(json.dumps({'status':'PASS','sha256sums_sha256':seal}))

def stage(a):
 out=a.out.resolve();need(out.parent==ROOT and not out.exists(),'fresh direct child output required')
 source=a.source.resolve(strict=True);build=a.build.resolve(strict=True);focused=a.focused.resolve(strict=True)
 def git(*args): return subprocess.check_output(['git','-C',str(source),*args],text=True).strip()
 need((git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('show','-s','--format=%P','HEAD'))==(COMMIT,TREE,PARENT) and not git('status','--porcelain','--untracked-files=all'),'source revision differs')
 manifest=a.manifest.read_bytes();need(hashlib.sha256(manifest).hexdigest()==SOURCE_SHA and len(manifest.splitlines())==735,'manifest differs')
 for row in manifest.decode().splitlines():
  h,n=row.split('  ',1); p=source/n;need(p.is_file() and not p.is_symlink() and sha(p)==h,'source content differs: '+n)
 need((build/'BUILD-COMPLETE').read_text().splitlines()==[TREE,SOURCE_SHA] and (focused/'focused-complete').read_text().splitlines()==[COMMIT,TREE,SOURCE_SHA],'stock or focused marker differs')
 bc=data(a.browser_config);nc=data(a.native_config)
 need((bc['source_commit'],bc['source_tree'],bc['source_files'],bc['source_sha256'])==(COMMIT,TREE,735,SOURCE_SHA) and Path(bc['source']).resolve()==source and Path(bc['source_manifest']).resolve()==a.manifest.resolve() and Path(bc['build_root']).resolve()==build and Path(bc['build_manifest']).resolve()==(build/'stock.sha256').resolve() and bc['build_sha256']==sha(build/'stock.sha256'),'browser pins differ')
 need((nc['source_commit'],nc['source_tree'],nc['source_files'])==(COMMIT,TREE,735) and Path(nc['source']).resolve()==source and Path(nc['binary_manifest']).resolve()==(build/'native/SHA256SUMS').resolve() and nc['binary_sha256']==sha(build/'native/SHA256SUMS'),'native pins differ')
 run([sys.executable,'-B',a.browser_tools/'browser.py','--config',a.browser_config,'--config-sha256',sha(a.browser_config),'--out',a.browser_run,'--verify'])
 run([a.native_tools/'replay-native.sh','verify',a.native_config,a.native_run,sha(a.native_run/'SHA256SUMS')])
 nr=data(a.native_run/'report.json');need((nr['source_commit'],nr['source_tree'],nr['source_files'])==(COMMIT,TREE,735),'native report differs')
 need(data(a.design)['/gallery/tabs/label-fitting']['html_sha256']==DESIGN_SHA,'design receipt differs')
 logs={}
 for folder,names in [(focused,['tab-bar.log','gallery.log','registry.log','native-check.log','wasm-check.log']),(build,['check.log','native.log','web.log','gpu/offscreen.log','gpu/text-selection.log'])]:
  for name in names:
   p=folder/name;text=p.read_text(errors='replace');need(text and not re.search(r'(^|\n)(error:|error\[|FAILED|test result: FAILED)',text) and re.search(r'Finished|test result: ok\.',text),'failed or incomplete log: '+name)
   logs[('focused/' if folder==focused else 'stock/')+name]={'sha256':sha(p),'test_results':re.findall(r'test result: ok\.[^\n]*',text)}
 need((focused/'source-before.log').read_bytes()==(focused/'source-after.log').read_bytes() and (build/'source-stock-before.log').read_bytes()==(build/'source-stock-after.log').read_bytes(),'source before/after differs')
 check=(build/'check.log').read_text(errors='replace');need('provenance' in check.lower() and len(re.findall(r'^\+ cap cargo check --locked --target wasm32-unknown-unknown ',check,re.M))==3,'provenance or Wasm checks missing')
 for n in ('offscreen.log','text-selection.log'):
  log=(build/'gpu'/n).read_text(errors='replace');need('metal' in log.lower() and re.search(r'test result: ok\. [1-9][0-9]* passed; 0 failed;',log),'Metal test proof missing')
 with tempfile.TemporaryDirectory(prefix='.stage-',dir=ROOT) as t:
  p=Path(t);(p/'browser').mkdir();(p/'native').mkdir();(p/'reader').mkdir()
  (p/'source.sha256').write_bytes(manifest);(p/'source.commit').write_bytes(subprocess.check_output(['git','-C',str(source),'cat-file','commit',COMMIT]));dump(p/'pins.json',{'commit':COMMIT,'tree':TREE,'parent':PARENT,'source_sha256':SOURCE_SHA,'source_files':735})
  dump(p/'design.json',{'html_sha256':DESIGN_SHA,'scope':'Tab label fitting'});dump(p/'build-results.json',logs)
  dump(p/'build-pins.json',{'native_manifest_sha256':sha(build/'native/SHA256SUMS'),'stock_manifest_sha256':sha(build/'stock.sha256'),'browser_runner_sha256':bc['runner_sha256']})
  shutil.copytree(ROOT/'reproduction',p/'reproduction')
  shutil.copyfile(ROOT/'REPRODUCE.md',p/'REPRODUCE.md')
  receipt=a.browser_run/'verified-label-fitting-stock.json';full=data(receipt)
  need(full['material_steps']==417 and full['checks']>=417 and full['headless_and_window_checks']=='passed','full Browser suite differs')
  dump(p/'browser-suite.json',{k:full[k] for k in ('material_steps','checks','browser','headless_and_window_checks','chrome_samples')}|{'original_receipt_sha256':sha(receipt),'original_runner_log_sha256':sha(a.browser_run/'runner.log')})
  artifacts=a.browser_run/'artifacts';name='browser-material-tab-label-fitting.json'; shutil.copyfile(artifacts/name,p/'browser'/name)
  for name in ('material-tabs-fitting-wide-light-200.png','material-tabs-fitting-compact-dark-rtl-200.png'):shutil.copyfile(artifacts/name,p/'browser'/name)
  shutil.copyfile(a.browser_tools/'verify_label_fitting.py',p/'reader/verify_label_fitting.py');sys.path.insert(0,str(p/'reader'));from verify_label_fitting import verify_label_fitting
  dump(p/'browser-result.json',verify_label_fitting(p/'browser',full['browser']))
  ns={'original_report_sha256':sha(a.native_run/'report.json'),'original_seal_sha256':sha(a.native_run/'SHA256SUMS'),'profiles':{}}
  for profile in ('wide-light-fixed','compact-dark-rtl-200'):
   first=nr['runs']['1'][profile];second=nr['runs']['2'][profile]
   item={k:first[k] for k in ('initial','selected','selected_tab','selected_panel','focus_retained','window_samples')};item['captures']={}
   for state,c in first['captures'].items():
    name=c['name'];shutil.copyfile(a.native_run/'repeat-1'/profile/name,p/'native'/name)
    item['captures'][state]={'name':name,'size':[c['width'],c['height']],'sha256':c['sha256'],'repeat_sha256':[c['sha256'],second['captures'][state]['sha256']],'transport_sha256':{k:v['sha256'] for k,v in c['transport_pngs'].items()}}
   ns['profiles'][profile]=item
  dump(p/'native-summary.json',ns)
  shutil.copyfile(Path(__file__),p/'verify.py')
  (p/'reproduce.txt').write_text(REPRODUCE)
  for f in p.rglob('*'):
   if f.is_file() and f.suffix in ('.json','.py','.txt'):need(not re.search(r'/(?:Users|private/tmp|tmp/surface-md3-recovery)/',f.read_text(errors='replace')),'private path in '+f.name)
  (p/'SHA256SUMS').write_text('\n'.join(inventory(p))+'\n');seal=sha(p/'SHA256SUMS');verify(p,seal);os.rename(p,out)
 print(json.dumps({'status':'PASS','snapshot':str(out),'sha256sums_sha256':seal}))

REPRODUCE='See the companion REPRODUCE.md for exact pinned build and runtime commands. Offline readback requires Python 3 and Pillow. Full replay requires macOS, Xcode Command Line Tools, cap, Rust, wasm32 target, Chrome and a real GPU adapter.\n'
def main():
 p=argparse.ArgumentParser(description=__doc__);sub=p.add_subparsers(dest='mode',required=True);v=sub.add_parser('verify');v.add_argument('snapshot',type=Path);v.add_argument('seal');s=sub.add_parser('stage')
 for name in ('source','manifest','build','focused','browser-tools','browser-config','browser-run','native-tools','native-config','native-run','design','out'):s.add_argument('--'+name,type=Path,required=True)
 a=p.parse_args();verify(a.snapshot,a.seal) if a.mode=='verify' else stage(a)
if __name__=='__main__':main()

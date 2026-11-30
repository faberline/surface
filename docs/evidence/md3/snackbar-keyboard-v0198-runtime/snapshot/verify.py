#!/usr/bin/env python3
"""Stage and independently read back selected q98 runtime evidence."""
import argparse,hashlib,json,os,re,shutil,subprocess,sys,tempfile
from pathlib import Path
COMMIT='363959af00b80b168d9af00d22d2596380038906';TREE='fdadf8b98685d67e55b2bf7f9cd5bc5bca460c6c';PARENT='213daa7679c1faadeaee8697f6f24b635f29717f';SOURCE_SHA='19df088b9157dc04fe292884ac2791c3e61c43b8ad024ef33f99f308254a4a63';DESIGN_SHA='a46e24f3f8bc80fc85105be400da960a8a5219f94064d819dcb74a9386e04918';ROOT=Path(__file__).resolve().parent

def need(v,m):
 if not v:raise ValueError(m)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def data(p):return json.loads(p.read_text())
def dump(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True,ensure_ascii=False)+'\n')
def run(args):
 r=subprocess.run([str(x) for x in args],capture_output=True,text=True);need(r.returncode==0,'verifier failed: '+r.stderr[-2000:])
def entries(root):
 rows=[]
 for p in sorted(root.rglob('*')):
  need(not p.is_symlink(),'symlink forbidden')
  if p.is_file() and p!=root/'SHA256SUMS':rows.append(f'{sha(p)}  {p.relative_to(root).as_posix()}')
 return rows

def verify(root,seal):
 root=root.resolve(strict=True);need(re.fullmatch('[0-9a-f]{64}',seal) and sha(root/'SHA256SUMS')==seal,'seal differs');need((root/'SHA256SUMS').read_text().splitlines()==entries(root),'inventory differs')
 pins=data(root/'pins.json');need(pins=={'commit':COMMIT,'tree':TREE,'parent':PARENT,'source_files':735,'source_sha256':SOURCE_SHA},'pins differ')
 raw=(root/'source.commit').read_bytes();need(hashlib.sha1(b'commit '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==COMMIT,'commit hash differs');headers=raw.split(b'\n\n',1)[0].splitlines();need([x for x in headers if x.startswith(b'tree ')]==[b'tree '+TREE.encode()] and [x for x in headers if x.startswith(b'parent ')]==[b'parent '+PARENT.encode()],'commit ancestry differs')
 need(sha(root/'source.sha256')==SOURCE_SHA and len((root/'source.sha256').read_text().splitlines())==735,'source manifest differs');need(data(root/'design.json')=={'scope':'Snackbar keyboard dismissal','html_sha256':DESIGN_SHA},'design differs')
 sys.path.insert(0,str(root/'reader'));from verify_keyboard_feedback import verify_keyboard_feedback
 suite=data(root/'browser-suite.json');need(suite['material_steps']==419 and suite['checks']>=419 and suite['headless_and_window_checks']=='passed','suite differs')
 need(verify_keyboard_feedback(root/'browser',suite['browser'])==data(root/'browser-result.json'),'Browser PNG readback differs')
 from verify_label_fitting import verify_label_fitting
 need(verify_label_fitting(root/'browser',suite['browser'])==data(root/'tabs-result.json'),'inherited Tabs PNG readback differs')
 from PIL import Image
 native=data(root/'native-summary.json'); build_pins=data(root/'build-pins.json');need(sha(root/'receipts/native-evidence.sha256')==native['original_seal_sha256'] and sha(root/'receipts/native-binaries.sha256')==build_pins['native_manifest_sha256'] and sha(root/'receipts/stock-build.sha256')==build_pins['stock_manifest_sha256'],'original checksum receipts differ');need(set(native['profiles'])=={'light-320-rtl-200','dark-320-rtl-200'},'native profiles differ')
 for profile,entry in native['profiles'].items():
  image=root/'native'/entry['name'];need(sha(image)==entry['sha256'] and set(entry['transport_sha256'])=={'CLI','MCP','Page.screenshot'} and all(v==entry['sha256'] for v in entry['transport_sha256'].values()),'native transport differs')
  need(entry['passive']['expired'] is True and entry['passive']['inline_before']==entry['passive']['inline_after']=='變更已儲存' and entry['windows'] and all(v==0 for v in entry['windows'].values()),'native state differs')
  with Image.open(image) as im:
   need(im.format=='PNG' and list(im.size)==entry['size'],'native PNG dimensions differ');pixel=im.convert('RGBA').getpixel(tuple(entry['pixel']['sample_point']));need(list(pixel)==entry['pixel']['sample_pixel']==entry['pixel']['surface_rgba'],'native surface sample differs')
 print(json.dumps({'status':'PASS','sha256sums_sha256':seal}))

def stage(a):
 out=a.out.resolve();need(out.parent==ROOT and not out.exists(),'use a fresh direct child output')
 source=a.source.resolve(strict=True);build=a.build.resolve(strict=True)
 def git(*args):return subprocess.check_output(['git','-C',str(source),*args],text=True).strip()
 need((git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('show','-s','--format=%P','HEAD'))==(COMMIT,TREE,PARENT) and not git('status','--porcelain','--untracked-files=all'),'source differs')
 raw=a.manifest.read_bytes();need(hashlib.sha256(raw).hexdigest()==SOURCE_SHA and len(raw.splitlines())==735,'manifest differs')
 for row in raw.decode().splitlines():
  h,name=row.split('  ',1);p=source/name;need(p.is_file() and not p.is_symlink() and sha(p)==h,'source file differs: '+name)
 need((build/'BUILD-COMPLETE').read_text().splitlines()==[TREE,SOURCE_SHA],'build marker differs')
 bc=data(a.browser_config);nc=data(a.native_config)
 need((bc['source_commit'],bc['source_tree'],bc['source_files'],bc['source_sha256'])==(COMMIT,TREE,735,SOURCE_SHA) and Path(bc['source']).resolve()==source and Path(bc['source_manifest']).resolve()==a.manifest.resolve() and Path(bc['build_root']).resolve()==build and Path(bc['build_manifest']).resolve()==(build/'stock.sha256').resolve() and bc['build_sha256']==sha(build/'stock.sha256'),'Browser input pins differ')
 need((nc['source_commit'],nc['source_tree'],nc['source_files'],nc['source_sha256'])==(COMMIT,TREE,735,SOURCE_SHA) and Path(nc['source']).resolve()==source and Path(nc['source_manifest']).resolve()==a.manifest.resolve() and Path(nc['binary_manifest']).resolve()==(build/'native/SHA256SUMS').resolve() and nc['binary_sha256']==sha(build/'native/SHA256SUMS'),'native input pins differ')
 run([sys.executable,'-B',a.browser_tools/'browser.py','--config',a.browser_config,'--config-sha256',sha(a.browser_config),'--out',a.browser_run,'--verify'])
 run(['sh',a.native_tools/'replay-native.sh','verify',a.native_config,a.native_run,sha(a.native_run/'SHA256SUMS')])
 nr=data(a.native_run/'report.json');need((nr['source_commit'],nr['source_tree'],nr['source_sha256'])==(COMMIT,TREE,SOURCE_SHA),'native report differs')
 need(data(a.design)['/gallery/snackbar/keyboard-dismissal']['html_sha256']==DESIGN_SHA,'design differs')
 need((a.logs/'source-before.log').read_bytes()==(a.logs/'source-after.log').read_bytes(),'source before/after differs')
 logs={}
 for name in ('check.log','native-build.log','web-build.log'):
  path=a.logs/name;text=path.read_text(errors='replace');need(text and not re.search(r'(^|\n)(error:|error\[|FAILED|test result: FAILED)',text) and re.search(r'Finished|test result: ok\.',text),'build log incomplete: '+name)
  logs[name]={'sha256':sha(path),'test_results':re.findall(r'test result: ok\.[^\n]*',text)}
 check=(a.logs/'check.log').read_text(errors='replace');need('provenance' in check.lower() and len(re.findall(r'^\+ cap cargo check --locked --target wasm32-unknown-unknown ',check,re.M))==3,'provenance or wasm checks missing')
 with tempfile.TemporaryDirectory(prefix='.stage-',dir=ROOT) as tmp:
  p=Path(tmp);(p/'browser').mkdir();(p/'native').mkdir();(p/'reader').mkdir()
  (p/'source.sha256').write_bytes(raw);(p/'source.commit').write_bytes(subprocess.check_output(['git','-C',str(source),'cat-file','commit',COMMIT]));dump(p/'pins.json',{'commit':COMMIT,'tree':TREE,'parent':PARENT,'source_files':735,'source_sha256':SOURCE_SHA});dump(p/'design.json',{'scope':'Snackbar keyboard dismissal','html_sha256':DESIGN_SHA});dump(p/'build-results.json',logs);dump(p/'build-pins.json',{'native_manifest_sha256':sha(build/'native/SHA256SUMS'),'stock_manifest_sha256':sha(build/'stock.sha256'),'runner_sha256':bc['runner_sha256']})
  receipt=a.browser_run/'verified-keyboard-feedback-stock.json';full=data(receipt);need(full['material_steps']==419 and full['checks']>=419 and full['headless_and_window_checks']=='passed','Browser suite differs');dump(p/'browser-suite.json',{k:full[k] for k in ('material_steps','checks','browser','headless_and_window_checks','chrome_samples')}|{'original_receipt_sha256':sha(receipt),'original_runner_log_sha256':sha(a.browser_run/'runner.log')})
  art=a.browser_run/'artifacts'
  for name in ('material-snackbar-keyboard-feedback.json','material-snackbar-shortcut-action.png','material-snackbar-inline-before.png','material-snackbar-inline-after.png','browser-material-tab-label-fitting.json','material-tabs-fitting-wide-light-200.png','material-tabs-fitting-compact-dark-rtl-200.png'):shutil.copyfile(art/name,p/'browser'/name)
  shutil.copyfile(a.browser_tools/'verify_keyboard_feedback.py',p/'reader/verify_keyboard_feedback.py');sys.path.insert(0,str(p/'reader'));from verify_keyboard_feedback import verify_keyboard_feedback
  dump(p/'browser-result.json',verify_keyboard_feedback(p/'browser',full['browser']))
  shutil.copyfile(a.browser_tools/'verify_label_fitting.py',p/'reader/verify_label_fitting.py');from verify_label_fitting import verify_label_fitting
  dump(p/'tabs-result.json',verify_label_fitting(p/'browser',full['browser']))
  ns={'original_report_sha256':sha(a.native_run/'report.json'),'original_seal_sha256':sha(a.native_run/'SHA256SUMS'),'profiles':{}}
  for profile in ('light-320-rtl-200','dark-320-rtl-200'):
   item=nr['runs'][profile];shot=item['screenshot'];name=shot['name'];shutil.copyfile(a.native_run/'captures'/name,p/'native'/name)
   transport={key:sha(a.native_run/'captures'/(name if key=='CLI' else name[:-4]+('-page.png' if key=='Page.screenshot' else '-mcp.png'))) for key in ('CLI','MCP','Page.screenshot')}
   ns['profiles'][profile]={'name':name,'size':[shot['width'],shot['height']],'sha256':shot['sha256'],'transport_sha256':transport,'pixel':item['pixel_readback'],'windows':item['windows'],'passive':item['passive'],'dismissal':{k:item['dismissal'][k] for k in ('action','focus','close_id','close_focus')}}
  dump(p/'native-summary.json',ns);(p/'receipts').mkdir();shutil.copyfile(a.native_run/'SHA256SUMS',p/'receipts/native-evidence.sha256');shutil.copyfile(build/'native/SHA256SUMS',p/'receipts/native-binaries.sha256');shutil.copyfile(build/'stock.sha256',p/'receipts/stock-build.sha256');shutil.copyfile(Path(__file__),p/'verify.py');shutil.copyfile(ROOT/'REPRODUCE.md',p/'REPRODUCE.md');shutil.copytree(ROOT/'reproduction',p/'reproduction')
  for f in p.rglob('*'):
   if f.is_file() and f.suffix in ('.json','.py','.md','.txt'):
    need(not re.search(r'/(?:Users|private/tmp|tmp/surface-md3-recovery)/',f.read_text(errors='replace')),'private path: '+str(f.relative_to(p)))
  (p/'SHA256SUMS').write_text('\n'.join(entries(p))+'\n');seal=sha(p/'SHA256SUMS');verify(p,seal);os.rename(p,out)
 print(json.dumps({'status':'PASS','snapshot':str(out),'sha256sums_sha256':seal}))

def main():
 p=argparse.ArgumentParser(description=__doc__);sub=p.add_subparsers(dest='mode',required=True);v=sub.add_parser('verify');v.add_argument('snapshot',type=Path);v.add_argument('seal');s=sub.add_parser('stage')
 for name in ('source','manifest','build','logs','browser-tools','browser-config','browser-run','native-tools','native-config','native-run','design','out'):s.add_argument('--'+name,type=Path,required=True)
 a=p.parse_args();verify(a.snapshot,a.seal) if a.mode=='verify' else stage(a)
if __name__=='__main__':main()

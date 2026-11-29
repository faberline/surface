#!/usr/bin/env python3
"""Offline package integrity and independent source/native/Browser readback."""
import argparse, hashlib, json, re, runpy, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath
HEX=re.compile(r'^[0-9a-f]{64}$')
def sha(p):
 h=hashlib.sha256()
 with Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''): h.update(b)
 return h.hexdigest()
def need(v,m):
 if not v: raise RuntimeError(m)
def rows(p):
 out={}; names=[]
 for line in Path(p).read_text().splitlines():
  d,n=line.split('  ',1); q=PurePosixPath(n); need(HEX.fullmatch(d) and q.as_posix()==n and not q.is_absolute() and '..' not in q.parts and n not in out,'bad seal row'); out[n]=d; names.append(n)
 need(names==sorted(names) and names,'empty or unsorted seal'); return out
def inventory(root, seal, expected):
 root=Path(root).resolve(); seal=Path(seal).resolve(); need(sha(seal)==expected,'seal digest mismatch'); rs=rows(seal)
 for n,d in rs.items():
  p=root/n; need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root) and sha(p)==d,'package file mismatch: '+n)
 actual={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p!=seal}
 need(actual==set(rs),'package has extra or missing files'); return rs
def verify_templates(root, name, expected_sha):
 root=Path(root); p=root/name; need(sha(p)==expected_sha,'tool manifest digest differs: '+str(p))
 rs=rows(p)
 for n,d in rs.items(): need(sha(root/n)==d,'tool file differs: '+str(root/n))
def replay_patch(bundle, patch, base, tree):
 with tempfile.TemporaryDirectory(prefix='surface-q86-patch-replay-',dir='/tmp') as td:
  repo=Path(td)/'source'; subprocess.run(['git','clone','--quiet','--no-checkout',str(bundle),str(repo)],check=True,capture_output=True,text=True)
  subprocess.run(['git','-C',str(repo),'switch','--quiet','--detach',base],check=True,capture_output=True,text=True)
  subprocess.run(['git','-C',str(repo),'apply','--check',str(patch)],check=True,capture_output=True,text=True)
  subprocess.run(['git','-C',str(repo),'apply',str(patch)],check=True,capture_output=True,text=True)
  subprocess.run(['git','-C',str(repo),'add','-A'],check=True,capture_output=True,text=True)
  got=subprocess.check_output(['git','-C',str(repo),'write-tree'],text=True).strip(); need(got==tree,'forward patch replay tree differs')
def verify(root):
 root=Path(root).resolve(); pins=json.loads((root/'pins.json').read_text())
 source=pins['source']; bundle=root/'source/source.bundle'; need(sha(bundle)==source['bundle_sha256'],'bundle digest differs')
 with tempfile.TemporaryDirectory(prefix='surface-q86-source-',dir='/tmp') as td:
  checkout=Path(td)/'repo'; subprocess.run(['git','clone','--quiet','--no-checkout',str(bundle),str(checkout)],check=True,capture_output=True,text=True)
  subprocess.run(['git','-C',str(checkout),'switch','--quiet','--detach',source['commit']],check=True,capture_output=True,text=True)
  commit,tree=subprocess.check_output(['git','-C',str(checkout),'rev-parse','HEAD','HEAD^{tree}'],text=True).splitlines(); need((commit,tree)==(source['commit'],source['tree']),'bundle source pin differs')
  manifest=rows(root/'source/source.sha256'); need(sha(root/'source/source.sha256')==source['manifest_sha256'] and len(manifest)==source['files'],'source manifest differs')
  actual={p.relative_to(checkout).as_posix() for p in checkout.rglob('*') if p.is_file() and '.git' not in p.relative_to(checkout).parts}
  need(actual==set(manifest),'bundle source inventory differs')
  for n,d in manifest.items(): need(sha(checkout/n)==d,'source file differs: '+n)
 need(sha(root/'source/forward.patch')==source['patch_sha256'],'patch digest differs')
 replay_patch(bundle,root/'source/forward.patch',source['base_commit'],source['tree'])
 build=pins['build']; need((root/'build/BUILD-COMPLETE').read_text().splitlines()==[source['tree'],source['manifest_sha256']],'build marker differs')
 need(sha(root/'build/stock.sha256')==build['stock_manifest_sha256'],'stock manifest digest differs')
 need(sha(root/'build/native/SHA256SUMS')==build['native_manifest_sha256'],'native binary manifest differs')
 need((root/'build/logs/source-before.log').read_bytes()==(root/'build/logs/source-after.log').read_bytes(),'source changed during build')
 gpu=rows(root/'build/gpu.sha256'); gpu_actual={p.relative_to(root/'build/gpu').as_posix() for p in (root/'build/gpu').rglob('*') if p.is_file()}
 need(gpu_actual==set(gpu),'GPU receipt inventory differs')
 for n,d in gpu.items(): need(sha(root/'build/gpu'/n)==d,'GPU receipt hash differs: '+n)
 check=(root/'build/logs/check.log').read_text(); need(re.search(r'test result: ok\.',check) and 'error:' not in check.lower(),'workspace check log failed')
 native=[]
 for item in pins['native']:
  d=root/'native'/item['name']; cfg=d/'config.json'; need(sha(cfg)==item['config_sha256'],'native config differs')
  verify_templates(d,'TEMPLATES.sha256',item['templates_sha256'])
  config=json.loads(cfg.read_text()); need(config['binary_sha256']==build['native_manifest_sha256'],'native config/build manifest differ')
  need((config['source_commit'],config['source_tree'],config['source_sha256'],config['source_files'])==
       (source['commit'],source['tree'],source['manifest_sha256'],source['files']),'native config source pin differs')
  for module in ('gallery_transport','native_runtime','radio_native','render_helpers','window_check'): sys.modules.pop(module,None)
  sys.path.insert(0,str(d))
  tool=runpy.run_path(str(d/item['tool'])); run=d/'run'
  got=tool['verify'](run,item['config_sha256'],item['archive_sha256']); need(got==item['result'],'native independent readback differs')
  rep=json.loads((run/'report.json').read_text())
  def collect_pids(value):
   found=[]
   if isinstance(value,dict):
    if type(value.get('pid')) is int: found.append(value['pid'])
    for child in value.values(): found.extend(collect_pids(child))
   elif isinstance(value,list):
    for child in value: found.extend(collect_pids(child))
   return found
  native.append({'name':item['name'],'result':got,'pids':sorted(collect_pids(rep['runs']))})
 need({x['name'] for x in native}=={'forced-colors','error-variants'},'native suite set differs')
 need(len({pid for x in native for pid in x['pids']})==sum(len(x['pids']) for x in native),'native process IDs reused')
 b=root/'browser'; need(sha(b/'config.json')==pins['browser']['config_sha256'],'Browser config differs')
 verify_templates(b/'tools','TOOLS.sha256',pins['browser']['tools_manifest_sha256'])
 pngs=sorted(p.name for p in (b/'run/artifacts').glob('*.png'))
 need(pngs==pins['browser']['representative_pngs'],'representative original Browser PNG inventory differs')
 sys.path.insert(0,str(b/'tools')); tool=runpy.run_path(str(b/'tools/browser.py')); run=b/'run'; inv=json.loads((run/'invocation.json').read_text())['inputs']; window=json.loads((run/'headless-window-observation.json').read_text())
 got=tool['verify_run'](run,window,inv,Path(pins['browser']['original_run_root']))
 need(got==pins['browser']['result'] and got['material_steps']==395,'Browser original report/readback differs')
 need(json.loads((run/'verified-checkbox-batch-stock.json').read_text())==got,'saved Browser verification differs')
 return {'source':source,'browser':got,'native':native,'note':'Original build manifests are sealed; compiled binaries are not packaged.'}
def main():
 p=argparse.ArgumentParser(); p.add_argument('--root',type=Path,default=Path(__file__).resolve().parent); p.add_argument('--seal',required=True); a=p.parse_args(); files=inventory(a.root,a.root/'SHA256SUMS',a.seal); print(json.dumps({'files':len(files),'summary':verify(a.root)},indent=2))
if __name__=='__main__': main()

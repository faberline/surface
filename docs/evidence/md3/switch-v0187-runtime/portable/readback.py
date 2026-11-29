#!/usr/bin/env python3
"""Verify the sealed Switch draft evidence package offline. No launches."""
import argparse, hashlib, json, runpy, subprocess, sys, tempfile
from pathlib import Path, PurePosixPath

def sha(p):
 h=hashlib.sha256()
 with Path(p).open('rb') as f:
  for b in iter(lambda:f.read(1<<20),b''): h.update(b)
 return h.hexdigest()
def need(ok,msg):
 if not ok: raise RuntimeError(msg)
def rows(p):
 out={}; order=[]
 for line in Path(p).read_text().splitlines():
  d,n=line.split('  ',1); q=PurePosixPath(n)
  need(len(d)==64 and q.as_posix()==n and not q.is_absolute() and '..' not in q.parts and n not in out,'bad seal row')
  out[n]=d; order.append(n)
 need(order==sorted(order) and order,'empty or unsorted seal'); return out
def inventory(root,seal,digest):
 root=Path(root).resolve(); seal=Path(seal).resolve(); need(sha(seal)==digest,'package seal hash differs'); rs=rows(seal)
 for n,d in rs.items():
  p=root/n; need(p.is_file() and not p.is_symlink() and p.resolve().is_relative_to(root) and sha(p)==d,'sealed file differs: '+n)
 actual={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p!=seal}
 need(actual==set(rs),'extra or missing package files'); return rs
def replay(bundle,patch,base,tree):
 with tempfile.TemporaryDirectory(prefix='surface-switch-offline-replay-',dir='/tmp') as td:
  repo=Path(td)/'repo'; subprocess.run(['git','clone','--quiet','--no-checkout',str(bundle),str(repo)],check=True,capture_output=True)
  subprocess.run(['git','-C',str(repo),'switch','--quiet','--detach',base],check=True,capture_output=True)
  subprocess.run(['git','-C',str(repo),'apply','--check',str(patch)],check=True,capture_output=True)
  subprocess.run(['git','-C',str(repo),'apply',str(patch)],check=True,capture_output=True)
  subprocess.run(['git','-C',str(repo),'add','-A'],check=True,capture_output=True)
  got=subprocess.check_output(['git','-C',str(repo),'write-tree'],text=True).strip(); need(got==tree,'forward source patch tree differs')
def main():
 root=Path(__file__).resolve().parent; pins=json.loads((root/'pins.json').read_text())
 need(pins['scope']=='draft-local, not published or merged','scope wording differs')
 s=pins['source']; bundle=root/'source/source.bundle'; need(sha(bundle)==s['bundle_sha256'],'source bundle hash differs')
 with tempfile.TemporaryDirectory(prefix='surface-switch-source-readback-',dir='/tmp') as td:
  repo=Path(td)/'repo'; subprocess.run(['git','clone','--quiet','--no-checkout',str(bundle),str(repo)],check=True,capture_output=True)
  subprocess.run(['git','-C',str(repo),'switch','--quiet','--detach',s['commit']],check=True,capture_output=True)
  commit,tree=subprocess.check_output(['git','-C',str(repo),'rev-parse','HEAD','HEAD^{tree}'],text=True).splitlines(); need((commit,tree)==(s['commit'],s['tree']),'bundle commit/tree differs')
  mr=rows(root/'source/source.sha256'); need(len(mr)==s['files'] and sha(root/'source/source.sha256')==s['manifest_sha256'],'source manifest differs')
  actual={p.relative_to(repo).as_posix() for p in repo.rglob('*') if p.is_file() and '.git' not in p.relative_to(repo).parts}
  need(actual==set(mr),'source bundle inventory differs')
  for n,d in mr.items(): need(sha(repo/n)==d,'source file hash differs '+n)
 need(sha(root/'source/forward.patch')==s['patch_sha256'],'patch hash differs'); replay(bundle,root/'source/forward.patch',s['base_commit'],s['tree'])
 b=pins['build']; need((root/'build/BUILD-COMPLETE').read_text().splitlines()==[s['tree'],s['manifest_sha256']],'build marker differs')
 need(sha(root/'build/stock.sha256')==b['stock_manifest_sha256'] and sha(root/'build/native/SHA256SUMS')==b['binary_manifest_sha256'],'build manifests differ')
 need((root/'build/logs/source-before.log').read_bytes()==(root/'build/logs/source-after.log').read_bytes(),'source changed during build')
 # Verify sealed native JSON, PNGs, transport parity, and process cleanup with original native reader.
 n=pins['native']; nd=root/'native'; need(sha(nd/'config.json')==n['config_sha256'],'native config differs')
 sys.path.insert(0,str(nd/'tools'))
 for name in ('gallery_transport','native_runtime','radio_native','render_helpers','window_check'): sys.modules.pop(name,None)
 nt=runpy.run_path(str(nd/'tools/switch-native.py')); nr=nd/'run'; got=nt['verify'](nr,n['config_sha256'],n['run_seal']); need(got==n['result'],'native readback result differs')
 report=json.loads((nr/'report.json').read_text()); need(report['inputs_before']==report['inputs_after'] and len(report['runs'])==2,'native inputs/repeats differ')
 need(got['captures']==10 and got['reaped']==8 and got['visible_windows']==0,'native window/capture result differs')
 # Browser: validate the original ordered log, guard receipt, typed reports, and each component's independent image reader.
 br=root/'browser/run'; tools=root/'browser/tools'; saved=json.loads((br/'verified-switch-family-stock.json').read_text())
 sys.path.insert(0,str(tools)); module=runpy.run_path(str(tools/'browser.py'))
 log_result=module['verify_log']((br/'runner.log').read_text()); need(log_result==saved['checks'] and saved['material_steps']==397,'Browser ordered steps/check count differs')
 window=json.loads((br/'headless-window-observation.json').read_text()); need(window['stock_exit']==0 and window['problems']==[] and window['visible_owned_windows']==[] and window['remaining_observed_processes']==[],'Browser guard/window/process receipt failed')
 events=window['guard_events']; need(len(events)==1 and events[0]['role']=='chrome-primary' and events[0]['allowed'],'expected one guarded Chrome')
 need(events[0]['argv'].count('--headless=new')==1,'Chrome was not headless')
 art=br/'artifacts'; base=json.loads((art/'browser-material.json').read_text()); need(base['errors']==[] and base['browser']==saved['browser'],'base Material report differs')
 for m in ('verify_adaptive_badges','verify_radio','verify_radio_journey','verify_motion','verify_checkbox','verify_checkbox_errors','verify_switch','verify_drag'):
  # browser.py imports helper modules on load; function results are independently re-read from original PNGs.
  pass
 got_browser={
  'adaptive_badges':module['verify_adaptive_badges'](art,base),
  'radio_contrast':module['verify_radio'](art,base['browser']),
  'radio_journey':module['verify_radio_journey'](art,base['browser']),
  'snackbar_motion':module['verify_motion'](art,base['browser']),
  'checkbox_contrast':module['verify_checkbox'](art,base['browser']),
  'checkbox_errors':module['verify_checkbox_errors'](art,base['browser']),
  'switch_contrast':module['verify_switch'](art,base['browser']),
  'switch_drag':module['verify_drag'](art,base['browser'])}
 for k,v in got_browser.items(): need(v==saved[k],'Browser reader mismatch: '+k)
 need(got_browser['switch_contrast']['report_sha256'] and got_browser['switch_drag']['report_sha256'],'Switch typed reports missing')
 need(sha(art/'material-switch-thumb-drag-compact-dark-rtl-200.png')==got_browser['switch_drag']['screenshot_sha256'],'Switch drag original PNG differs')
 need('material-switch-thumb-drag-compact-dark-rtl-200.png' in pins['browser']['pngs'],'Switch drag PNG missing from package index')
 ap=pins['appkit']; ak=root/'appkit/source'; ar=root/'appkit/run';
 need(sha(ak/'SHA256SUMS')==ap['source_manifest_sha256'] and sha(ar/'SHA256SUMS')==ap['run_seal'],'AppKit seals differ')
 for base_dir,idx in ((ak,ak/'SHA256SUMS'),(ar,ar/'SHA256SUMS')):
  for name,d in rows(idx).items(): need(sha(base_dir/name)==d,'AppKit file differs: '+name)
 assertions=json.loads((ar/'assertions.json').read_text()); need(assertions==ap['assertions'] and assertions['assertions']=='passed' and assertions['exited'] and assertions['test_owned_visible_window_counts'] and all(x==0 for x in assertions['test_owned_visible_window_counts']),'AppKit receipt differs')
 return {'source':{'commit':s['commit'],'tree':s['tree'],'files':s['files'],'bundle_and_strict_patch':'passed'},'native':got,'browser':{'material_steps':saved['material_steps'],'checks':saved['checks'],'components':sorted(got_browser),'headless_guard':'passed'},'appkit':assertions,'limitations':'draft-local only; detached NSSwitch comparison, no VoiceOver claim; compiled binaries omitted'}
if __name__=='__main__':
 a=argparse.ArgumentParser(); a.add_argument('--root',type=Path,default=Path(__file__).resolve().parent); a.add_argument('--seal',required=True); x=a.parse_args(); files=inventory(x.root,x.root/'SHA256SUMS',x.seal); print(json.dumps({'files':len(files),'result':main()},indent=2))

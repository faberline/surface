#!/usr/bin/env python3
"""Verify the portable q99 source, PNGs and recorded native proof offline."""
import hashlib,json,re,sys
from pathlib import Path
from PIL import Image
COMMIT='3361c50016bfb3ee5d520a0dd8f66280f9f3d66a'
TREE='8e54430883cffefb856ba46cc4ff5d570f5abe83'
PARENT='15f53bb689386eb4eba4a23007c0a9a41cb6fea6'
SOURCE='dda98282360bb93961f156f1f59d5d95f1512c335cd97ffcec07ee8c6139b5ad'
DESIGN='661880269b48f473fc2b28a65086fb72ab1e7afd74dcaa7736d5dbb6edaa1a2f'
def need(v,m):
 if not v:raise ValueError(m)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def load(p):return json.loads(Path(p).read_text())
def entries(root):
 rows=[]
 for p in sorted(root.rglob('*')):
  need(not p.is_symlink(),'symlink forbidden')
  if p.is_file() and p!=root/'SHA256SUMS':rows.append(f'{sha(p)}  {p.relative_to(root).as_posix()}')
 return rows
def verify(root,seal):
 root=Path(root).resolve(strict=True);need(re.fullmatch('[0-9a-f]{64}',seal or '') and sha(root/'SHA256SUMS')==seal,'seal differs');need((root/'SHA256SUMS').read_text().splitlines()==entries(root),'inventory differs')
 need(load(root/'pins.json')=={'commit':COMMIT,'tree':TREE,'parent':PARENT,'source_files':735,'source_sha256':SOURCE},'source pins differ')
 raw=(root/'source.commit').read_bytes();need(hashlib.sha1(b'commit '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==COMMIT,'commit differs');headers=raw.split(b'\n\n',1)[0].splitlines();need([x for x in headers if x.startswith(b'tree ')]==[b'tree '+TREE.encode()] and [x for x in headers if x.startswith(b'parent ')]==[b'parent '+PARENT.encode()],'commit ancestry differs')
 need(sha(root/'source.sha256')==SOURCE and len((root/'source.sha256').read_text().splitlines())==735,'source manifest differs');need(load(root/'design.json')=={'scope':'Tabs Outline variant divider','html_sha256':DESIGN},'design differs')
 gpu=load(root/'gpu-summary.json');need(gpu.get('source_commit')==COMMIT and gpu.get('source_tree')==TREE and type(gpu.get('tests_passed')) is int and gpu['tests_passed']>0 and gpu.get('tests_failed')==0 and gpu.get('tests_ignored')==0 and re.fullmatch('[0-9a-f]{64}',gpu.get('original_proof_sha256','')),'GPU summary differs')
 suite=load(root/'browser-suite.json');need(suite['material_steps']==420 and suite['checks']>=420 and suite['headless_and_window_checks']=='passed','Browser summary differs')
 sys.path.insert(0,str(root/'reader'));from verify_tab_divider import verify_tab_divider
 need(verify_tab_divider(root/'browser',suite['browser'])==load(root/'browser-result.json'),'M421 PNG readback differs')
 from verify_typography import verify_typography
 need(verify_typography(root/'browser',suite['browser'])==load(root/'typography-result.json'),'M383/M384 original PNG readback differs')
 pins=load(root/'build-pins.json');need(sha(root/'receipts/native-binaries.sha256')==pins['native_manifest_sha256'] and sha(root/'receipts/stock-build.sha256')==pins['stock_manifest_sha256'],'build checksum receipts differ')
 native=load(root/'native-summary.json');need(native['original_seal_sha256']=='1120ce212ddaa002ad49b51cb56c783405eb0fa8bdccc2e649ce76b147575f0e','native seal differs')
 need(sha(root/'receipts/native-evidence.sha256')==native['original_seal_sha256'],'original native manifest differs')
 for profile in ('wide-light','compact-dark-rtl-200'):
  for state in ('initial','focused_unselected','activity_selected'):
   entry=native['profiles'][profile][state];p=root/'native'/entry['name'];need(sha(p)==entry['sha256'] and len(set(entry['transport_sha256'].values()))==1 and set(entry['transport_sha256'])=={'CLI','MCP','Page.screenshot'} and all(h==entry['sha256'] for h in entry['transport_sha256'].values()) and entry['repeat_sha256']==entry['sha256'],'native parity differs')
   with Image.open(p) as im:
    need(im.format=='PNG' and list(im.size)==entry['size'],'native image dimensions differ');im=im.convert('RGBA')
    for proof in entry['divider_proofs']:
     need(proof['bounds']['height']==1 and proof['actual_rgba']==proof['expected_rgba'] and list(im.getpixel(tuple(proof['point'])))==proof['actual_rgba'],'native divider pixels differ')
    if 'focus_proof' in entry:
     f=entry['focus_proof'];need(list(im.getpixel(tuple(f['point'])))==f['rgba'] and f['rgba']!=f['tab_surface_rgba'],'native focus pixel differs')
   selected=entry['state_proof']['selected'][0];focused=entry['state_proof']['focused'];need((selected,focused)==({'initial':('tabs-demo-overview','tabs-demo-overview'),'focused_unselected':('tabs-demo-overview','tabs-demo-activity'),'activity_selected':('tabs-demo-activity','tabs-demo-activity')}[state]),'selection/focus differs')
  need(native['zero_visible_windows'][profile] is True,'window proof differs')
 print(json.dumps({'status':'PASS','sha256sums_sha256':seal}))
if __name__=='__main__':
 if len(sys.argv)!=3:raise SystemExit('usage: verify.py SNAPSHOT SEAL')
 verify(sys.argv[1],sys.argv[2])

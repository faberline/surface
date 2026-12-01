#!/usr/bin/env python3
"""Bind the sealed Browser guard to the exact Bottom Sheets desktop candidate."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
TEMPLATE = HERE/'runner-actual-01'
PARENT = '1db887ccc747c57a1982aaf15f9886c44f71d144'
SUFFIX = ['M447','M448','M456','M457','M462','M463']
TEMPLATE_SHA = '8c4adb4b4c0f416e7d4cc38412b004c21bcc6198e0c9fc837ba4c4de743ee5e0'
FILES = {'candidate-receipt.json','observer.py','run_browser.py','runtime_common.py','source.sha256'}

def need(value, message):
    if not value: raise ValueError(message)
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def git(source,*args): return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def registry(text):
    return re.findall(r'"(M[0-9]+)"',text.split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0])
def once(text,old,new,label):
    need(text.count(old)==1,'template differs: '+label)
    return text.replace(old,new,1)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('receipt','source','manifest','out'): p.add_argument('--'+name,required=True,type=Path)
    p.add_argument('--receipt-sha256',required=True)
    a=p.parse_args(); receipt=a.receipt.resolve(strict=True); source=a.source.resolve(strict=True); manifest=a.manifest.resolve(strict=True); out=a.out.resolve()
    need(receipt==ROOT/'receipts/bottom-sheet-v01106-r2-actual-preparation.json' and source==ROOT/'bottom-sheet-v01106-r2-actual' and manifest==ROOT/'receipts/bottom-sheet-v01106-r2-actual-source.sha256', 'unexpected R2 inputs')
    need(out==HERE/'runner-desktop-actual-01' and not out.exists(), 'choose fresh runner-desktop-actual-01')
    need(re.fullmatch('[0-9a-f]{64}',a.receipt_sha256) and sha(receipt)==a.receipt_sha256,'private receipt hash differs')
    pin=json.loads(receipt.read_text())
    need(pin.get('runtime')=='NOT_RUN' and pin.get('source_files')==798 and pin.get('material_steps')==453 and pin.get('parent')==PARENT, 'R2 receipt scope differs')
    for key in ('candidate','tree','parent'): need(re.fullmatch('[0-9a-f]{40}',pin.get(key,'')), 'invalid '+key)
    need(re.fullmatch('[0-9a-f]{64}',pin.get('manifest_sha256','')) and sha(manifest)==pin['manifest_sha256'], 'manifest hash differs')
    need(git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==[pin['candidate'],pin['tree'],PARENT]
         and git(source,'branch','--show-current')=='codex/bottom-sheets-v01106-r2'
         and not git(source,'status','--porcelain','--untracked-files=all'), 'source identity differs')
    rows={}
    for line in manifest.read_text().splitlines():
        parts=line.split('  ',1); need(len(parts)==2,'bad manifest row'); digest,name=parts; q=PurePosixPath(name)
        need(re.fullmatch('[0-9a-f]{64}',digest) and q.as_posix()==name and not q.is_absolute() and '..' not in q.parts and '\\' not in name and name not in rows,'unsafe manifest row')
        f=source.joinpath(*q.parts); need(f.is_file() and not f.is_symlink() and f.resolve().is_relative_to(source) and sha(f)==digest,'source differs: '+name); rows[name]=digest
    tracked=sorted(x for x in git(source,'ls-files','-z').split('\0') if x)
    need(len(rows)==798 and sorted(rows)==tracked,'source inventory differs')
    need(sha(TEMPLATE/'pins.json')==TEMPLATE_SHA,'immutable template seal differs'); template=json.loads((TEMPLATE/'pins.json').read_text())
    need(template['mode']=='bottom-sheets-actual' and template['parent']==PARENT and set(template['files'])==FILES,'template identity differs')
    for name,digest in template['files'].items():
        f=TEMPLATE/name; need(f.is_file() and not f.is_symlink() and sha(f)==digest,'template file differs: '+name)
    old=template['parent_material_steps']; steps=registry((source/'e2e/src/material.rs').read_text()); inherited=registry(git(source,'show',PARENT+':e2e/src/material.rs'))
    need(inherited==old and len(inherited)==len(set(inherited))==447 and steps==inherited+SUFFIX and len(set(steps))==453,'ordered registry differs')
    need(template['material_steps']==inherited+SUFFIX[:4], 'template registry differs')
    runtime=(TEMPLATE/'runtime_common.py').read_text()
    for constant,old_key,new_key in [('EXPECTED_COMMIT','candidate','candidate'),('EXPECTED_TREE','tree','tree'),('EXPECTED_PARENT','parent','parent'),('EXPECTED_MANIFEST_SHA256','source_manifest_sha256','manifest_sha256')]:
        runtime=once(runtime,f'{constant} = "{template[old_key]}"',f'{constant} = "{pin[new_key]}"',constant)
    runtime=once(runtime,'EXPECTED_STEPS = 451','EXPECTED_STEPS = 453','step constant')
    runtime=once(runtime,'Material registry is not the exact 451-step suite','Material registry is not the exact 453-step suite','step message')
    runtime=once(runtime,'steps == inherited + ["M447", "M448", "M456", "M457"]','steps == inherited + ["M447", "M448", "M456", "M457", "M462", "M463"]','ordered suffix')
    runtime=once(runtime,'Bottom Sheets registry differs from exact parent plus four ordered steps','Bottom Sheets registry differs from exact parent plus six ordered steps','ancestry message')
    driver=(TEMPLATE/'run_browser.py').read_text(); need(driver.count('451')==6,'driver count guards differ'); driver=driver.replace('451','453')
    out.mkdir(mode=0o700); (out/'runtime_common.py').write_text(runtime); (out/'run_browser.py').write_text(driver)
    shutil.copy2(TEMPLATE/'observer.py',out/'observer.py'); shutil.copy2(manifest,out/'source.sha256')
    files={f.name:sha(f) for f in sorted(out.iterdir()) if f.is_file()}
    evidence={'mode':'bottom-sheets-desktop-r2-actual','candidate':pin['candidate'],'tree':pin['tree'],'parent':PARENT,
              'source_manifest_sha256':pin['manifest_sha256'],'source_files':len(rows),'parent_material_steps':inherited,
              'material_steps':steps,'template_pins_sha256':TEMPLATE_SHA,'files':files}
    (out/'pins.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(json.dumps({'status':'PINNED','candidate':pin['candidate'],'steps':len(steps),'out':str(out)}))

if __name__=='__main__': main()

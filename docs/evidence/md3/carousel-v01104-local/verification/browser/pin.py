#!/usr/bin/env python3
"""Prepare one immutable guarded runner from a frozen Carousel receipt."""
import argparse, hashlib, json, re, shutil, subprocess
from pathlib import Path

ROOT=Path(__file__).resolve().parent
WORK=ROOT.parents[1]
TEMPLATE_ROOT=WORK/'carousel-audit/browser'
CAROUSEL=['M431','M432','M435','M436','M437','M438']
EXPECTED_PARENT='b80c9a1b893b55edec72f19a9f443e9344191198'

def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def git(source,*args): return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def registry(raw):
    return re.findall(r'"(M[0-9]+)"',raw.split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0])

def main():
    p=argparse.ArgumentParser(); p.add_argument('--receipt',required=True,type=Path); p.add_argument('--receipt-sha256',required=True); p.add_argument('--source',required=True,type=Path); p.add_argument('--manifest',required=True,type=Path); p.add_argument('--out',required=True,type=Path); a=p.parse_args()
    receipt=a.receipt.resolve(strict=True); source=a.source.resolve(strict=True); manifest=a.manifest.resolve(strict=True); out=a.out.resolve()
    assert out.parent==ROOT and out.name=='runner-actual-01' and not out.exists(), 'output must be a fresh runner-actual-01 child'
    assert receipt.is_relative_to(WORK/'receipts')
    assert receipt==WORK/'receipts/carousel-v01104-r2-actual-preparation.json'
    assert source==WORK/'carousel-v01104-r2-actual' and manifest==WORK/'receipts/carousel-v01104-r2-actual-source.sha256', 'use the R2 candidate and its exact manifest'
    assert digest(receipt)==a.receipt_sha256, 'candidate receipt hash differs'
    pin=json.loads(receipt.read_text()); assert pin['runtime']=='NOT_RUN' and pin['material_steps']==443 and pin['source_files']==789
    for k in ('candidate','tree','parent'): assert re.fullmatch(r'[0-9a-f]{40}',pin[k]), k
    assert pin['parent']==EXPECTED_PARENT
    assert re.fullmatch(r'[0-9a-f]{64}',pin['manifest_sha256']) and digest(manifest)==pin['manifest_sha256']
    assert git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()==[pin['candidate'],pin['tree'],pin['parent']]
    assert not git(source,'status','--porcelain','--untracked-files=all'), 'candidate is dirty'
    rows={}
    for line in manifest.read_text().splitlines():
        sha,name=line.split('  ',1); q=Path(name)
        assert re.fullmatch(r'[0-9a-f]{64}',sha) and not q.is_absolute() and '..' not in q.parts and name not in rows
        rows[name]=sha
    assert len(rows)==789 and sorted(rows)==sorted(x for x in git(source,'ls-files','-z').split('\0') if x)
    for name,sha in rows.items():
        f=source/name; assert f.is_file() and not f.is_symlink() and digest(f)==sha, name
    steps=registry((source/'e2e/src/material.rs').read_text())
    previous=registry(git(source,'show',pin['parent']+':e2e/src/material.rs'))
    assert len(previous)==len(set(previous))==437 and steps==previous+CAROUSEL and len(set(steps))==443
    assert {'M424','M451','M458','M459','M425','M426','M427','M428','M429','M430'}.issubset(previous)
    template=(TEMPLATE_ROOT/'templates/runtime_common.py').read_text()
    for key,value in [('EXPECTED_TREE',pin['tree']),('EXPECTED_PARENT',pin['parent']),('EXPECTED_MANIFEST_SHA256',pin['manifest_sha256'])]:
        template,count=re.subn(rf'^{key} = "[0-9a-f]+"$',f'{key} = "{value}"',template,flags=re.M); assert count==1
    assert template.count('EXPECTED_STEPS = 437')==1
    template=template.replace('EXPECTED_STEPS = 437','EXPECTED_STEPS = 443')
    signature='def verify_source(source, manifest, commit, tree=EXPECTED_TREE, parent=EXPECTED_PARENT,'
    commit_guard='require(re.fullmatch(r"[0-9a-f]{40}", commit) is not None, "source commit must be a full SHA")'
    assert template.count(signature)==1 and template.count(commit_guard)==1
    template=template.replace(signature,f'EXPECTED_COMMIT = "{pin["candidate"]}"\n\n'+signature)
    template=template.replace(commit_guard,'require(commit == EXPECTED_COMMIT, "source commit differs from actual candidate receipt")')
    template=template.replace('Material registry is not the exact 437-step suite','Material registry is not the exact 443-step suite')
    old='    require(steps[-6:] == [f"M{id}" for id in range(425, 431)],\n            "Progress preview steps must end with M425 through M430")'
    new='    prior = git(source, "show", parent + ":e2e/src/material.rs")\n    block = prior.split("pub const STEPS: &[&str] = &[", 1)[1].split("];", 1)[0]\n    inherited = re.findall(r\'"(M[0-9]+)"\', block)\n    require(len(inherited) == len(set(inherited)) == 437 and steps == inherited + ["M431", "M432", "M435", "M436", "M437", "M438"], "Carousel registry differs from exact parent plus six ordered steps")\n    require({"M425", "M426", "M427", "M428", "M429", "M430"}.issubset(inherited), "inherited Progress steps are missing")'
    assert old in template; template=template.replace(old,new)
    driver=(TEMPLATE_ROOT/'templates/run_browser.py').read_text().replace('437','443')
    old_observer='OBSERVER_FILE = HERE.parents[1] / "trace-tools/extended-fab/browser/tools/observer.py"'
    assert old_observer in driver; driver=driver.replace(old_observer,'OBSERVER_FILE = HERE / "observer.py"')
    out.mkdir(mode=0o700); (out/'runtime_common.py').write_text(template); (out/'run_browser.py').write_text(driver)
    shutil.copy2(TEMPLATE_ROOT/'runner-actual-01/observer.py',out/'observer.py'); shutil.copy2(receipt,out/'candidate-receipt.json'); shutil.copy2(manifest,out/'source.sha256')
    evidence={'mode':'r2-actual','receipt_sha256':a.receipt_sha256,'candidate':pin['candidate'],'tree':pin['tree'],'parent':pin['parent'],'source_manifest_sha256':pin['manifest_sha256'],'material_steps':steps,'files':{x.name:digest(x) for x in sorted(out.iterdir()) if x.is_file()}}
    (out/'pins.json').write_text(json.dumps(evidence,indent=2)+'\n'); print(json.dumps({'status':'PINNED','candidate':pin['candidate'],'tree':pin['tree'],'steps':len(steps),'out':str(out)}))
if __name__=='__main__': main()

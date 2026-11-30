#!/usr/bin/env python3
"""Bind the q96 integrated Browser kit to the exact completed stock build."""
import argparse, hashlib, json, os, subprocess, sys, tempfile
from pathlib import Path

ROOT=Path(__file__).resolve().parent
SOURCE=Path(os.environ["Q98_SOURCE"]).resolve()
MANIFEST=Path(os.environ["Q98_MANIFEST"]).resolve()
BUILD=Path(os.environ["Q98_BUILD"]).resolve()
COMMIT='363959af00b80b168d9af00d22d2596380038906'
TREE='fdadf8b98685d67e55b2bf7f9cd5bc5bca460c6c'
PARENTS='213daa7679c1faadeaee8697f6f24b635f29717f'
SOURCE_SHA='19df088b9157dc04fe292884ac2791c3e61c43b8ad024ef33f99f308254a4a63'
def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def need(v,msg):
    if not v: raise ValueError(msg)
def main():
    p=argparse.ArgumentParser(description=__doc__); p.add_argument('--out',type=Path,required=True); a=p.parse_args()
    out=a.out.resolve(); need(out.parent==ROOT and not out.exists(),'config must be a fresh direct child of kit')
    def git(*args): return subprocess.check_output(['git','-C',str(SOURCE),*args],text=True).strip()
    need((git('rev-parse','HEAD'),git('rev-parse','HEAD^{tree}'),git('show','-s','--format=%P','HEAD'))==(COMMIT,TREE,PARENTS) and not git('status','--porcelain','--untracked-files=all'),'source revision, ordered parents or cleanliness differs')
    names=sorted(x.decode() for x in subprocess.check_output(['git','-C',str(SOURCE),'ls-files','-z']).split(b'\0')[:-1])
    need(len(names)==735 and all('\n' not in n and (SOURCE/n).is_file() and not (SOURCE/n).is_symlink() for n in names),'source inventory differs')
    rows=''.join(f'{sha(SOURCE/n)}  {n}\n' for n in names).encode()
    need(MANIFEST.read_bytes()==rows and sha(MANIFEST)==SOURCE_SHA,'source manifest differs')
    need((BUILD/'BUILD-COMPLETE').read_text().splitlines()==[TREE,SOURCE_SHA],'build marker differs')
    stock=BUILD/'stock.sha256'; runner=BUILD/'stock/debug/surface-e2e'
    config={'source':str(SOURCE),'source_manifest':str(MANIFEST),'source_commit':COMMIT,'source_tree':TREE,'source_files':735,'source_sha256':SOURCE_SHA,'build_root':str(BUILD),'build_manifest':str(stock),'build_sha256':sha(stock),'build_files':len(stock.read_text().splitlines()),'runner':str(runner),'runner_sha256':sha(runner),'web_root':str(BUILD/'stock/web/release')}
    with tempfile.NamedTemporaryFile(mode='w',dir=ROOT,delete=False) as f:
        json.dump(config,f,indent=2,sort_keys=True); f.write('\n'); tmp=Path(f.name)
    try:
        subprocess.run([sys.executable,'-B',str(ROOT/'browser.py'),'--config',str(tmp),'--config-sha256',sha(tmp),'--check-inputs'],check=True)
        os.link(tmp,out)
    finally:
        tmp.unlink()
    print(json.dumps({'config':str(out),'sha256':sha(out)}))
if __name__=='__main__': main()

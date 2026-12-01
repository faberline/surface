#!/usr/bin/env python3
"""Create a source-bound fixture copy. This script does not invoke Cargo."""
import argparse, hashlib, json, re, shutil, subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parent

def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def git(source,*args): return subprocess.check_output(['git','--no-optional-locks','-C',str(source),*args],text=True).strip()
def main():
    p=argparse.ArgumentParser()
    p.add_argument('--source',required=True,type=Path); p.add_argument('--manifest',required=True,type=Path); p.add_argument('--out',required=True,type=Path)
    for k in ('commit','tree','parent','manifest-sha256'): p.add_argument('--'+k,required=True)
    a=p.parse_args(); source=a.source.resolve(strict=True); manifest=a.manifest.resolve(strict=True); out=a.out.resolve()
    if out.parent!=ROOT or out.exists(): raise RuntimeError('out must be a new direct child of direct-legacy')
    if any(not re.fullmatch('[0-9a-f]{40}',v) for v in (a.commit,a.tree,a.parent)): raise RuntimeError('full source pins required')
    if git(source,'rev-parse','HEAD','HEAD^{tree}','HEAD^').splitlines()!=[a.commit,a.tree,a.parent] or git(source,'status','--porcelain','--untracked-files=all'): raise RuntimeError('source pins or clean status differ')
    if digest(manifest)!=a.manifest_sha256: raise RuntimeError('source manifest hash differs')
    rows={}
    for line in manifest.read_text().splitlines():
        sha,name=line.split('  ',1); q=Path(name)
        if not re.fullmatch('[0-9a-f]{64}',sha) or q.is_absolute() or '..' in q.parts or name in rows: raise RuntimeError('invalid manifest row')
        rows[name]=sha
    if sorted(rows)!=sorted(x for x in git(source,'ls-files','-z').split('\0') if x): raise RuntimeError('manifest is not all tracked source')
    for name,sha in rows.items():
        file=source/name
        if file.is_symlink() or not file.is_file() or digest(file)!=sha: raise RuntimeError('source file differs: '+name)
    out.mkdir(mode=0o700); (out/'src').mkdir(); shutil.copy2(ROOT/'src/main.rs',out/'src/main.rs'); shutil.copy2(source/'Cargo.lock',out/'Cargo.lock'); shutil.copy2(manifest,out/'source.sha256')
    deps=''.join(f'{crate} = {{ path = {json.dumps(str(source/"crates"/crate))} }}\n' for crate in ('surface','surface-app','surface-material','surface-wgpu'))
    lock=out/'Cargo.lock'; content=lock.read_text(); assert 'name = "standard-fab-native-probe"' not in content
    lock.write_text(content+'\n[[package]]\nname = "standard-fab-native-probe"\nversion = "0.1.0"\ndependencies = [\n "png",\n "pollster",\n "serde_json",\n "surface",\n "surface-app",\n "surface-material",\n "surface-wgpu",\n "wgpu",\n]\n')
    (out/'Cargo.toml').write_text('[package]\nname = "standard-fab-native-probe"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\n'+deps+'wgpu = "24.0.5"\npollster = "0.4"\npng = "0.17"\nserde_json = "1"\n')
    pins={'source':str(source),'commit':a.commit,'tree':a.tree,'parent':a.parent,'source_manifest_sha256':a.manifest_sha256,'source_files':len(rows),'fixture_main_sha256':digest(out/'src/main.rs'),'cargo_toml_sha256':digest(out/'Cargo.toml'),'cargo_lock_sha256':digest(out/'Cargo.lock')}
    (out/'pins.json').write_text(json.dumps(pins,indent=2)+'\n'); print(json.dumps(pins,indent=2))
if __name__=='__main__': main()

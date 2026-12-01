#!/usr/bin/env python3
"""Bind a certified q117 source and its completed native/stock build."""
import argparse, hashlib, json, os, re, subprocess
from pathlib import Path, PurePosixPath
ROOT = Path(__file__).resolve().parent
REQUIRED = {
    'examples/material-gallery/src/extended_fab_demo.rs': ('extended-fab-demo-show', 'extended-fab-toggle-visibility', 'extended-fab-toggle-expand', 'extended-fab-large-text', 'ExtendedFabMotion'),
    'crates/surface-material/src/extended_fab_motion.rs': ('emphasized_path_sample', 'sample_hide', 'duration::LONG2', 'duration::MEDIUM4'),
    'crates/surface-material/src/extended_fab.rs': ('restore_focus_on_removal', 'frame.label_opacity', 'frame.face.width'),
    'crates/surface-platform/src/headless.rs': ('set_reduced_motion(true)', 'PAGE_SCREENSHOT'),
}

def digest(path): return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def need(value, message):
    if not value: raise RuntimeError(message)
def git(source,*args): return subprocess.check_output(['git','-C',str(source),*args], text=True, env=dict(os.environ,GIT_OPTIONAL_LOCKS='0')).strip()
def pins():
    p=ROOT/'pins.json'; need(p.is_file(),'certified pins.json missing; run --pin-source after controller supplies exact revision')
    x=json.loads(p.read_text()); need(set(x)=={'source','commit','tree','parent','source_manifest_sha256','source_files'},'bad pins schema'); return x
def source_check():
    x=pins(); source=Path(x['source']).resolve(strict=True); need(source.is_relative_to(Path('/tmp').resolve()),'source must be under /tmp'); need(all(re.fullmatch('[0-9a-f]{40}',x[k]) for k in ('commit','tree','parent')),'revision pins invalid')
    need((git(source,'rev-parse','HEAD'),git(source,'rev-parse','HEAD^{tree}'),git(source,'show','-s','--format=%P','HEAD')) == (x['commit'],x['tree'],x['parent']),'source revision differs')
    need(not git(source,'status','--porcelain','--untracked-files=all'),'source checkout is dirty')
    names=sorted(n.decode() for n in subprocess.check_output(['git','-C',str(source),'ls-files','-z']).split(b'\0')[:-1]); need(len(names)==x['source_files'],'source inventory size differs')
    rows=[]
    for name in names:
        rel=PurePosixPath(name); p=source/name; need(rel.as_posix()==name and not rel.is_absolute() and '..' not in rel.parts and p.is_file() and not p.is_symlink() and '\n' not in name,'unsafe source path'); rows.append(f'{digest(p)}  {name}\n')
    data=''.join(rows).encode(); need(hashlib.sha256(data).hexdigest()==x['source_manifest_sha256'] and (ROOT/'source.sha256').read_bytes()==data,'source manifest differs')
    for name,needles in REQUIRED.items():
        text=(source/name).read_text(); need(all(n in text for n in needles),f'missing witness source: {name}')
    return {'source':str(source),'source_commit':x['commit'],'source_tree':x['tree'],'source_parent':x['parent'],'source_files':x['source_files'],'source_manifest_sha256':x['source_manifest_sha256'],'pins_sha256':digest(ROOT/'pins.json')}
def stock_check(build):
    x=pins(); build=Path(build).resolve(strict=True); need(build.is_relative_to(Path('/tmp').resolve()),'build must be under /tmp')
    marker=build/'BUILD-COMPLETE'; need(marker.read_text().splitlines()==[x['tree'],x['source_manifest_sha256']],'build source seal differs')
    stock=build/'stock.sha256'; rows=stock.read_text().splitlines(); need(rows,'empty stock manifest'); seen=set()
    for row in rows:
        match=re.fullmatch(r'([0-9a-f]{64})  (stock/.+)',row); need(match is not None,'invalid stock manifest'); checksum,name=match.groups(); rel=PurePosixPath(name); path=build/name; need(name not in seen and '..' not in rel.parts and path.is_file() and not path.is_symlink() and digest(path)==checksum,'stock file differs'); seen.add(name)
    actual={p.relative_to(build).as_posix() for p in (build/'stock').rglob('*') if p.is_file() or p.is_symlink()}
    need(actual==seen,'stock inventory has missing or unsealed files')
    binaries=build/'native'/'SHA256SUMS'; records={}
    for row in binaries.read_text().splitlines():
        match=re.fullmatch(r'([0-9a-f]{64})  (surface-material-gallery|surface-devtools)',row); need(match is not None,'native manifest row differs'); checksum,name=match.groups(); p=binaries.parent/name; need(name not in records and p.is_file() and not p.is_symlink() and os.access(p,os.X_OK) and digest(p)==checksum,'native binary differs'); records[name]=checksum
    need(set(records)=={'surface-material-gallery','surface-devtools'},'native inventory differs')
    return {'build':str(build),'build_complete_sha256':digest(marker),'stock_manifest_sha256':digest(stock),'binary_manifest':str(binaries),'binary_manifest_sha256':digest(binaries),'gallery_binary_sha256':records['surface-material-gallery'],'devtools_binary_sha256':records['surface-devtools']}
def main():
    p=argparse.ArgumentParser(); modes=p.add_mutually_exclusive_group(required=True); modes.add_argument('--pin-source',action='store_true'); modes.add_argument('--check-source',action='store_true'); modes.add_argument('--bind-build',action='store_true'); p.add_argument('--source',type=Path); p.add_argument('--commit'); p.add_argument('--tree'); p.add_argument('--parent'); p.add_argument('--build',type=Path); p.add_argument('--out',type=Path); a=p.parse_args()
    if a.pin_source:
        need(all((a.source,a.commit,a.tree,a.parent)) and not (ROOT/'pins.json').exists() and not (ROOT/'source.sha256').exists(),'pinning needs exact source/revision and fresh files'); source=a.source.resolve(strict=True); need(source.is_relative_to(Path('/tmp').resolve()),'source must be under /tmp'); need((git(source,'rev-parse','HEAD'),git(source,'rev-parse','HEAD^{tree}'),git(source,'show','-s','--format=%P','HEAD'))==(a.commit,a.tree,a.parent) and not git(source,'status','--porcelain','--untracked-files=all'),'source not exact and clean'); names=sorted(n.decode() for n in subprocess.check_output(['git','-C',str(source),'ls-files','-z']).split(b'\0')[:-1]); need(all((source/n).is_file() and not (source/n).is_symlink() and '\n' not in n for n in names),'unsafe source inventory'); data=''.join(f'{digest(source/n)}  {n}\n' for n in names).encode(); (ROOT/'source.sha256').write_bytes(data); pin={'source':str(source),'commit':a.commit,'tree':a.tree,'parent':a.parent,'source_manifest_sha256':hashlib.sha256(data).hexdigest(),'source_files':len(names)}; (ROOT/'pins.json').write_text(json.dumps(pin,indent=2,sort_keys=True)+'\n'); print(json.dumps(source_check(),sort_keys=True)); return
    source=source_check()
    if a.check_source: print(json.dumps(source,sort_keys=True)); return
    need(a.build is not None and a.out is not None,'build and out required'); out=a.out.resolve(); need(out.parent==ROOT and not out.exists(),'config must be a fresh file in toolkit'); build=stock_check(a.build); out.write_text(json.dumps(source|build,indent=2,sort_keys=True)+'\n'); print(json.dumps({'config':str(out),'config_sha256':digest(out),**source,**build},sort_keys=True))
if __name__=='__main__': main()

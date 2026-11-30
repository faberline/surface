#!/usr/bin/env python3
"""Render guarded q96 Browser replay for explicitly pinned source and stock build."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parent
TEMPLATE = ROOT / 'templates'


def need(v, msg):
    if not v: raise ValueError(msg)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def git(source, *args):
    return subprocess.check_output(['git', '-C', str(source), *args], text=True).strip()


def replace(text, old, new, n=1):
    need(text.count(old) == n, f'template changed near {old!r}, count {text.count(old)}')
    return text.replace(old, new)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ('source', 'manifest', 'build', 'out'): p.add_argument('--'+key, type=Path, required=True)
    for key in ('commit', 'tree', 'parent', 'manifest-sha256'): p.add_argument('--'+key, required=True)
    p.add_argument('--config', action='store_true', help='Create config only after the exact stock build completes')
    a = p.parse_args()
    source, manifest, build, out = a.source.resolve(strict=True), a.manifest.resolve(strict=True), a.build.resolve(), a.out.resolve()
    need(all(re.fullmatch('[0-9a-f]{40}', x or '') for x in (a.commit,a.tree,a.parent))
         and re.fullmatch('[0-9a-f]{64}', a.manifest_sha256 or ''), 'invalid full pins')
    need(all(x.is_relative_to(Path('/tmp').resolve()) for x in (source,manifest,build,out))
         and not out.is_relative_to(source) and not build.is_relative_to(source), 'isolated /tmp paths required')
    need(git(source,'rev-parse','HEAD') == a.commit and git(source,'rev-parse','HEAD^{tree}') == a.tree
         and git(source,'show','-s','--format=%P','HEAD') == a.parent
         and not git(source,'status','--porcelain','--untracked-files=all'), 'source revision, sole parent or clean state differs')
    names=sorted(x.decode() for x in subprocess.check_output(['git','-C',str(source),'ls-files','-z']).split(b'\0')[:-1])
    need(names and len(names) == len(set(names)) and all('\n' not in n for n in names), 'invalid source inventory')
    rows=[]
    for name in names:
        path=source/name
        need(path.is_file() and not path.is_symlink(),f'bad source file: {name}')
        rows.append(f'{sha(path)}  {name}')
    need(sha(manifest)==a.manifest_sha256 and manifest.read_text().splitlines()==rows, 'source manifest differs')
    pins=dict(head=a.commit,tree=a.tree,parent=a.parent,manifest_sha256=a.manifest_sha256,files=len(names),source=str(source),build=str(build))
    if a.config:
        need(json.loads((out/'pins.json').read_text()) == pins, 'generated pins differ')
        need((build/'BUILD-COMPLETE').read_text().splitlines()==[a.tree,a.manifest_sha256], 'exact completed stock build required')
        stock=build/'stock.sha256'; runner=build/'stock/debug/surface-e2e'
        config=dict(source=str(source),source_manifest=str(manifest),source_commit=a.commit,source_tree=a.tree,
                    source_files=len(names),source_sha256=a.manifest_sha256,build_root=str(build),
                    build_manifest=str(stock),build_sha256=sha(stock),build_files=len(stock.read_text().splitlines()),
                    runner=str(runner),runner_sha256=sha(runner),web_root=str(build/'stock/web/release'))
        path=out/'config.json'
        with path.open('x') as f: f.write(json.dumps(config,indent=2,sort_keys=True)+'\n')
        print(json.dumps({'config':str(path),'sha256':sha(path)})); return
    expected={}
    for line in (ROOT/'TEMPLATES.sha256').read_text().splitlines():
        h,name=line.split('  ',1); need(re.fullmatch('[0-9a-f]{64}',h) and name not in expected,'invalid template seal'); expected[name]=h
    need(set(expected)=={x.name for x in TEMPLATE.iterdir() if x.is_file()}, 'template inventory differs')
    for name,h in expected.items(): need(sha(TEMPLATE/name)==h, f'template differs: {name}')
    s=(TEMPLATE/'browser.py').read_text()
    for old,new in [
        ('54ba3014c7d43030665f4b5f11ccc0e9a225bf96',a.commit),
        ('0e147d08a8524d49f88f89df0582ad1bb283a46b',a.tree),
        ('226323bf4423a2995cd18c113b8d6a9d0200c082',a.parent),
        ('ac2c1c723f321985dd8b8e065a8d4122658a7643dfad9aa7adb18b7677f05d33',a.manifest_sha256),
        ('Q95_SOURCE_FILES = 730',f'Q95_SOURCE_FILES = {len(names)}'),
        ('"/private/tmp/surface-md3-recovery/q95-source"','__Q96_SOURCE_PATH__'),
        ('"/private/tmp/surface-md3-recovery/q95-actual-r1-build"','__Q96_BUILD_PATH__'),
        ('from verify_icon_only_tabs import verify_icon_only_tabs','from verify_icon_only_tabs import verify_icon_only_tabs\nfrom verify_app_bar_badges import verify_app_bar_badges'),
        ('len(registry_labels) == 413','len(registry_labels) == 415'),
        ('"material_carousel::run_hero_controls", "material_tabs::run_icon_only")]',
         '"material_carousel::run_hero_controls", "material_tabs::run_icon_only", "material_badge::run_app_bar_badges")]'),
        ('    badges = (source / "e2e/src/material_badge_motion.rs").read_text()',
         '''    appbar = (source / "e2e/src/material_badge.rs").read_text()
    appbar_gallery = (source / "examples/material-gallery/src/app_bar_badge_demo.rs").read_text()
    require('["M415", "M416"]' in appbar and "material_badge::run_app_bar_badges" in module
            and "app-bar-badge-demo" in appbar_gallery and "browser-material-app-bar-badges.json" in appbar,
            "App bar badges are not registered in the stock Gallery suite")
    badges = (source / "e2e/src/material_badge_motion.rs").read_text()'''),
        ('"icon_only_tabs_reader_sha256": digest(ROOT / "verify_icon_only_tabs.py"),',
         '"icon_only_tabs_reader_sha256": digest(ROOT / "verify_icon_only_tabs.py"),\n        "app_bar_badges_reader_sha256": digest(ROOT / "verify_app_bar_badges.py"),'),
        ('    icon_only_tabs = verify_icon_only_tabs(artifacts, base["browser"])',
         '    icon_only_tabs = verify_icon_only_tabs(artifacts, base["browser"])\n    app_bar_badges = verify_app_bar_badges(artifacts, base["browser"])'),
        ('"icon_only_tabs": icon_only_tabs, "chrome_samples":',
         '"icon_only_tabs": icon_only_tabs, "app_bar_badges": app_bar_badges, "chrome_samples":'),
    ]: s=replace(s,old,new)
    s=replace(s,'range(1, 415)','range(1, 417)',3)
    s=s.replace('M1-M414','M1-M416').replace('verified-icon-only-tabs-stock.json','verified-app-bar-badges-stock.json')
    s=s.replace('Q95_', 'Q96_').replace('q95', 'q96')
    s=replace(s,'__Q96_SOURCE_PATH__',json.dumps(str(source)))
    s=replace(s,'__Q96_BUILD_PATH__',json.dumps(str(build)))
    compile(s,'browser.py','exec')
    need(not out.exists(),'output must be fresh')
    out.mkdir(mode=0o700)
    for name in expected:
        if name not in ('browser.py','replay-q95.sh'): shutil.copyfile(TEMPLATE/name,out/name)
    (out/'browser.py').write_text(s)
    shutil.copyfile(TEMPLATE/'replay-q95.sh',out/'replay-q96.sh')
    (out/'pins.json').write_text(json.dumps(pins,indent=2,sort_keys=True)+'\n')
    (out/'TOOLS.sha256').write_text(''.join(f'{sha(x)}  {x.name}\n' for x in sorted(out.iterdir())))
    print(json.dumps(pins,indent=2))


if __name__=='__main__': main()

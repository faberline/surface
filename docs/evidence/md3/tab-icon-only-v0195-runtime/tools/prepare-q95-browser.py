#!/usr/bin/env python3
"""Bind the archived headless Browser checks to the exact new Tabs source."""

import argparse
from hashlib import file_digest
import json
from pathlib import Path
import re
import shutil
import subprocess


ROOT = Path(__file__).resolve().parent
TEMPLATE = ROOT / 'q94-runtime-templates'
SOURCE = ROOT / 'q95-source'
ICON_READER = Path('/tmp/surface-q95-browser-readback-r4/verify_icon_only_tabs.py')
ICON_READER_SHA = '29fe5047247277fbd9639ad604aff673c6b8cd5782fe443f0dcc85da81cc8964'


def need(condition, detail):
    if not condition:
        raise ValueError(detail)


def sha(path):
    with path.open('rb') as stream:
        return file_digest(stream, 'sha256').hexdigest()


def git(*args):
    return subprocess.check_output(['git', '-C', str(SOURCE), *args], text=True).strip()


def safe_under_tmp(path):
    return path.is_relative_to(Path('/tmp').resolve()) and not path.is_relative_to(SOURCE)


def render_browser(build, head, tree, parent, seal, files):
    program = (TEMPLATE / 'browser.py').read_text()
    replacements = (
        ('from verify_hero_carousel import verify_hero_carousel',
         'from verify_hero_carousel import verify_hero_carousel\n'
         'from verify_icon_only_tabs import verify_icon_only_tabs'),
        ('range(1, 413)', 'range(1, 415)'), ('M1-M412', 'M1-M414'),
        ('len(registry_labels) == 411', 'len(registry_labels) == 413'),
        ('d8a1466cb2f06cef326a08dc2ba7a82aa71093dd', head),
        ('4f6a626fc1aea35505bc7988defcc88e39835fbd', tree),
        ('18530a9a3a8a2d2ec09280f51288671112239042bac0bc8653a5bb63993bf178', seal),
        ('Q94_SOURCE_FILES = 730', f'Q94_SOURCE_FILES = {files}'),
        ('/private/tmp/surface-md3-v0194-actual-main.20261130/runtime-kit/build-r2', str(build)),
        ('/private/tmp/surface-md3-v0194-actual-main.20261130/surface', str(SOURCE)),
        ('    badges = (source / "e2e/src/material_badge_motion.rs").read_text()',
         '''    icons_gallery = (source / "examples/material-gallery/src/tabs_demo.rs").read_text()
    require('["M413", "M414"]' in tabs and "material_tabs::run_icon_only" in module
            and "TabItem::icon_only(" in icons_gallery,
            "icon-only Tabs are not registered in the stock Gallery suite")
    badges = (source / "e2e/src/material_badge_motion.rs").read_text()'''),
        ('"material_carousel::run_hero_controls")]',
         '"material_carousel::run_hero_controls", "material_tabs::run_icon_only")]'),
        ('    require(not status, "q94 source checkout is not clean")',
         f'''    require(not status, "q94 source checkout is not clean")
    ancestry = subprocess.check_output(
        ["git", "-C", str(source), "show", "-s", "--format=%P", "HEAD"], text=True).strip()
    require(ancestry == "{parent}", "q95 source parent differs")'''),
        ('"hero_carousel_reader_sha256": digest(ROOT / "verify_hero_carousel.py"),',
         '"hero_carousel_reader_sha256": digest(ROOT / "verify_hero_carousel.py"),\n'
         '        "icon_only_tabs_reader_sha256": digest(ROOT / "verify_icon_only_tabs.py"),'),
        ('    hero_carousel = verify_hero_carousel(artifacts, base["browser"])',
         '    hero_carousel = verify_hero_carousel(artifacts, base["browser"])\n'
         '    icon_only_tabs = verify_icon_only_tabs(artifacts, base["browser"])'),
        ('"hero_carousel": hero_carousel, "chrome_samples":',
         '"hero_carousel": hero_carousel, "icon_only_tabs": icon_only_tabs, "chrome_samples":'),
        ('verified-hero-carousel-stock.json', 'verified-icon-only-tabs-stock.json'),
    )
    for old, changed in replacements:
        need(old in program, f'Browser template changed near {old!r}')
        program = program.replace(old, changed)
    program = program.replace('q94', 'q95').replace('Q94_', 'Q95_')
    compile(program, 'browser.py', 'exec')
    return program


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--manifest', type=Path, required=True)
    parser.add_argument('--build', type=Path, required=True)
    parser.add_argument('--out', type=Path, required=True)
    parser.add_argument('--config', action='store_true', help='Pin built binaries in the existing generated kit.')
    args = parser.parse_args()
    out, build, manifest = args.out.resolve(), args.build.resolve(), args.manifest.resolve(strict=True)
    need(all(safe_under_tmp(p) for p in (out, build, manifest)), 'Use isolated scratch paths.')
    head, tree = git('rev-parse', 'HEAD', 'HEAD^{tree}').splitlines()
    parent = git('show', '-s', '--format=%P', 'HEAD')
    need(re.fullmatch('[0-9a-f]{40}', parent), 'The exact candidate needs one parent.')
    need(not git('--no-optional-locks', 'status', '--porcelain', '--untracked-files=all'),
         'The candidate source is dirty.')
    rows = manifest.read_text().splitlines()
    files = git('ls-files').splitlines()
    need(len(rows) == len(files), 'The source manifest count differs.')
    for entry, name in zip(rows, files):
        path = SOURCE / name
        need(path.is_file() and not path.is_symlink() and entry == f'{sha(path)}  {name}',
             f'The source manifest differs at {name}.')
    seal = sha(manifest)
    pins = {'head': head, 'tree': tree, 'parent': parent, 'manifest_sha256': seal, 'files': len(files)}

    if args.config:
        need(pins == json.loads((out / 'pins.json').read_text()), 'The generated kit pins differ.')
        need((build / 'BUILD-COMPLETE').read_text().splitlines() == [tree, seal],
             'A complete build of the exact source is required.')
        runner, stock = build / 'stock/debug/surface-e2e', build / 'stock.sha256'
        config = {'source': str(SOURCE), 'source_manifest': str(manifest), 'source_commit': head,
                  'source_tree': tree, 'source_files': len(files), 'source_sha256': seal,
                  'build_root': str(build), 'build_manifest': str(stock), 'build_sha256': sha(stock),
                  'build_files': len(stock.read_text().splitlines()), 'runner': str(runner),
                  'runner_sha256': sha(runner), 'web_root': str(build / 'stock/web/release')}
        path = out / 'config.json'
        with path.open('x') as stream:
            stream.write(json.dumps(config, indent=2, sort_keys=True) + '\n')
        print(sha(path))
        return

    need(sha(ICON_READER) == ICON_READER_SHA, 'The independent icon Tabs reader differs.')
    program = render_browser(build, head, tree, parent, seal, len(files))
    out.mkdir(mode=0o700)
    for row in (TEMPLATE / 'TOOLS.sha256').read_text().splitlines():
        expected, name = row.split('  ', 1)
        path = TEMPLATE / name
        need(sha(path) == expected, f'The archived Browser tool differs: {name}')
        if path.name not in {'browser.py', 'replay-q94.sh'}:
            shutil.copyfile(path, out / path.name)
    shutil.copyfile(TEMPLATE / 'replay-q94.sh', out / 'replay-q95.sh')
    shutil.copyfile(ICON_READER, out / ICON_READER.name)
    (out / 'browser.py').write_text(program)
    (out / 'pins.json').write_text(json.dumps(pins, indent=2, sort_keys=True) + '\n')
    (out / 'TOOLS.sha256').write_text(''.join(f'{sha(file)}  {file.name}\n' for file in sorted(out.iterdir())))
    print(json.dumps(pins))


if __name__ == '__main__':
    main()

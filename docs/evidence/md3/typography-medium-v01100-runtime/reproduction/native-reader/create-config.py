#!/usr/bin/env python3
"""Check exact q100 source or bind a completed q100 stock/native build."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent
KIT = ROOT.parent
SOURCE = Path('/tmp/surface-md3-recovery/q100-on-q99-merged-main')
MANIFEST = KIT / 'source.sha256'
COMMIT = '7376bcf2ba3ca8b95f2697d1e156de41191dadc8'
TREE = '05cf479c301c2943817bfb1125cdd1f21af7d478'
PARENT = '39149874144ba4a739e14a611232ce99156addde'
SOURCE_SHA = '0b6ce1ecc8058709e5104c176797406266c5cb9e63d299010ff6c7d03b6a92d6'
FILES = 737
REQUIRED = {
    'examples/material-gallery/src/lib.rs': (
        'font-weight-demo-show', 'font-weight-demo-back', 'font-weight-demo-theme',
        'font-weight-demo', 'font-weight-demo-regular', 'font-weight-demo-medium',
        'font-weight-demo-bold', 'Surface 繁體中文', 'Message::Section(3)',
    ),
    'e2e/src/material_typography.rs': (
        'section-3', 'font-weight-demo-show', 'font-weight-demo-back',
        'font-weight-demo-regular', 'font-weight-demo-medium', 'font-weight-demo-bold',
        'Surface 繁體中文', '400', '500', '700', '16.', '24.',
    ),
}

def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

def need(ok, message):
    if not ok:
        raise SystemExit(message)

def git(*args):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0')
    return subprocess.check_output(['git', '-C', str(SOURCE), *args], text=True, env=env).strip()

def source_check():
    need(SOURCE.is_dir() and MANIFEST.is_file(), 'q100 source or manifest is missing')
    need((git('rev-parse', 'HEAD'), git('rev-parse', 'HEAD^{tree}'), git('show', '-s', '--format=%P', 'HEAD'))
         == (COMMIT, TREE, PARENT), 'q100 source commit, tree, or parent differs')
    tracked = git('ls-files', '-z')
    names = [x for x in tracked.split('\0') if x]
    need(len(names) == FILES and not git('status', '--porcelain', '--untracked-files=all'),
         'q100 source is dirty or tracked file count differs')
    raw = MANIFEST.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == SOURCE_SHA, 'q100 manifest digest differs')
    rows = raw.decode('utf-8').splitlines()
    row_names = [row.split('  ', 1)[1] if '  ' in row else '' for row in rows]
    need(len(rows) == FILES and row_names == sorted(row_names),
         'q100 manifest rows are not a sorted 737-file list')
    seen = set()
    for row in rows:
        match = re.fullmatch(r'([0-9a-f]{64})  (.+)', row)
        need(match is not None, 'malformed q100 source manifest row')
        checksum, name = match.groups()
        rel = PurePosixPath(name)
        path = SOURCE / name
        need(rel.as_posix() == name and not rel.is_absolute() and '..' not in rel.parts
             and name not in seen and path.is_file() and not path.is_symlink(),
             f'unsafe or missing source path: {name}')
        need(digest(path) == checksum, f'q100 source file hash differs: {name}')
        seen.add(name)
    for relative, needles in REQUIRED.items():
        text = (SOURCE / relative).read_text(encoding='utf-8')
        need(all(n in text for n in needles), f'q100 typography source entry differs: {relative}')
    return {'source_commit': COMMIT, 'source_tree': TREE, 'source_parent': PARENT,
            'source_files': FILES, 'source_manifest_sha256': SOURCE_SHA}

def stock_check(build):
    build = build.resolve(strict=True)
    need(build.is_relative_to(KIT), 'build must stay under q100-on-q99-merged-main-runtime')
    marker = build / 'BUILD-COMPLETE'
    need(marker.read_text().splitlines() == [TREE, SOURCE_SHA], 'stock build marker differs')
    stock = build / 'stock.sha256'
    need(stock.is_file(), 'stock build inventory is missing')
    stock_rows = stock.read_text().splitlines()
    need(stock_rows and all(re.fullmatch(r'[0-9a-f]{64}  stock/.+', row) for row in stock_rows),
         'stock inventory rows differ')
    for row in stock_rows:
        checksum, name = row.split('  ', 1)
        rel = PurePosixPath(name)
        path = build / name
        need(rel.as_posix() == name and '..' not in rel.parts and path.is_file()
             and not path.is_symlink() and digest(path) == checksum,
             f'stock build file differs: {name}')
    binaries = build / 'native' / 'SHA256SUMS'
    binary_sha = digest(binaries)
    records = {}
    for row in binaries.read_text().splitlines():
        match = re.fullmatch(r'([0-9a-f]{64})  (surface-material-gallery|surface-devtools)', row)
        need(match is not None, 'native binary manifest has an unexpected row')
        checksum, name = match.groups()
        path = binaries.parent / name
        need(name not in records and path.is_file() and not path.is_symlink()
             and os.access(path, os.X_OK) and digest(path) == checksum,
             f'native executable differs: {name}')
        records[name] = checksum
    need(set(records) == {'surface-material-gallery', 'surface-devtools'},
         'native manifest must contain Gallery and DevTools only')
    return {'build': str(build), 'build_complete_sha256': digest(marker),
            'stock_manifest': str(stock), 'stock_manifest_sha256': digest(stock),
            'binary_manifest': str(binaries), 'binary_manifest_sha256': binary_sha,
            'gallery_binary_sha256': records['surface-material-gallery'],
            'devtools_binary_sha256': records['surface-devtools']}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    mode = p.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check-source', action='store_true')
    mode.add_argument('--bind-build', action='store_true')
    p.add_argument('--build', type=Path)
    p.add_argument('--out', type=Path)
    a = p.parse_args()
    source = source_check()
    if a.check_source:
        need(a.build is None and a.out is None, '--check-source takes no build or output path')
        print(json.dumps({'status': 'PASS', **source}, sort_keys=True))
        return
    need(a.build is not None and a.out is not None, '--bind-build needs --build and --out')
    out = a.out.resolve()
    need(out.parent == ROOT and not out.exists(), 'config must be a fresh file in native-reader')
    build = stock_check(a.build)
    config = {'source': str(SOURCE), 'source_commit': COMMIT, 'source_tree': TREE,
              'source_parent': PARENT, 'source_files': FILES,
              'source_manifest': str(MANIFEST), 'source_manifest_sha256': SOURCE_SHA, **build}
    with out.open('x', encoding='utf-8') as f:
        json.dump(config, f, indent=2, sort_keys=True)
        f.write('\n')
    print(json.dumps({'status': 'PASS', 'config': str(out),
                      'config_sha256': digest(out), **source,
                      'binary_manifest_sha256': build['binary_manifest_sha256']}, sort_keys=True))

if __name__ == '__main__':
    main()

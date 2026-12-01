#!/usr/bin/env python3
"""Check the exact q106 progress-thickness source and bind its stock native build."""
import argparse
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parent
SOURCE = Path('/tmp/surface-md3-recovery/progress-v01103-after-fab')
MANIFEST = ROOT / 'source.sha256'
COMMIT = '5bb98fb15a6b3ea7a540da5eb2f35d97949a8aa8'
TREE = 'fdb24a7103bcf169ac85380bd3ac69ae8b3d271d'
PARENT = '51c37ec81c77fa5f38135b95e8c2205cc1d18c4c'
SOURCE_SHA = '7c03df469a2f1a6ea968d62b52e061050ba40fbcb92e08444f3a889c25a4ee8d'
FILES = 789
REQUIRED = {
    'examples/material-gallery/src/progress_demo.rs': (
        'progress-thickness-linear-default', 'progress-thickness-linear-eight',
        'progress-thickness-linear-wave', 'progress-thickness-circular-default',
        'progress-thickness-circular-eight', 'progress-thickness-circular-wave',
        'ProgressIndicatorThickness', 'active: 8.', 'track: 8.',
        'progress-mode-unknown', 'progress-value-100', 'progress-rtl',
        'progress-scale', 'progress-motion',
    ),
    'crates/surface-material/src/progress_indicator/linear.rs': (
        'ProgressIndicatorThickness', 'linear_progress_indicator_with_style',
    ),
    'crates/surface-material/src/progress_indicator/circular.rs': (
        'ProgressIndicatorThickness', 'circular_progress_indicator_with_style',
    ),
    'e2e/src/material_progress.rs': (
        'M429', 'M430', 'progress-thickness-linear-default',
        'progress-thickness-circular-wave', 'THICKNESS_STEPS',
    ),
}

def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b''):
            h.update(block)
    return h.hexdigest()

def need(condition, message):
    if not condition:
        raise SystemExit(message)

def git(*args):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0')
    return subprocess.check_output(['git', '-C', str(SOURCE), *args],
                                   text=True, env=env).strip()

def source_check():
    need(SOURCE.is_dir() and MANIFEST.is_file(), 'q106 source or manifest is missing')
    need((git('rev-parse', 'HEAD'), git('rev-parse', 'HEAD^{tree}'),
          git('show', '-s', '--format=%P', 'HEAD')) == (COMMIT, TREE, PARENT),
         'q106 source commit, tree, or sole parent differs')
    names = [name for name in git('ls-files', '-z').split('\0') if name]
    need(len(names) == FILES and not git('status', '--porcelain', '--untracked-files=all'),
         'q106 source is dirty or tracked file count differs')
    raw = MANIFEST.read_bytes()
    need(hashlib.sha256(raw).hexdigest() == SOURCE_SHA, 'q106 source manifest digest differs')
    rows = raw.decode('utf-8').splitlines()
    row_names = [row.split('  ', 1)[1] if '  ' in row else '' for row in rows]
    need(len(rows) == FILES and row_names == sorted(row_names),
         'q106 manifest rows are not a sorted 789-file list')
    seen = set()
    for row in rows:
        match = re.fullmatch(r'([0-9a-f]{64})  (.+)', row)
        need(match is not None, 'malformed q106 manifest row')
        checksum, name = match.groups()
        rel = PurePosixPath(name)
        path = SOURCE / name
        need(rel.as_posix() == name and not rel.is_absolute() and '..' not in rel.parts
             and name not in seen and path.is_file() and not path.is_symlink(),
             f'unsafe or missing source path: {name}')
        need(digest(path) == checksum, f'q106 source file hash differs: {name}')
        seen.add(name)
    for relative, markers in REQUIRED.items():
        text = (SOURCE / relative).read_text(encoding='utf-8')
        need(all(marker in text for marker in markers),
             f'q106 progress thickness entry differs: {relative}')
    return {'source_commit': COMMIT, 'source_tree': TREE, 'source_parent': PARENT,
            'source_files': FILES, 'source_manifest_sha256': SOURCE_SHA}

def stock_check(build_path):
    build = build_path.resolve(strict=True)
    marker = build / 'BUILD-COMPLETE'
    need(marker.is_file() and marker.read_text().splitlines() == [TREE, SOURCE_SHA],
         'stock build marker must bind q106 tree and source manifest')
    stock = build / 'stock.sha256'
    need(stock.is_file(), 'stock build file inventory is missing')
    rows = stock.read_text().splitlines()
    need(rows and all(re.fullmatch(r'[0-9a-f]{64}  stock/.+', row) for row in rows),
         'stock build inventory rows differ')
    for row in rows:
        checksum, name = row.split('  ', 1)
        rel = PurePosixPath(name)
        path = build / name
        need(rel.as_posix() == name and '..' not in rel.parts and path.is_file()
             and not path.is_symlink() and digest(path) == checksum,
             f'stock build file differs: {name}')
    binary_manifest = build / 'native' / 'SHA256SUMS'
    need(binary_manifest.is_file(), 'native executable manifest is missing')
    binaries = {}
    for row in binary_manifest.read_text().splitlines():
        match = re.fullmatch(r'([0-9a-f]{64})  (surface-material-gallery|surface-devtools)', row)
        need(match is not None, 'native executable manifest has an unexpected row')
        checksum, name = match.groups()
        binary = binary_manifest.parent / name
        need(name not in binaries and binary.is_file() and not binary.is_symlink()
             and os.access(binary, os.X_OK) and digest(binary) == checksum,
             f'native executable differs: {name}')
        binaries[name] = checksum
    need(set(binaries) == {'surface-material-gallery', 'surface-devtools'},
         'manifest must contain Gallery and DevTools only')
    return {'build': str(build), 'build_marker_sha256': digest(marker),
            'stock_manifest': str(stock), 'stock_manifest_sha256': digest(stock),
            'binary_manifest': str(binary_manifest),
            'binary_manifest_sha256': digest(binary_manifest),
            'gallery_binary_sha256': binaries['surface-material-gallery'],
            'devtools_binary_sha256': binaries['surface-devtools']}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check-source', action='store_true')
    mode.add_argument('--bind-build', action='store_true')
    parser.add_argument('--build', type=Path)
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    source = source_check()
    if args.check_source:
        need(args.build is None and args.out is None, '--check-source takes no other paths')
        print(json.dumps({'status': 'PASS', **source}, sort_keys=True))
        return
    need(args.build is not None and args.out is not None, '--bind-build needs --build and --out')
    out = args.out.resolve()
    need(out.parent == ROOT and not out.exists(), 'config must be a fresh file in native-reader')
    build = stock_check(args.build)
    config = {'source': str(SOURCE), 'source_commit': COMMIT, 'source_tree': TREE,
              'source_parent': PARENT, 'source_files': FILES,
              'source_manifest': str(MANIFEST), 'source_manifest_sha256': SOURCE_SHA,
              **build}
    with out.open('x', encoding='utf-8') as stream:
        json.dump(config, stream, indent=2, sort_keys=True)
        stream.write('\n')
    print(json.dumps({'status': 'PASS', 'config': str(out),
                      'config_sha256': digest(out), **source,
                      'binary_manifest_sha256': build['binary_manifest_sha256']}, sort_keys=True))

if __name__ == '__main__':
    main()

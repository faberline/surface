#!/usr/bin/env python3
"""Create dynamic clean-source and stock-build pins for the q86 Browser kit."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess

TMP = Path('/tmp').resolve()
HEX = re.compile(r'^[0-9a-f]{64}$')


def sha(path):
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def rows(path):
    result = {}
    names = []
    for line in Path(path).read_text().splitlines():
        stamp, name = line.split('  ', 1)
        rel = PurePosixPath(name)
        if (not HEX.fullmatch(stamp) or rel.is_absolute() or '..' in rel.parts
                or rel.as_posix() != name or name in result):
            raise ValueError(f'unsafe or invalid manifest row: {name}')
        result[name] = stamp
        names.append(name)
    if not result or names != sorted(names):
        raise ValueError('manifest is empty or unsorted')
    return result


def check_files(root, expected):
    root = root.resolve(strict=True)
    for name, stamp in expected.items():
        path = root / name
        if (not path.is_file() or path.is_symlink() or not path.resolve().is_relative_to(root)
                or sha(path) != stamp):
            raise ValueError(f'manifest member differs: {path}')


def git(source, *args):
    return subprocess.check_output(['git', '-C', str(source), *args], text=True).strip()


def bind(args):
    source = args.source.resolve(strict=True)
    manifest = args.source_manifest.resolve(strict=True)
    build = args.build.resolve(strict=True)
    output = args.output.resolve()
    if not all(path.is_relative_to(TMP) for path in (source, manifest, build, output)):
        raise ValueError('source, manifest, build and output must stay under /tmp')
    if output.exists():
        raise ValueError('choose a new config output path')
    source_rows = rows(manifest)
    if len(source_rows) != 721:
        raise ValueError(f'expected the reviewed 721-file source manifest; got {len(source_rows)}')
    check_files(source, source_rows)
    actual = {p.relative_to(source).as_posix() for p in source.rglob('*')
              if (p.is_file() or p.is_symlink()) and '.git' not in p.relative_to(source).parts}
    if actual != set(source_rows):
        raise ValueError('source tree has files outside its manifest')
    commit, tree = git(source, 'rev-parse', 'HEAD', 'HEAD^{tree}').splitlines()
    if git(source, '--no-optional-locks', 'status', '--porcelain'):
        raise ValueError('source checkout is not clean')
    stock_manifest = build / 'stock.sha256'
    stock = rows(stock_manifest)
    if not stock or any(not name.startswith('stock/') for name in stock):
        raise ValueError('stock manifest contains non-stock paths')
    check_files(build, stock)
    actual_stock = {p.relative_to(build).as_posix() for p in (build / 'stock').rglob('*')
                    if p.is_file() or p.is_symlink()}
    if actual_stock != set(stock):
        raise ValueError('stock build has files outside its manifest')
    runner = build / 'stock/debug/surface-e2e'
    runner_key = runner.relative_to(build).as_posix()
    if stock.get(runner_key) != sha(runner):
        raise ValueError('stock runner is not pinned by the manifest')
    if not runner.stat().st_mode & 0o111:
        raise ValueError('stock runner is not executable')
    if (build / 'BUILD-COMPLETE').read_text().splitlines() != [tree, sha(manifest)]:
        raise ValueError('build marker does not match this clean source')
    if not any(name.startswith('stock/web/release/material-gallery/') for name in stock):
        raise ValueError('stock Material Gallery files are missing')
    config = {
        'source': str(source), 'source_manifest': str(manifest),
        'source_commit': commit, 'source_tree': tree, 'source_sha256': sha(manifest),
        'source_files': len(source_rows), 'build_root': str(build),
        'build_manifest': str(stock_manifest), 'build_sha256': sha(stock_manifest),
        'build_files': len(stock), 'runner': str(runner), 'runner_sha256': sha(runner),
        'web_root': str(build / 'stock/web/release'),
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open('x', encoding='utf-8') as stream:
        stream.write(json.dumps(config, indent=2, sort_keys=True) + '\n')
    print(json.dumps({'config': str(output), 'sha256': sha(output),
                      'source_commit': commit, 'source_tree': tree,
                      'source_files': len(source_rows), 'stock_files': len(stock)}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, required=True)
    parser.add_argument('--source-manifest', type=Path, required=True)
    parser.add_argument('--build', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    bind(parser.parse_args())


if __name__ == '__main__':
    main()

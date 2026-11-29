"""Bind q91's exact source and completed stock/native build receipts."""
import argparse
from hashlib import file_digest
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent
PINS = json.loads((ROOT / 'pins-foreground.json').read_text())
SOURCE = Path(PINS['source']).resolve(strict=True)
MANIFEST = Path(PINS['source_manifest']).resolve(strict=True)
EXPECTED_COMMIT = PINS['head']
EXPECTED_TREE = PINS['tree']
EXPECTED_MANIFEST = PINS['source_manifest_sha256']
EXPECTED_PARENT = PINS['parent']
EXPECTED_FILES = PINS['source_files']
BUILD_SCRIPT_SHA = PINS['build_script_sha256']
if BUILD_SCRIPT_SHA != '49631f2352013ed3193a080cc7b203f96321d29bcab955baecefa9501f3a8ac6':
    raise SystemExit('foreground build script hash differs from the fixed pin')


def sha(path):
    with path.open('rb') as stream:
        return file_digest(stream, 'sha256').hexdigest()


def git(*args):
    return subprocess.check_output(['git', '-C', str(SOURCE), *args], text=True).strip()


def manifest_rows(path):
    rows = {}
    for line in path.read_text().splitlines():
        digest, name = line.split('  ', 1)
        if not re.fullmatch(r'[0-9a-f]{64}', digest) or name in rows:
            raise SystemExit(f'invalid source manifest row: {line}')
        rows[name] = digest
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build', type=Path, default=Path(PINS['build_root']))
    args = parser.parse_args()
    build = args.build.resolve(strict=True)
    commit, tree, parent = git('rev-parse', 'HEAD', 'HEAD^{tree}', 'HEAD^').splitlines()
    if parent != EXPECTED_PARENT: raise SystemExit('q91 parent differs')
    if (commit, tree) != (EXPECTED_COMMIT, EXPECTED_TREE):
        raise SystemExit('pinned source commit/tree changed')
    if git('--no-optional-locks', 'status', '--porcelain', '--untracked-files=all'):
        raise SystemExit('q91 source checkout is dirty')
    if sha(MANIFEST) != EXPECTED_MANIFEST:
        raise SystemExit('pinned source manifest SHA changed')
    rows = manifest_rows(MANIFEST)
    tracked = git('ls-tree', '-r', '--name-only', 'HEAD').splitlines()
    if len(rows) != EXPECTED_FILES or set(rows) != set(tracked):
        raise SystemExit('pinned source file inventory differs')
    checked = subprocess.run(['shasum', '-a', '256', '-c', str(MANIFEST)], cwd=SOURCE,
                             stdout=subprocess.DEVNULL)
    if checked.returncode:
        raise SystemExit('q91 source manifest verification failed')
    marker = (build / 'BUILD-COMPLETE').read_text().splitlines()
    if marker != [tree, EXPECTED_MANIFEST]:
        raise SystemExit('build marker is not for the exact q91 tree and source manifest')
    for phase in ('stock', 'metal'):
        if (build / f'{phase}-complete').read_text().splitlines() != marker:
            raise SystemExit(f'{phase} marker is not for the exact q91 tree and source manifest')
    source_log = (build / 'source-before.log').read_bytes()
    for name in ('source-after.log', 'source-stock-after.log', 'source-metal-after.log'):
        if (build / name).read_bytes() != source_log:
            raise SystemExit(f'{name} does not match the pinned source inventory')
    if sha(ROOT / 'build-foreground.sh') != BUILD_SCRIPT_SHA:
        raise SystemExit('foreground build reproduction script differs from its pin')
    stock = build / 'stock.sha256'
    native = build / 'native/SHA256SUMS'
    runner = build / 'stock/debug/surface-e2e'
    if not stock.is_file() or not native.is_file() or not runner.is_file():
        raise SystemExit('completed stock build or native binary manifest for this pin is missing')
    stock_rows = manifest_rows(stock)
    if len(stock_rows) != 5 or 'stock/debug/surface-e2e' not in stock_rows:
        raise SystemExit('q91 stock Web/E2E manifest inventory differs')
    verified = subprocess.run(['shasum', '-a', '256', '-c', str(stock)], cwd=build,
                              stdout=subprocess.DEVNULL)
    if verified.returncode:
        raise SystemExit('q91 stock build manifest verification failed')
    native_rows = manifest_rows(native)
    if set(native_rows) != {'surface-material-gallery', 'surface-devtools'}:
        raise SystemExit('q91 native manifest inventory differs')
    for name, expected in native_rows.items():
        binary = build / 'native' / name
        if sha(binary) != expected or not binary.stat().st_mode & 0o111:
            raise SystemExit(f'q91 native binary differs: {name}')
    common = {'source': str(SOURCE), 'source_manifest': str(MANIFEST),
              'source_sha256': EXPECTED_MANIFEST, 'source_files': EXPECTED_FILES,
              'source_commit': EXPECTED_COMMIT, 'source_tree': EXPECTED_TREE}
    browser = {**common, 'build_root': str(build), 'build_manifest': str(stock),
               'build_sha256': sha(stock), 'build_files': len(stock_rows),
               'runner': str(runner), 'runner_sha256': sha(runner),
               'web_root': str(build / 'stock/web/release')}
    native_config = {key: common[key] for key in ('source', 'source_commit', 'source_tree', 'source_files')}
    native_config.update({'binary_manifest': str(native), 'binary_sha256': sha(native)})
    targets = ((ROOT / 'browser/config-foreground.json', browser),
               (ROOT / 'native/config-foreground.json', native_config))
    for target, payload in targets:
        with target.open('x', encoding='utf-8') as stream:
            stream.write(json.dumps(payload, indent=2, sort_keys=True) + '\n')
        print(f'{sha(target)}  {target}')


if __name__ == '__main__':
    main()

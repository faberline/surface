#!/usr/bin/env python3
"""Stage q95 portable proof only after live input and independent readbacks pass."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HEX40 = re.compile(r'[0-9a-f]{40}\Z')
HEX64 = re.compile(r'[0-9a-f]{64}\Z')
Q94_CANDIDATE = 'd8a1466cb2f06cef326a08dc2ba7a82aa71093dd'


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def obj(path):
    return json.loads(path.read_text(encoding='utf-8'))


def git(source, *args):
    return subprocess.check_output(['git', '-C', str(source), *args], text=True,
                                   env={**os.environ, 'GIT_OPTIONAL_LOCKS': '0'}).strip()


def run(argv):
    result = subprocess.run(argv, text=True, capture_output=True)
    need(result.returncode == 0, f'verifier failed: {argv[0]}: {result.stderr[-3000:]}')
    return result.stdout


def entries(root):
    result = {}
    for p in sorted(root.rglob('*'), key=lambda path: path.relative_to(root).as_posix()):
        need(not p.is_symlink(), f'symlink not permitted: {p}')
        if p.is_file():
            result[p.relative_to(root).as_posix()] = sha(p)
    return result


def copytree(source, destination):
    entries(source)
    shutil.copytree(source, destination)
    need(entries(source) == entries(destination), f'copy changed: {source}')


def copy_build_receipts(build, destination):
    destination.mkdir()
    for path in sorted(build.iterdir()):
        if path.is_file():
            need(not path.is_symlink(), f'build receipt is a symlink: {path}')
            shutil.copyfile(path, destination / path.name)
            need(sha(path) == sha(destination / path.name), f'build receipt copy differs: {path.name}')
    copytree(build / 'gpu', destination / 'gpu')
    (destination / 'native').mkdir()
    shutil.copyfile(build / 'native/SHA256SUMS', destination / 'native/SHA256SUMS')


def check_log(path, pattern):
    text = path.read_text(errors='replace')
    need(bool(text) and not re.search(r'(^|\n)(error:|error\[|FAILED|test result: FAILED)', text),
         f'failure or empty log: {path}')
    need(re.search(pattern, text, re.M) is not None, f'completion proof missing: {path}')
    return text


def stage(a):
    source = a.source.resolve(strict=True)
    build = a.build.resolve(strict=True)
    browser = a.browser_run.resolve(strict=True)
    native = a.native_run.resolve(strict=True)
    btools = a.browser_tools.resolve(strict=True)
    ntools = a.native_tools.resolve(strict=True)
    out = a.out.resolve()
    need(not out.exists() and out.is_relative_to(Path('/tmp').resolve()), 'output must be fresh under /tmp')
    need(HEX40.fullmatch(a.commit) and HEX40.fullmatch(a.tree) and HEX40.fullmatch(a.parent)
         and a.parent != Q94_CANDIDATE, 'invalid final source or actual squash parent pin')
    pr = obj(a.pr_metadata)
    need(pr.get('number') == 277 and pr.get('merged') is True and pr.get('state') == 'closed'
         and pr.get('merge_commit_sha') == a.parent
         and pr.get('head', {}).get('sha') == Q94_CANDIDATE
         and pr.get('base', {}).get('ref') == 'main', 'PR 277 metadata does not bind the actual squash')
    need(git(source, 'rev-parse', 'HEAD') == a.commit
         and git(source, 'rev-parse', 'HEAD^{tree}') == a.tree
         and git(source, 'show', '-s', '--format=%P', 'HEAD') == a.parent
         and not git(source, 'status', '--porcelain', '--untracked-files=all'), 'source revision, sole parent or clean status differs')
    tracked = subprocess.check_output(['git', '-C', str(source), 'ls-files', '-z']).split(b'\0')[:-1]
    names = [p.decode('utf-8') for p in tracked]
    need(names and len(names) == len(set(names)) and all('\n' not in n for n in names), 'invalid source inventory')
    rows = []
    for name in sorted(names):
        p = source / name
        need(p.is_file() and not p.is_symlink(), f'unsupported or missing source file: {name}')
        rows.append(f'{sha(p)}  {name}\n')
    manifest = ''.join(rows).encode()
    source_sha = hashlib.sha256(manifest).hexdigest()
    bc, nc = obj(a.browser_config), obj(a.native_config)
    need((bc.get('source_commit'), bc.get('source_tree'), bc.get('source_files'), bc.get('source_sha256'))
         == (a.commit, a.tree, len(names), source_sha), 'Browser config source differs')
    need((nc.get('source_commit'), nc.get('source_tree'), nc.get('source_files'))
         == (a.commit, a.tree, len(names)), 'native config source differs')
    need(Path(bc['source']).resolve() == source and Path(nc['source']).resolve() == source
         and Path(bc['build_root']).resolve() == build
         and Path(nc['binary_manifest']).resolve() == (build / 'native/SHA256SUMS').resolve(),
         'configs refer to different inputs')
    need((build / 'BUILD-COMPLETE').read_text().splitlines() == [a.tree, source_sha], 'stock build marker differs')
    check = check_log(build / 'check.log', r'test result: ok\.')
    trace = check if 'wasm32-unknown-unknown' in check else check_log(
        build / 'check-command-trace.log', r'test result: ok\.')
    need('provenance' in check.lower() and len(re.findall(
        r'^\+ cap cargo check --locked --target wasm32-unknown-unknown ', trace, re.M)) == 3,
         'stock check lacks provenance or the three Wasm checks')
    for name in ('native.log', 'web.log'):
        check_log(build / name, r'(Finished|built|Build|Compiling)')
    for name in ('offscreen.log', 'text-selection.log'):
        log = check_log(build / 'gpu' / name, r'test result: ok\. [1-9][0-9]* passed; 0 failed;')
        need('Metal' in log or 'metal' in log, f'Metal adapter not established: {name}')
    need((build / 'gpu/gpu-offscreen.png').is_file(), 'GPU original screenshot missing')
    need((build / 'source-stock-before.log').read_bytes() == (build / 'source-stock-after.log').read_bytes(),
         'source stock pre/post checks differ')
    run([sys.executable, '-B', str(btools / 'browser.py'), '--config', str(a.browser_config),
         '--config-sha256', sha(a.browser_config), '--out', str(browser), '--verify'])
    native_sha = sha(native / 'SHA256SUMS')
    run([str(ntools / 'replay-native.sh'), 'verify', str(a.native_config), str(native), native_sha])
    for f in (browser / 'artifacts').glob('browser-material*.json'):
        payload = obj(f)
        for key in ('errors', 'compact_errors'):
            need(key not in payload or payload[key] in ([], [[], []]), f'{f.name} {key} is nonempty')
    need(obj(browser / 'artifacts/browser-material-tab-system-colors.json').get('compact_errors') == [],
         'inherited compact Browser errors receipt missing')
    out.mkdir(mode=0o700)
    (out / 'source').mkdir()
    for name in names:
        destination = out / 'source' / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source / name, destination)
        need(sha(destination) == sha(source / name), f'source copy differs: {name}')
    (out / 'source.sha256').write_bytes(manifest)
    (out / 'source.commit').write_bytes(subprocess.check_output(['git', '-C', str(source), 'cat-file', 'commit', a.commit]))
    copy_build_receipts(build, out / 'build')
    (out / 'browser').mkdir()
    for name in ('artifacts', 'guard-ledger'):
        copytree(browser / name, out / 'browser' / name)
    for name in ('runner.log', 'headless-window-observation.json', 'invocation.json', 'inputs-after.json', 'verified-icon-only-tabs-stock.json'):
        shutil.copyfile(browser / name, out / 'browser' / name)
    copytree(btools, out / 'browser-tools')
    copytree(native, out / 'native')
    copytree(ntools, out / 'native-tools')
    shutil.copyfile(a.browser_config, out / 'browser-config.json')
    shutil.copyfile(a.native_config, out / 'native-config.json')
    shutil.copyfile(a.pr_metadata, out / 'pr-277.json')
    pins = {'commit': a.commit, 'tree': a.tree, 'parent': a.parent, 'source_sha256': source_sha,
            'source_files': len(names), 'browser_run_original': str(browser),
            'native_evidence_sha256': native_sha}
    (out / 'pins.json').write_text(json.dumps(pins, indent=2, sort_keys=True) + '\n')
    shutil.copyfile(Path(__file__).resolve(), out / 'verify-package.py')
    # Re-read copied proof independently; this does not start a browser or native app.
    readback(out)
    manifest_entries = entries(out)
    (out / 'SHA256SUMS').write_text(''.join(f'{v}  {k}\n' for k,v in manifest_entries.items()))
    print(json.dumps({'status': 'PASS', 'package': str(out), 'sha256sums_sha256': sha(out/'SHA256SUMS'), 'pins': pins}, indent=2))


def readback(out):
    pins = obj(out / 'pins.json')
    source = out / 'source'
    commit_data = (out / 'source.commit').read_bytes()
    git_sha = hashlib.sha1(b'commit ' + str(len(commit_data)).encode() + b'\0' + commit_data).hexdigest()
    headers = commit_data.split(b'\n\n', 1)[0].splitlines()
    need(git_sha == pins['commit'] and [x.decode() for x in headers if x.startswith(b'tree ')] == ['tree ' + pins['tree']]
         and [x.decode() for x in headers if x.startswith(b'parent ')] == ['parent ' + pins['parent']],
         'copied commit, tree or sole parent differs')
    lines = (out / 'source.sha256').read_text().splitlines()
    need(sha(out / 'source.sha256') == pins['source_sha256'] and len(lines) == pins['source_files'], 'source seal differs')
    need(lines == [f'{v}  {k}' for k,v in entries(source).items()], 'copied source inventory differs')
    sys.path.insert(0, str(out / 'browser-tools'))
    from evidence_common import source_tree
    manifest = dict(line.split('  ', 1)[::-1] for line in lines)
    need(source_tree(source, manifest) == pins['tree'], 'copied source Git tree differs')
    pr = obj(out / 'pr-277.json')
    need(pr.get('number') == 277 and pr.get('merged') is True and pr.get('state') == 'closed'
         and pr.get('merge_commit_sha') == pins['parent'] and pins['parent'] != Q94_CANDIDATE
         and pr.get('head', {}).get('sha') == Q94_CANDIDATE, 'copied PR identity differs')
    bc, nc = obj(out / 'browser-config.json'), obj(out / 'native-config.json')
    need((bc['source_commit'], bc['source_tree'], bc['source_sha256']) ==
         (pins['commit'], pins['tree'], pins['source_sha256'])
         and (nc['source_commit'], nc['source_tree'], nc['source_files']) ==
         (pins['commit'], pins['tree'], pins['source_files']), 'copied config pins differ')
    script = '''import json,sys\nfrom pathlib import Path\nsys.path.insert(0,sys.argv[1])\nfrom browser import verify_run\np=Path(sys.argv[2]); pins=json.loads((p/"inputs-after.json").read_text()); result=verify_run(p,json.loads((p/"headless-window-observation.json").read_text()),pins,Path(sys.argv[3])); assert json.loads(json.dumps(result)) == json.loads((p/"verified-icon-only-tabs-stock.json").read_text())\n'''
    run([sys.executable, '-B', '-c', script, str(out/'browser-tools'), str(out/'browser'), pins['browser_run_original']])
    run([sys.executable, '-B', str(out/'native-tools/tabs_native.py'), '--verify-archive',
         '--config', str(out/'native-config.json'), '--config-sha256', sha(out/'native-config.json'),
         '--out', str(out/'native'), '--evidence-sha256', pins['native_evidence_sha256']])
    for f in (out/'browser/artifacts').glob('browser-material*.json'):
        for key in ('errors', 'compact_errors'):
            payload = obj(f)
            need(key not in payload or payload[key] in ([], [[], []]), f'{f.name} {key} differs')


def main():
    if len(sys.argv) == 4 and sys.argv[1] == '--verify-package':
        out = Path(sys.argv[2]).resolve(strict=True)
        seal = sys.argv[3]
        need(HEX64.fullmatch(seal) and sha(out / 'SHA256SUMS') == seal, 'package seal differs')
        rows = (out / 'SHA256SUMS').read_text().splitlines()
        actual = entries(out)
        actual.pop('SHA256SUMS')
        need(rows == [f'{v}  {k}' for k,v in actual.items()], 'package inventory or hashes differ')
        readback(out)
        print(json.dumps({'status': 'PASS', 'package': str(out), 'sha256sums_sha256': seal}, indent=2))
        return
    p = argparse.ArgumentParser(description=__doc__)

    p.add_argument('--source', type=Path, required=True); p.add_argument('--commit', required=True)
    p.add_argument('--tree', required=True); p.add_argument('--parent', required=True)
    p.add_argument('--pr-metadata', type=Path, required=True); p.add_argument('--build', type=Path, required=True)
    p.add_argument('--browser-run', type=Path, required=True); p.add_argument('--browser-config', type=Path, required=True)
    p.add_argument('--browser-tools', type=Path, required=True); p.add_argument('--native-run', type=Path, required=True)
    p.add_argument('--native-config', type=Path, required=True); p.add_argument('--native-tools', type=Path, required=True)
    p.add_argument('--out', type=Path, required=True)
    stage(p.parse_args())


if __name__ == '__main__':
    main()

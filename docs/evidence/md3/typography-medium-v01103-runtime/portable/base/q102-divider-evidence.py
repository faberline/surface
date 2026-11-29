#!/usr/bin/env python3
"""Stage or read back the exact native and stock WebGPU Tabs divider evidence."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile


TMP = Path('/tmp').resolve()
SOURCE_COMMIT = 'a53332e0bd324b787adebb672d28d0f1ee935e86'
SOURCE_TREE = 'a9298be877589f960993dfcb9e2db51f16592cd9'
SOURCE_MANIFEST_SHA = '0405bd386d9c08d08e4790b9d4b56941cdcc2c4169d355650349a4370bc6cb2d'
BASE_COMMIT = '1d9632f01d74ce4cf4211d9e6611901a27f3cae0'
BASE_TREE = 'ed4020c8157906ecf45ad90bf27a429648bf80ba'
DIVIDER_READER_SHA = '3f79d2808fd7ca8b44bfa72aa49f3c2fa30f7c23fdba217746c1b109e5cc4274'
SNACKBAR_READER_SHA = '28f00922e05bf3e4220f0e78fa9491917b48bcc4dc0549c5ac22edf724feae8f'
RADIO_RUN = 'verified-snackbar-keyboard-stock.json'
RUN_FILES = ('invocation.json', 'inputs-after.json', 'headless-window-observation.json',
             'runner.log', RADIO_RUN)
LOG_FILES = ('check.log', 'native.log', 'web.log')
METAL_FILES = ('offscreen.log', 'text-selection.log')


def need(condition, message):
    if not condition:
        raise ValueError(message)


def data(path):
    return json.loads(path.read_text())


def digest(path):
    with path.open('rb') as file:
        return hashlib.file_digest(file, 'sha256').hexdigest()


def git(cwd, *args):
    return subprocess.run(['git', '-C', str(cwd), *args], check=True, text=True,
                          capture_output=True).stdout.strip()


def entries(index):
    result = {}
    for line in index.read_text().splitlines():
        stamp, name = line.split('  ', 1)
        path = Path(name)
        need(re.fullmatch(r'[0-9a-f]{64}', stamp) and not path.is_absolute()
             and '..' not in path.parts and path.as_posix() == name and name not in result,
             f'invalid record entry {name}')
        result[name] = stamp
    need(result and sorted(result) == list(result), f'manifest order differs: {index.name}')
    return result


def check_files(root, expected):
    for name, stamp in expected.items():
        item = root / name
        need(item.is_file() and not item.is_symlink() and item.resolve().is_relative_to(root)
             and digest(item) == stamp, f'file differs: {name}')


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def test_results(build):
    log = (build / 'check.log').read_text()
    counts = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', log, re.M)
    need(counts and all(state == 'ok' and failed == '0' for state, _, failed, _ in counts),
         'workspace test run is absent or failed')
    commands = re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',
                          (build / 'workspace-check.sh').read_text(), re.M)
    wasms = re.findall(r'^\s*Finished `dev` profile', log.rsplit('test result:', 1)[-1], re.M)
    need(len(commands) == len(wasms) == 3, 'Wasm checks are absent from the exact build')
    metal = []
    for name, expected, filtered in zip(METAL_FILES, (16, 2), (8, 0), strict=True):
        log = (build / 'gpu' / name).read_text()
        passed = re.findall(r'^test (\S+) \.\.\. ok$', log, re.M)
        receipt = (f'test result: ok. {expected} passed; 0 failed; 0 ignored; '
                   f'0 measured; {filtered} filtered out;')
        need('backend: Metal' in log and receipt in log and len(passed) == expected,
             f'Metal test receipt differs: {name}')
        metal.extend(passed)
    need(len(set(metal)) == 18, 'Metal test names are not unique')
    return {'rust_passed': sum(int(row[1]) for row in counts),
            'rust_ignored': sum(int(row[3]) for row in counts), 'wasm_checks': len(wasms),
            'metal_tests': sorted(metal)}


def source_readback(root, pins):
    expected = entries(root / 'source/source.sha256')
    need((pins['commit'], pins['tree'], pins['base_commit'], pins['base_tree'])
         == (SOURCE_COMMIT, SOURCE_TREE, BASE_COMMIT, BASE_TREE)
         and digest(root / 'source/source.sha256') == SOURCE_MANIFEST_SHA,
         'reviewed q102 source pins differ')
    need(len(expected) == pins['files'] == 723, 'source file count differs')
    with tempfile.TemporaryDirectory(prefix='surface-tabs-divider-proof-', dir=TMP) as temp:
        repo = Path(temp) / 'source'
        git(Path(temp), 'clone', '--quiet', '--no-checkout', str(root / 'source/source.bundle'), str(repo))
        git(repo, 'switch', '--quiet', '--detach', pins['commit'])
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == pins['tree'], 'source tree differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(expected), 'source inventory differs')
        check_files(repo, expected)
        git(repo, 'switch', '--quiet', '--detach', pins['base_commit'])
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == pins['base_tree'], 'base tree differs')
        git(repo, 'apply', '--index', str(root / 'source/forward.patch'))
        need(git(repo, 'write-tree') == pins['tree'], 'patch does not recreate the tested tree')


def runtime_readback(root, pins):
    source = pins['source']
    build = root / 'build'
    native = root / 'native'
    browser = root / 'browser'
    native_config = data(native / 'config.json')
    browser_config = data(browser / 'config.json')
    for config in (native_config, browser_config):
        need((config['source_commit'], config['source_tree'], config['source_files'], config['source_sha256'])
             == (source['commit'], source['tree'], source['files'], digest(root / 'source/source.sha256')),
             'runtime config differs from exact source')
    need((build / 'BUILD-COMPLETE').read_text().splitlines() ==
         [source['tree'], browser_config['source_sha256']], 'build marker differs')
    need((build / 'source-before.log').read_bytes() == (build / 'source-after.log').read_bytes(),
         'source changed during build')
    need(digest(build / 'stock.sha256') == browser_config['build_sha256']
         and entries(build / 'stock.sha256')['stock/debug/surface-e2e'] == browser_config['runner_sha256'],
         'Web build pins differ')
    need(digest(build / 'native.sha256') == native_config['binary_sha256']
         and set(entries(build / 'native.sha256')) == {'surface-devtools', 'surface-material-gallery'},
         'native build pins differ')
    check_files(build / 'gpu', entries(build / 'gpu.sha256'))
    sys.path.insert(0, str(native / 'tools'))
    native_module = runpy.run_path(str(native / 'tools/replay.py'))
    native_result = native_module['verify'](native / 'run', digest(native / 'run/SHA256SUMS'),
                                            digest(native / 'config.json'), native_config['source_sha256'],
                                            native_config['binary_sha256'])
    native_report = data(native / 'run/report.json')
    need(native_report['source_sha256'] == native_config['source_sha256']
         and native_report['binary_sha256'] == native_config['binary_sha256']
         and native_result['captures'] == 4 and native_result['transport_pngs'] == 12 and native_result['reaped_children'] == 4,
         'native source, build, or runtime count differs')
    run = browser / 'run'
    invocation = data(run / 'invocation.json')
    inputs = invocation['inputs']
    need(inputs == data(run / 'inputs-after.json') and inputs['config_sha256'] == digest(browser / 'config.json')
         and invocation['argv'][0] == browser_config['runner'] and invocation['argv'][-1] == 'material',
         'stock Browser inputs or command differ')
    for key in ('source_commit', 'source_tree', 'source_files', 'source_sha256', 'build_sha256', 'runner_sha256'):
        need(inputs[key] == browser_config[key], f'Browser config differs: {key}')
    window = data(run / 'headless-window-observation.json')
    events = sorted(window['guard_events'], key=lambda event: event['pid'])
    ledger = sorted((data(path) for path in (run / 'guard-ledger').glob('*.json')),
                    key=lambda event: event['pid'])
    need(events == ledger, 'Browser guard ledger differs')
    sys.path.insert(0, str(browser / 'tools'))
    check_files(browser / 'tools', entries(browser / 'tools.sha256'))
    browser_module = runpy.run_path(str(browser / 'tools/browser.py'))
    for filename, field in (('browser.py', 'verifier_sha256'),
                            ('observe-focused-original.py', 'guard_sha256'),
                            ('evidence_common.py', 'common_helper_sha256'),
                            ('verify_radio_contrast.py', 'radio_reader_sha256'),
                            ('verify_radio_journey.py', 'radio_journey_sha256'),
                            ('verify_snackbar_keyboard.py', 'snackbar_keyboard_sha256')):
        need(digest(browser / 'tools' / filename) == inputs[field],
             f'Browser verifier differs: {filename}')
    need(digest(browser / 'tools/verify_snackbar_keyboard.py') == SNACKBAR_READER_SHA
         and digest(root / 'read-divider.py') == DIVIDER_READER_SHA,
         'reviewed independent readers differ')
    result = browser_module['verify_run'](run, window, inputs, Path(pins['stock_run']))
    need(json.loads(json.dumps(result)) == data(run / RADIO_RUN) and result['material_steps'] == 417,
         'original stock Browser receipt differs')
    reader = runpy.run_path(str(root / 'read-divider.py'))
    divider = reader['read_dividers'](run / 'artifacts')
    return {'build': test_results(build), 'native': native_result,
            'browser': {'material_steps': result['material_steps'], 'checks': result['checks'],
                        'headless': result['headless_and_window_checks'],
                        'snackbar_keyboard': result['snackbar_keyboard'], 'divider': divider}}


def verify(out, seal):
    out = out.resolve(strict=True)
    index = out / 'SHA256SUMS'
    need(digest(index) == seal, 'package seal differs')
    expected = entries(index)
    live = {str(path.relative_to(out)) for path in out.rglob('*') if path.is_file() and path != index}
    need(live == set(expected), 'portable inventory differs')
    check_files(out, expected)
    pins = data(out / 'pins.json')
    source_readback(out, pins['source'])
    return runtime_readback(out, pins)


def stage(args):
    root, out = args.root.resolve(strict=True), args.out.resolve()
    need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),
         'stage into a new temporary path')
    source = root / 'surface'
    manifest = root / f'source-q102-{args.revision}.sha256'
    build = root / f'build-{args.revision}'
    remote_ref = 'refs/heads/codex/md3-tab-divider-v01102'
    commit = git(source, 'rev-parse', 'HEAD')
    tree = git(source, 'rev-parse', 'HEAD^{tree}')
    base = data(args.base_package / 'pins.json')['source']
    need((commit, tree, base['commit'], base['tree']) == (SOURCE_COMMIT, SOURCE_TREE, BASE_COMMIT, BASE_TREE)
         and digest(manifest) == SOURCE_MANIFEST_SHA, 'reviewed q102 source differs')
    subprocess.run([sys.executable, '-B', str(args.base_package / 'snackbar-evidence.py'),
                    'verify', '--out', str(args.base_package), '--seal', args.base_seal],
                   check=True, stdout=subprocess.DEVNULL)
    need(not git(source, '--no-optional-locks', 'status', '--porcelain')
         and git(source, 'rev-parse', remote_ref) == commit
         and git(source, 'rev-parse', 'HEAD^^') == base['commit']
         and git(source, 'rev-parse', 'HEAD^^^{tree}') == base['tree'],
         'test the clean Tabs candidate on the accepted Snackbar source')
    source_files = entries(manifest)
    check_files(source, source_files)
    native_kit = Path((root / 'native-kit-path').read_text().strip()).resolve(strict=True)
    browser_kit = Path((root / 'browser-stock-path').read_text().strip()).resolve(strict=True)
    native_config = native_kit / f'config-build-{args.revision}.json'
    browser_config = browser_kit / f'config-{args.revision}.json'
    native_run = native_kit / f'run-{args.native_record or args.revision}'
    browser_run = (browser_kit / f'run-{args.revision}').resolve(strict=True)
    check_files(build, entries(build / 'stock.sha256'))
    check_files(build / 'native', entries(build / 'native/SHA256SUMS'))
    check_files(build / 'gpu', entries(build / 'gpu.sha256'))
    check_files(browser_kit, entries(Path(__file__).parent / 'browser-tools.sha256'))
    sys.path.insert(0, str(browser_kit))
    checker = runpy.run_path(str(browser_kit / 'browser.py'))
    observed = checker['inputs'](argparse.Namespace(config=browser_config,
                                                    config_sha256=digest(browser_config)))
    need(observed == data(browser_run / 'invocation.json')['inputs'],
         'live source or stock binaries differ from the original Browser attempt')
    out.mkdir(mode=0o700)
    (out / 'source').mkdir()
    git(source, 'bundle', 'create', str(out / 'source/source.bundle'), remote_ref)
    patch = subprocess.check_output(['git', '-C', str(source), 'diff', '--binary', '--full-index',
                                     base['commit'], commit])
    (out / 'source/forward.patch').write_bytes(patch)
    copy(manifest, out / 'source/source.sha256')
    copy(source / 'scripts/check.sh', out / 'build/workspace-check.sh')
    copy(root / 'build-q102.sh', out / 'build/build-script.sh')
    for name in (*LOG_FILES, 'BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256', 'gpu.sha256'):
        copy(build / name, out / 'build' / name)
    copy(build / 'native/SHA256SUMS', out / 'build/native.sha256')
    shutil.copytree(build / 'gpu', out / 'build/gpu')
    copy(native_config, out / 'native/config.json')
    for name in entries(native_kit / 'TEMPLATES.sha256'):
        copy(native_kit / name, out / 'native/tools' / name)
    shutil.copytree(native_run, out / 'native/run')
    copy(native_kit / f'run-{args.native_record or args.revision}.log', out / 'native/original-run.log')
    copy(browser_config, out / 'browser/config.json')
    for name in entries(Path(__file__).parent / 'browser-tools.sha256'):
        copy(browser_kit / name, out / 'browser/tools' / name)
    copy(Path(__file__).parent / 'browser-tools.sha256', out / 'browser/tools.sha256')
    for name in RUN_FILES:
        copy(browser_run / name, out / 'browser/run' / name)
    copy(browser_kit / f'run-{args.revision}.log', out / 'browser/original-run.log')
    for name in ('guard-ledger', 'artifacts'):
        shutil.copytree(browser_run / name, out / 'browser/run' / name)
    copy(Path(__file__), out / 'divider-evidence.py')
    copy(root / 'spec-review.md', out / 'spec-review.md')
    copy(Path(__file__).parent / 'read-divider.py', out / 'read-divider.py')
    pins = {'source': {'commit': commit, 'tree': tree, 'files': len(source_files),
                       'base_commit': base['commit'], 'base_tree': base['tree']}, 'stock_run': str(browser_run)}
    pins['base_package_seal'] = args.base_seal
    (out / 'pins.json').write_text(json.dumps(pins, indent=2) + '\n')
    index = out / 'SHA256SUMS'
    items = sorted((path for path in out.rglob('*') if path.is_file()),
                   key=lambda path: path.relative_to(out).as_posix())
    index.write_text(''.join(f'{digest(path)}  {path.relative_to(out)}\n' for path in items))
    seal = digest(index)
    return {'package': str(out), 'seal': seal, 'result': verify(out, seal)}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    make = commands.add_parser('stage')
    for name in ('root', 'out', 'base-package'):
        make.add_argument(f'--{name}', type=Path, required=True)
    make.add_argument('--revision', required=True)
    make.add_argument('--native-record')
    make.add_argument('--base-seal', required=True)
    read = commands.add_parser('verify')
    read.add_argument('--out', type=Path, required=True)
    read.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))

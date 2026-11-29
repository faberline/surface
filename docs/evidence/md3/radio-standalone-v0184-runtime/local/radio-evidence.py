#!/usr/bin/env python3
"""Stage or read back the exact native and stock WebGPU Radio button evidence."""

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
RADIO_RUN = 'verified-radio-stock.json'
SOURCE_PINS = (
    'd24f4513875bcd4d90c64b18e2f0ffd6763edf5b', 'c0561a2c520ffaeafe04ea7c9bdabcc3613e8712',
    '6b457797089cc5092d23ebde2709028e436b9317', 'aeceb044df4b3721be433a5e29fa01ee3a322d64',
)
SOURCE_MANIFEST = 'ca830afed3ebf7c42b1401adfb7fe194d9eb9f1c4e96ada6db92eea12ee4e4dd'
PILOT_STEPS = ['M282', 'M283', 'M284', 'M285', 'M391']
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
    need(len(expected) == pins['files'] == 717 and digest(root / 'source/source.sha256') == SOURCE_MANIFEST
         and (pins['commit'], pins['tree'], pins['base_commit'], pins['base_tree']) == SOURCE_PINS,
         'reviewed Radio source differs')
    with tempfile.TemporaryDirectory(prefix='surface-radio-proof-', dir=TMP) as temp:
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
    native_module = runpy.run_path(str(native / 'tools/radio_native.py'))
    native_result = native_module['verify'](native / 'run', digest(native / 'config.json'),
                                            digest(native / 'run/SHA256SUMS'))
    native_report = data(native / 'run/report.json')
    need(native_report['source_sha256'] == native_config['source_sha256']
         and native_report['binary_sha256'] == native_config['binary_sha256']
         and native_result['captures'] == 12 and native_result['independent_gallery_processes'] == 8,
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
    browser_module = runpy.run_path(str(browser / 'tools/browser.py'))
    for filename, field in (('browser.py', 'verifier_sha256'),
                            ('observe-focused-original.py', 'guard_sha256'),
                            ('evidence_common.py', 'common_helper_sha256'),
                            ('verify_radio_contrast.py', 'radio_reader_sha256'),
                            ('verify_radio_journey.py', 'radio_journey_sha256')):
        need(digest(browser / 'tools' / filename) == inputs[field],
             f'Browser verifier differs: {filename}')
    result = browser_module['verify_run'](run, window, inputs, Path(pins['stock_run']))
    need(json.loads(json.dumps(result)) == data(run / RADIO_RUN) and result['material_steps'] == 390,
         'original stock Browser receipt differs')
    pilot = browser / 'pilot'
    receipt = data(pilot / 'pilot-receipt.json')
    invocation = data(pilot / 'invocation.json')
    pilot_pins = receipt['source']
    need(receipt['status'] == 'PASS' and receipt['steps'] == PILOT_STEPS
         and pilot_pins == invocation['inputs'] == data(pilot / 'pins.json')
         and pilot_pins['source_commit'] == source['commit']
         and pilot_pins['source_tree'] == source['tree']
         and pilot_pins['source_sha256'] == SOURCE_MANIFEST
         and pilot_pins['stock_manifest_sha256'] == digest(build / 'stock.sha256')
         and pilot_pins['runner_sha256'] == receipt['e2e_binary_sha256']
         and digest(pilot / 'pilot-runner.diff') == receipt['pilot_patch_sha256']
         and digest(pilot / 'pilot_runner.py') == receipt['pilot_runner_sha256'],
         'focused Radio source or runner differs')
    log = (pilot / 'runner.log').read_text()
    need([f'M{number}' for number in re.findall(r'^  \[M(\d+)\]', log, re.M)] == PILOT_STEPS
         and re.findall(r'e2e result: 1 passed; 0 failed; (\d+) checks;', log) == [str(receipt['checks'])],
         'focused Radio log differs')
    observed = data(pilot / 'headless-window-observation.json')
    need(observed['stock_exit'] == 0 and not observed['problems']
         and not observed['visible_owned_windows'] and not observed['remaining_observed_processes']
         and len(observed['guard_events']) == 1 and observed['guard_events'][0]['allowed']
         and observed['guard_events'][0]['argv'].count('--headless=new') == 1
         and observed['launch_observations']['chrome-primary']['samples'] > 0,
         'focused Radio window evidence differs')
    need(browser_module['verify_radio'](pilot / 'artifacts', receipt['browser']) == receipt['radio_contrast'],
         'focused Radio original pixel readback differs')
    return {'build': test_results(build), 'native': native_result,
            'browser': {'material_steps': result['material_steps'], 'checks': result['checks'],
                        'headless': result['headless_and_window_checks'], 'focused_checks': receipt['checks'],
                        'radio_journey': result['radio_journey'], 'radio_contrast': result['radio_contrast']}}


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
    manifest = root / f'source-radio-{args.revision}.sha256'
    build = root / f'build-{args.revision}'
    remote_ref = 'refs/heads/codex/md3-radio-standalone-v0184'
    commit = git(source, 'rev-parse', 'HEAD')
    tree = git(source, 'rev-parse', 'HEAD^{tree}')
    base = {'commit': SOURCE_PINS[2], 'tree': SOURCE_PINS[3]}
    need((commit, tree) == SOURCE_PINS[:2] and digest(manifest) == SOURCE_MANIFEST,
         'reviewed standalone Radio source differs')
    need(not git(source, '--no-optional-locks', 'status', '--porcelain')
         and git(source, 'rev-parse', remote_ref) == commit
         and git(source, 'rev-parse', 'HEAD^') == base['commit']
         and git(source, 'rev-parse', 'HEAD^^{tree}') == base['tree'],
         'test the clean Radio candidate on the accepted post-PR #259 main source')
    source_files = entries(manifest)
    check_files(source, source_files)
    native_kit = Path((root / 'native-kit-path').read_text().strip()).resolve(strict=True)
    browser_kit = Path((root / 'browser-stock-path').read_text().strip()).resolve(strict=True)
    native_config = native_kit / f'config-{args.revision}.json'
    browser_config = browser_kit / f'config-{args.revision}.json'
    native_run = native_kit / f'run-{args.native_record or args.revision}'
    browser_run = (browser_kit / f'run-{args.revision}').resolve(strict=True)
    check_files(build, entries(build / 'stock.sha256'))
    check_files(build / 'native', entries(build / 'native/SHA256SUMS'))
    check_files(build / 'gpu', entries(build / 'gpu.sha256'))
    check_files(browser_kit, entries(browser_kit / 'TEMPLATES.sha256'))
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
    copy(root / 'build-radio.sh', out / 'build/build-script.sh')
    for name in (*LOG_FILES, 'BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256', 'gpu.sha256'):
        copy(build / name, out / 'build' / name)
    copy(build / 'native/SHA256SUMS', out / 'build/native.sha256')
    shutil.copytree(build / 'gpu', out / 'build/gpu')
    copy(native_config, out / 'native/config.json')
    for name in entries(native_kit / 'TEMPLATES.sha256'):
        copy(native_kit / name, out / 'native/tools' / name)
    shutil.copytree(native_run, out / 'native/run')
    copy(browser_config, out / 'browser/config.json')
    for tool in sorted(browser_kit.glob('*.py')):
        copy(tool, out / 'browser/tools' / tool.name)
    for name in RUN_FILES:
        copy(browser_run / name, out / 'browser/run' / name)
    for name in ('guard-ledger', 'artifacts'):
        shutil.copytree(browser_run / name, out / 'browser/run' / name)
    pilot = args.pilot_run.resolve(strict=True)
    for name in ('pins.json', 'invocation.json', 'runner.log', 'pilot-receipt.json',
                 'headless-window-observation.json', 'pilot-runner.diff', 'pilot_runner.py',
                 'source.sha256', 'stock.sha256', 'pilot-build.log', 'pilot-verification.log'):
        copy(pilot / name, out / 'browser/pilot' / name)
    shutil.copytree(pilot / 'artifacts', out / 'browser/pilot/artifacts')
    copy(Path(__file__), out / 'radio-evidence.py')
    copy(root / 'radio-spec-review.md', out / 'radio-spec-review.md')
    pins = {'source': {'commit': commit, 'tree': tree, 'files': len(source_files),
                       'base_commit': base['commit'], 'base_tree': base['tree']}, 'stock_run': str(browser_run)}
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
    for name in ('root', 'out', 'pilot-run'):
        make.add_argument(f'--{name}', type=Path, required=True)
    make.add_argument('--revision', required=True)
    make.add_argument('--native-record')
    read = commands.add_parser('verify')
    read.add_argument('--out', type=Path, required=True)
    read.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))

#!/usr/bin/env python3
"""Stage or read back the exact native and stock WebGPU Snackbar evidence."""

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
RADIO_RUN = 'verified-snackbar-keyboard-stock.json'
RUN_FILES = ('invocation.json', 'inputs-after.json', 'headless-window-observation.json',
             'runner.log', RADIO_RUN)
LOG_FILES = ('check.log', 'native.log', 'web.log')
METAL_FILES = ('offscreen.log', 'text-selection.log')
SOURCE_PINS = (
    '1d9632f01d74ce4cf4211d9e6611901a27f3cae0', 'ed4020c8157906ecf45ad90bf27a429648bf80ba',
    '6dfc6c898b1badd9e9e278fa5a1e2d6f3a0f0c82', 'a70afa7c4d1564feec5d6f73ef51ee6c76b06abd',
)
SOURCE_MANIFEST = '6c24ef0ca09a599c98e3a9ff160c2c032df57633070018d716a7a8e68277a650'
R5_STOCK_FAILURE = {
    'runner.log': 'e39c3e165619cd00d81faf4372fffe67da5a5c57c8447e18493846cab8a53e3c',
    'invocation.json': 'a9855a7f898358015e6ef1fd703a3595c145482548b8658cacd3a5f64b2bcb46',
    'inputs-after.json': 'b40fd4b576ba22dda4ec848fd306bc8d00edbbe37c7d6a685d023f556fb13b49',
    'headless-window-observation.json': '9fb1c3beb5f117a4191c0e9f90d0190d9597c868966f7b13fc425e60ac9d7998',
    'artifacts/material-date-picker-failure.json': 'ba87c7ba540b75b7b88d232388a2e43aa57ff6a79af9969ebabd923f158075c3',
    'artifacts/material-date-picker-failure.png': '819b38c3c839492687d07d3fe18c0f72b84f4c5c1e55643295076d94997c1420',
    'guard-ledger/chrome-primary-67053.json': '3581fd93e690c668114299bc3bfdeabda49c296e12d2a66ebddce887b34b9e68',
}
R6_STOCK_FAILURE = {
    'runner.log': 'ae615dd02ee014a70456a084594c5dfa38869246903aef60511faa891b32f2d0',
    'invocation.json': 'f6a46a5eb85cf3396b9b0bdfe6e1f221da06974a1da9ac13504e90a2b917cb03',
    'inputs-after.json': '21c04f41536eb8c289e5a7e9661125446abf1dc981818b5d769f8c6a9473dcc9',
    'headless-window-observation.json': '5a58c06edc498ff71bab7f0dc6a4075b97fcfd394cfc3f9311b5e715bdca82bd',
    'artifacts/material-date-range-picker-failure.json': '0279329724d03cca228b443368e9bc6a8b1d50a627a979a4f13becc1aadbf7d5',
    'artifacts/material-date-range-picker-failure.png': '4b6b5b1cba2bbb4f83de4796fd26c6908768fc579d6ffd3e1a2ae3e689b04f3d',
    'guard-ledger/chrome-primary-87488.json': '4bd9bafbe386f074f29ca2cbab10648f6c3eb9fd80d103637de997ba10ef9758',
}
R5_OLD_READER = {
    'pilot-verification.log': 'efe3f7ae4dac8d7e3dda83bc90a7f1c775a17cb3f9bbeb4096cd3a76cbdfbd6d',
    'runner.log': '696ed39f4a3ef9eee8d95d4eb7bbf53dce0ee529ced1f50085f9d3211e0f7a0d',
    'headless-window-observation.json': '5247d48d39707fbfcae903f426843127c1427f9229094143e1196fd26c210bb0',
    'verify_snackbar_keyboard.py': 'e0d8ae8ef7042e7ad49b75b06961275f6fabe5de432b4ea228d6298c21be40a9',
    'evidence_common.py': 'a51f3386c63b0cc8408ed1a1d41cae6788886a83b3baec28a2e735092b3716a5',
    'invocation.json': '022a95598a567f8c1febb4340ea4fc1822b843a5f653198f0d49f118c0c55587',
    'pins.json': '9641230f2717be7a6a77c42c1f0122b72df925d838ab3dfdd9c0892e0be9b88d',
    'artifacts/material-snackbar-keyboard-feedback.json': '05219c57a86732f29eac86a331eecf86cc37a4590b0bd522f93cad64b2efa6f4',
    'artifacts/material-snackbar-inline-before.png': '4f1bdf28af1a162ce859434c60a390b40de3e5eab9c22ef5fb00e3bf0d796e7c',
    'artifacts/material-snackbar-inline-after.png': 'cd53f2e04896692c674bdea32d78b7cb5d70a8a96a038c8a63d3bf6d4f09a703',
}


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
    need(len(expected) == pins['files'] == 723, 'source file count differs')
    with tempfile.TemporaryDirectory(prefix='surface-snackbar-proof-', dir=TMP) as temp:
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
    native_module = runpy.run_path(str(native / 'tools/snackbar_native.py'))
    native_result = native_module['verify'](native / 'run', digest(native / 'run/SHA256SUMS'),
                                            digest(native / 'config.json'))
    native_report = data(native / 'run/report.json')
    need(native_report['source_sha256'] == native_config['source_sha256']
         and native_report['binary_sha256'] == native_config['binary_sha256']
         and native_result['screenshots'] == 2 and native_result['transport_pngs'] == 6 and native_result['reaped_children'] == 2,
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
                            ('verify_radio_journey.py', 'radio_journey_sha256'),
                            ('verify_snackbar_keyboard.py', 'snackbar_keyboard_sha256')):
        need(digest(browser / 'tools' / filename) == inputs[field],
             f'Browser verifier differs: {filename}')
    result = browser_module['verify_run'](run, window, inputs, Path(pins['stock_run']))
    need(json.loads(json.dumps(result)) == data(run / RADIO_RUN) and result['material_steps'] == 417,
         'original stock Browser receipt differs')
    pilot = browser / 'pilot'
    pilot_receipt = data(pilot / 'pilot-receipt.json')
    pilot_invocation = data(pilot / 'invocation.json')
    pilot_pins = pilot_invocation['inputs']
    need(pilot_receipt['status'] == 'PASS' and pilot_receipt['steps'] == ['M417', 'M418']
         and pilot_pins['source_commit'] == source['commit']
         and pilot_pins['source_tree'] == source['tree']
         and pilot_pins['source_sha256'] == digest(root / 'source/source.sha256')
         and pilot_pins['stock_manifest_sha256'] == digest(build / 'stock.sha256')
         and pilot_receipt['source'] == pilot_pins,
         'focused Browser source or steps differ')
    need(data(pilot / 'pins.json') == pilot_pins
         and pilot_receipt['e2e_binary_sha256'] == pilot_pins['runner_sha256']
         and digest(pilot / 'pilot-runner.diff') == pilot_receipt['pilot_patch_sha256']
         and digest(pilot / 'pilot_runner.py') == pilot_receipt['pilot_runner_sha256']
         and digest(pilot / 'source.sha256') == pilot_pins['source_sha256']
         and digest(pilot / 'stock.sha256') == pilot_pins['stock_manifest_sha256'],
         'focused Browser runner or source evidence differs')
    for name, stamp in pilot_pins['verifier_files'].items():
        need(name in ('verify_snackbar_keyboard.py', 'evidence_common.py', 'observe-focused-original.py')
             and digest(pilot / name) == stamp, 'focused verifier differs')
    need(len(pilot_pins['verifier_files']) == 3, 'focused verifier list differs')
    need((pilot / 'source-after-build.log').read_bytes() == (pilot / 'source-after-browser.log').read_bytes(),
         'focused source changed after build')
    log = (pilot / 'runner.log').read_text()
    need(re.findall(r'^  \[M(\d+)\]', log, re.M) == ['417', '418'], 'focused steps differ')
    count = re.findall(r'^case material \.\.\. ok \(2 steps, (\d+) checks,', log, re.M)
    need(len(count) == 1 and int(count[0]) == pilot_receipt['checks']
         and re.findall(r'^e2e result: 1 passed; 0 failed; (\d+) checks;', log, re.M) == count,
         'focused Browser summary differs')
    window = data(pilot / 'headless-window-observation.json')
    need(window['stock_exit'] == 0 and not window['problems']
         and not window['visible_owned_windows'] and not window['remaining_observed_processes']
         and len(window['guard_events']) == 1 and window['guard_events'][0]['allowed']
         and window['guard_events'][0]['role'] == 'chrome-primary'
         and window['guard_events'][0]['argv'].count('--headless=new') == 1
         and window['launch_observations']['chrome-primary']['samples'] > 0,
         'focused Browser window guard differs')
    focused_pixels = browser_module['verify_snackbar_keyboard'](pilot / 'artifacts', pilot_receipt['browser'])
    need(focused_pixels == pilot_receipt['snackbar_keyboard'], 'focused PNG receipt differs')
    return {'build': test_results(build), 'native': native_result,
            'browser': {'material_steps': result['material_steps'], 'checks': result['checks'],
                        'headless': result['headless_and_window_checks'],
                        'snackbar_keyboard': result['snackbar_keyboard'],
                        'focused_checks': pilot_receipt['checks'], 'focused_pixels': focused_pixels}}


def verify(out, seal):
    out = out.resolve(strict=True)
    index = out / 'SHA256SUMS'
    need(digest(index) == seal, 'package seal differs')
    expected = entries(index)
    live = {str(path.relative_to(out)) for path in out.rglob('*') if path.is_file() and path != index}
    need(live == set(expected), 'portable inventory differs')
    check_files(out, expected)
    browser_failure = out / 'diagnostic-failure/browser/runner.log'
    native_failure = out / 'diagnostic-failure/native/run-r3.log'
    if browser_failure.exists():
        need(digest(browser_failure) == '10d2bc0118dccd8c09b8cb26117a67c660954b36acb04ec352fa7affe58d3410', 'R3 Browser diagnostic differs')
    if native_failure.exists():
        need(digest(native_failure) == '70991ef9190e245b8240ac435e19ad973f7d8f33a834e455a7d6f2e142f5c652', 'R3 native diagnostic differs')
    browser_r4 = out / 'diagnostic-failure/browser-r4'
    old_reader = out / 'diagnostic-failure/browser-r5-old-reader'
    for label, expected, last, cause in (
        ('r5', R5_STOCK_FAILURE, '[M111]', 's.date_picker.visible'),
        ('r6', R6_STOCK_FAILURE, '[M121]', 'date-range-picker-demo-show'),
    ):
        stock_failure = out / f'diagnostic-failure/browser-{label}-stock'
        if stock_failure.exists():
            check_files(stock_failure, expected)
            log = (stock_failure / 'runner.log').read_text()
            need(last in log and 'case material ... FAILED' in log and cause in log,
                 f'{label} stock diagnostic outcome differs')
            observation = data(stock_failure / 'headless-window-observation.json')
            ledger = [data(path) for path in (stock_failure / 'guard-ledger').glob('*.json')]
            need(observation['guard_events'] == ledger, f'{label} stock diagnostic guard differs')
    if old_reader.exists():
        check_files(old_reader, R5_OLD_READER)
        need('2 steps, 47 checks' in (old_reader / 'runner.log').read_text()
             and 'ValueError: Snackbar profile differs' in (old_reader / 'pilot-verification.log').read_text(),
             'R5 old-reader diagnostic outcomes differ')
    if browser_r4.exists():
        need(digest(browser_r4 / 'runner.log') == 'ea2fb400830e9ff56508dd00ed7439ca1888f6e9dcad98e6580b88e77c7bdebc'
             and digest(browser_r4 / 'artifacts/material-snackbar-shortcut-action.png') == 'aee2d320baf9c53c576779fa4777de11eeee4428e0c5c8d2f154a77a859ba2d6',
             'R4 Browser diagnostic differs')
        window = data(browser_r4 / 'headless-window-observation.json')
        events = sorted(window['guard_events'], key=lambda event: event['pid'])
        ledger = sorted((data(path) for path in (browser_r4 / 'guard-ledger').glob('*.json')),
                        key=lambda event: event['pid'])
        need(events == ledger, 'R4 Browser diagnostic guard ledger differs')
    pins = data(out / 'pins.json')
    need((pins['source']['commit'], pins['source']['tree'], pins['source']['base_commit'], pins['source']['base_tree'])
         == SOURCE_PINS, 'reviewed R8 source pins differ')
    source_readback(out, pins['source'])
    return runtime_readback(out, pins)


def stage(args):
    root, out = args.root.resolve(strict=True), args.out.resolve()
    need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),
         'stage into a new temporary path')
    source = root / 'surface'
    manifest = root / f'source-q101-{args.revision}.sha256'
    build = root / f'build-{args.revision}'
    remote_ref = 'refs/heads/codex/md3-snackbar-keyboard-v01101'
    commit = git(source, 'rev-parse', 'HEAD')
    tree = git(source, 'rev-parse', 'HEAD^{tree}')
    base = data(args.base_package / 'pins.json')['source']
    need((commit, tree, base['commit'], base['tree'])
         == SOURCE_PINS and digest(manifest) == SOURCE_MANIFEST, 'reviewed R8 source differs')
    need(not git(source, '--no-optional-locks', 'status', '--porcelain')
         and git(source, 'rev-parse', remote_ref) == commit
         and git(source, 'rev-parse', base['commit'] + '^{tree}') == base['tree'],
         'test the clean Snackbar candidate on the accepted Radio source')
    git(source, 'merge-base', '--is-ancestor', base['commit'], commit)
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
    copy(root / 'build-q101.sh', out / 'build/build-script.sh')
    for name in (*LOG_FILES, 'BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256', 'gpu.sha256'):
        copy(build / name, out / 'build' / name)
    copy(build / 'native/SHA256SUMS', out / 'build/native.sha256')
    shutil.copytree(build / 'gpu', out / 'build/gpu')
    copy(native_config, out / 'native/config.json')
    for tool in sorted(native_kit.glob('*.py')):
        copy(tool, out / 'native/tools' / tool.name)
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
                 'verify_snackbar_keyboard.py', 'evidence_common.py', 'observe-focused-original.py',
                 'source.sha256', 'stock.sha256', 'source-after-build.log', 'source-after-browser.log',
                 'pilot-build.log', 'pilot-verification.log'):
        copy(pilot / name, out / 'browser/pilot' / name)
    shutil.copytree(pilot / 'artifacts', out / 'browser/pilot/artifacts')
    if args.failure_run:
        failure = args.failure_run.resolve(strict=True)
        need(digest(failure / 'runner.log') == '10d2bc0118dccd8c09b8cb26117a67c660954b36acb04ec352fa7affe58d3410',
             'R3 Browser diagnostic log differs')
        for name in ('invocation.json', 'runner.log', 'headless-window-observation.json'):
            copy(failure / name, out / 'diagnostic-failure/browser' / name)
    if args.native_failure_log:
        failure_log = args.native_failure_log.resolve(strict=True)
        need(digest(failure_log) == '70991ef9190e245b8240ac435e19ad973f7d8f33a834e455a7d6f2e142f5c652',
             'R3 native diagnostic log differs')
        copy(failure_log, out / 'diagnostic-failure/native/run-r3.log')
    if args.r4_failure_run:
        failure = args.r4_failure_run.resolve(strict=True)
        need(digest(failure / 'runner.log') == 'ea2fb400830e9ff56508dd00ed7439ca1888f6e9dcad98e6580b88e77c7bdebc'
             and digest(failure / 'artifacts/material-snackbar-shortcut-action.png') == 'aee2d320baf9c53c576779fa4777de11eeee4428e0c5c8d2f154a77a859ba2d6',
             'R4 Browser diagnostic inputs differ')
        for name in ('invocation.json', 'runner.log', 'headless-window-observation.json',
                     'artifacts/material-snackbar-shortcut-action.png'):
            copy(failure / name, out / 'diagnostic-failure/browser-r4' / name)
        shutil.copytree(failure / 'guard-ledger', out / 'diagnostic-failure/browser-r4/guard-ledger')
    if args.r5_old_reader_run:
        old_reader = args.r5_old_reader_run.resolve(strict=True)
        check_files(old_reader, R5_OLD_READER)
        for name in R5_OLD_READER:
            copy(old_reader / name, out / 'diagnostic-failure/browser-r5-old-reader' / name)
    for label, original, expected in (
        ('r5', args.r5_stock_failure_run, R5_STOCK_FAILURE),
        ('r6', args.r6_stock_failure_run, R6_STOCK_FAILURE),
    ):
        if original:
            stock_failure = original.resolve(strict=True)
            check_files(stock_failure, expected)
            for name in expected:
                copy(stock_failure / name, out / f'diagnostic-failure/browser-{label}-stock' / name)
    copy(Path(__file__), out / 'snackbar-evidence.py')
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
    for name in ('root', 'out', 'base-package', 'pilot-run'):
        make.add_argument(f'--{name}', type=Path, required=True)
    make.add_argument('--revision', required=True)
    make.add_argument('--native-record')
    make.add_argument('--failure-run', type=Path, help='optional genuine failure; diagnostic only')
    make.add_argument('--native-failure-log', type=Path, help='optional genuine R3 native failure log')
    make.add_argument('--r4-failure-run', type=Path, help='optional genuine R4 Browser failure with original PNG')
    make.add_argument('--r5-old-reader-run', type=Path, help='optional R5 passing journey with old reader error')
    make.add_argument('--r5-stock-failure-run', type=Path, help='optional original R5 Date Picker setup failure')
    make.add_argument('--r6-stock-failure-run', type=Path, help='optional original R6 Date Range Picker setup failure')
    read = commands.add_parser('verify')
    read.add_argument('--out', type=Path, required=True)
    read.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))

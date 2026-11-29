#!/usr/bin/env python3
"""Stage or verify portable q103 Typography Medium evidence, without running apps or builds."""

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
Q103_COMMIT = '616b4f9b330ce436a2c687d8e4775ad443f1337a'
Q103_TREE = '1180c5c0aa50b50b2f6e127bcff49c7e9823826c'
Q103_MANIFEST_SHA = '5b6bd18af142430cf36a3c8fb0471ff064f94d74d66ce47fdacb826268fd57e5'
Q103_FILES = 725
Q103_BRANCH = 'refs/heads/codex/md3-typography-medium-v01103'
Q102_COMMIT = 'a53332e0bd324b787adebb672d28d0f1ee935e86'
Q102_TREE = 'a9298be877589f960993dfcb9e2db51f16592cd9'
Q102_MANIFEST_SHA = '0405bd386d9c08d08e4790b9d4b56941cdcc2c4169d355650349a4370bc6cb2d'
Q102_FILES = 723
Q102_PACKAGE_SHA = '9cc6fd6c3a273704b24b40603d388dca41a5f29c1b8c8769547480d61d91e71b'
MEDIUM_READER_SHA = 'e14ebc22e9ec8c7c41e0b1a2a908d7edf8d549b976b03a97ce5a1bb6d85fe5a1'
NATIVE_TEMPLATES_SHA = '57ddc4a231ebfce7ac44a441d08ecd9790ea3d785b0dc65b19fe068a823044c2'
STOCK_RECEIPT = 'verified-snackbar-keyboard-stock.json'
BUILD_LOGS = ('check.log', 'fmt.log', 'font-weight-tests.log', 'native-check.log',
              'wasm-check.log', 'native.log', 'web.log', 'BUILD-COMPLETE',
              'source-before.log', 'source-after.log', 'stock.sha256', 'gpu.sha256')
GPU_LOGS = ('offscreen.log', 'text-selection.log')


def need(ok, message):
    if not ok:
        raise ValueError(message)


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def data(path):
    return json.loads(path.read_text())


def git(cwd, *args):
    env = dict(__import__('os').environ, GIT_OPTIONAL_LOCKS='0')
    return subprocess.check_output(['git', '-C', str(cwd), *args], text=True,
                                   env=env).strip()


def entries(index):
    result = {}
    for line in index.read_text().splitlines():
        stamp, name = line.split('  ', 1)
        path = Path(name)
        need(re.fullmatch(r'[0-9a-f]{64}', stamp) and not path.is_absolute()
             and '..' not in path.parts and path.as_posix() == name and name not in result,
             f'invalid manifest entry {name}')
        result[name] = stamp
    need(result and list(result) == sorted(result), f'unsorted or empty manifest: {index}')
    return result


def check_files(root, expected):
    root = root.resolve(strict=True)
    for name, stamp in expected.items():
        item = root / name
        need(item.is_file() and not item.is_symlink() and item.resolve().is_relative_to(root)
             and digest(item) == stamp, f'file differs: {name}')


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def json_equal(left, right):
    return json.loads(json.dumps(left)) == right


def q102_receipt(base):
    base = base.resolve(strict=True)
    need(digest(base / 'SHA256SUMS') == Q102_PACKAGE_SHA, 'accepted q102 package seal differs')
    pins = data(base / 'pins.json')['source']
    need((pins['commit'], pins['tree'], pins['files']) == (Q102_COMMIT, Q102_TREE, Q102_FILES),
         'accepted q102 source pins differ')
    need(digest(base / 'source/source.sha256') == Q102_MANIFEST_SHA,
         'accepted q102 source manifest differs')
    reader = base / 'divider-evidence.py'
    need(reader.is_file(), 'q102 offline verifier is missing')
    proc = subprocess.run([sys.executable, '-B', str(reader), 'verify', '--out', str(base),
                           '--seal', Q102_PACKAGE_SHA], check=True, capture_output=True,
                          text=True)
    result = json.loads(proc.stdout)
    return result


def source_readback(root, pins):
    manifest = root / 'source/source.sha256'
    q103 = pins['source']
    need((q103['commit'], q103['tree'], q103['files'], q103['base_commit'],
          q103['base_tree']) == (Q103_COMMIT, Q103_TREE, Q103_FILES, Q102_COMMIT, Q102_TREE)
         and digest(manifest) == Q103_MANIFEST_SHA, 'q103 or q102 source pins differ')
    expected = entries(manifest)
    need(len(expected) == Q103_FILES, 'q103 source inventory count differs')
    with tempfile.TemporaryDirectory(prefix='surface-md3-q103-medium-readback-', dir=TMP) as temp:
        repo = Path(temp) / 'source'
        subprocess.run(['git', 'clone', '--quiet', '--no-checkout',
                        str(root / 'source/source.bundle'), str(repo)], check=True)
        need(git(repo, 'rev-parse', Q103_COMMIT) == Q103_COMMIT,
             'q103 source bundle commit differs')
        git(repo, 'switch', '--quiet', '--detach', Q103_COMMIT)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q103_TREE,
             'q103 source tree differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(expected),
             'q103 source inventory differs')
        check_files(repo, expected)
        git(repo, 'switch', '--quiet', '--detach', Q102_COMMIT)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q102_TREE,
             'accepted q102 parent tree differs')
        base_index = root / 'base/q102-source.sha256'
        need(digest(base_index) == Q102_MANIFEST_SHA,
             'accepted q102 source manifest is not preserved')
        base_files = entries(base_index)
        need(len(base_files) == Q102_FILES and set(git(repo, 'ls-files').splitlines()) == set(base_files),
             'q102 parent inventory differs')
        check_files(repo, base_files)
        git(repo, 'apply', '--index', str(root / 'source/forward.patch'))
        need(git(repo, 'write-tree') == Q103_TREE,
             'q103 forward patch does not reproduce the tested tree')


def build_readback(root, pins):
    build = root / 'build'
    cfg = data(root / 'browser/config.json')
    native_cfg = data(root / 'native/config.json')
    source = pins['source']
    for item in (cfg, native_cfg):
        need((item['source_commit'], item['source_tree'], item['source_files'],
              item['source_sha256']) == (source['commit'], source['tree'], source['files'],
                                         digest(root / 'source/source.sha256')),
             'runtime config differs from pinned source')
    need((build / 'BUILD-COMPLETE').read_text().splitlines() ==
         [source['tree'], digest(root / 'source/source.sha256')],
         'build completion marker differs')
    need((build / 'source-before.log').read_bytes() == (build / 'source-after.log').read_bytes(),
         'source changed during the stock build')
    need(digest(build / 'stock.sha256') == cfg['build_sha256']
         and entries(build / 'stock.sha256')['stock/debug/surface-e2e'] == cfg['runner_sha256'],
         'stock Browser binary manifest differs')
    need(digest(build / 'native.sha256') == native_cfg['binary_sha256']
         and set(entries(build / 'native.sha256')) == {'surface-devtools', 'surface-material-gallery'},
         'native Gallery binary manifest differs')
    gpu = build / 'gpu'
    check_files(gpu, entries(build / 'gpu.sha256'))
    tests = []
    for name, count, filtered in zip(GPU_LOGS, (16, 2), (8, 0), strict=True):
        log = (gpu / name).read_text()
        found = re.findall(r'^test (\S+) \.\.\. ok$', log, re.M)
        need('backend: Metal' in log and len(found) == count
             and f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; '
                 f'{filtered} filtered out;' in log, f'GPU test result differs: {name}')
        tests.extend(found)
    need(len(set(tests)) == 18, 'GPU passing test names are not unique')
    check = (build / 'check.log').read_text()
    results = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;', check, re.M)
    need(results and all(state == 'ok' and failed == '0' for state, _, failed, _ in results),
         'workspace test result is missing or failed')
    wasm_commands = re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',
                               (build / 'workspace-check.sh').read_text(), re.M)
    wasm_finishes = re.findall(r'^\s*Finished `dev` profile', check.rsplit('test result:', 1)[-1], re.M)
    need(len(wasm_commands) == len(wasm_finishes) == 3,
         'three workspace Wasm checks are absent')
    focused = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*?(\d+) filtered out;',
                         (build / 'font-weight-tests.log').read_text(), re.M)
    need(focused and focused[0][0:4] == ('ok', '2', '0', '0'),
         'focused bundled font-weight tests did not pass twice')
    return {'workspace_tests': sum(int(row[1]) for row in results),
            'workspace_ignored': sum(int(row[3]) for row in results),
            'wasm_checks': len(wasm_finishes), 'metal_tests': sorted(tests),
            'focused_font_tests': 2}


def native_readback(root):
    folder = root / 'native'
    config = data(folder / 'config.json')
    template_dir = folder / 'tools'
    check_files(template_dir, entries(template_dir / 'TEMPLATES.sha256'))
    sys.path.insert(0, str(template_dir))
    module = runpy.run_path(str(folder / 'tools/replay.py'))
    out = folder / 'run'
    result = module['verify'](out, digest(out / 'SHA256SUMS'), digest(folder / 'config.json'),
                             config['source_sha256'], config['binary_sha256'])
    report = data(out / 'report.json')
    need(report['source_sha256'] == config['source_sha256']
         and report['binary_sha256'] == config['binary_sha256']
         and result['captures'] == 4 and result['transport_pngs'] == 12
         and result['reaped_children'] == 4,
         'native repeated capture or binary/source pins differ')
    return result


def browser_helper_readback(folder, inputs):
    names = {
        'guard_sha256': 'observe-focused-original.py',
        'common_helper_sha256': 'evidence_common.py',
        'verifier_sha256': 'browser.py',
        'snackbar_reader_sha256': 'verify_snackbar_motion.py',
        'radio_reader_sha256': 'verify_radio_contrast.py',
        'radio_journey_sha256': 'verify_radio_journey.py',
        'snackbar_keyboard_sha256': 'verify_snackbar_keyboard.py',
        'checkbox_reader_sha256': 'verify_checkbox_contrast.py',
        'switch_reader_sha256': 'verify_switch_contrast.py',
        'switch_drag_reader_sha256': 'verify_switch_drag.py',
        'tooltip_motion_reader_sha256': 'verify_tooltip_motion.py',
        'tab_badges_reader_sha256': 'verify_tab_badges.py',
        'badge_motion_reader_sha256': 'verify_badge_motion.py',
        'tab_page_swipe_reader_sha256': 'verify_tab_page_swipe.py',
        'badge_label_reader_sha256': 'verify_badge_label.py',
        'tab_system_colors_reader_sha256': 'verify_tab_system_colors.py',
        'hero_carousel_reader_sha256': 'verify_hero_carousel.py',
        'icon_only_tabs_reader_sha256': 'verify_icon_only_tabs.py',
        'app_bar_badges_reader_sha256': 'verify_app_bar_badges.py',
        'tab_label_fitting_reader_sha256': 'verify_tab_label_fitting.py',
    }
    for field, name in names.items():
        need(inputs.get(field) == digest(folder / name), f'Browser helper differs: {name}')


def browser_readback(root, pins):
    folder = root / 'browser'
    run = folder / 'run'
    config = data(folder / 'config.json')
    invocation = data(run / 'invocation.json')
    inputs = invocation['inputs']
    need(inputs == data(run / 'inputs-after.json')
         and inputs['config_sha256'] == digest(folder / 'config.json')
         and invocation['argv'][0] == config['runner'] and invocation['argv'][-1] == 'material',
         'stock Browser inputs or command differ')
    for key in ('source_commit', 'source_tree', 'source_files', 'source_sha256',
                'build_sha256', 'runner_sha256'):
        need(inputs[key] == config[key], f'Browser config differs: {key}')
    window = data(run / 'headless-window-observation.json')
    events = sorted(window['guard_events'], key=lambda event: event['pid'])
    ledger = sorted((data(path) for path in (run / 'guard-ledger').glob('*.json')),
                    key=lambda event: event['pid'])
    need(events == ledger, 'Browser guard ledger differs')
    browser_tools = folder / 'tools'
    check_files(browser_tools, entries(folder / 'tools.sha256'))
    browser_helper_readback(browser_tools, inputs)
    sys.path.insert(0, str(folder / 'tools'))
    checker = runpy.run_path(str(folder / 'tools/browser.py'))
    result = checker['verify_run'](run, window, inputs, Path(pins['browser_run']))
    need(json_equal(result, data(run / STOCK_RECEIPT)) and result['material_steps'] == 417,
         'original stock Browser receipt is not the exact 417-step run')
    medium_reader = runpy.run_path(str(root / 'read-medium-browser.py'))
    need(digest(root / 'read-medium-browser.py') == MEDIUM_READER_SHA,
         'independent Medium reader differs')
    medium = medium_reader['read_gallery'](run / 'artifacts')
    need(json_equal(medium, data(folder / 'medium-readback.json')),
         'original Medium report or PNG readback differs')
    return {'material_steps': result['material_steps'], 'checks': result['checks'],
            'headless': result['headless_and_window_checks'], 'font_weight': medium}


def verify(out, seal):
    out = out.resolve(strict=True)
    index = out / 'SHA256SUMS'
    need(digest(index) == seal, 'package seal differs')
    expected = entries(index)
    live = {path.relative_to(out).as_posix() for path in out.rglob('*')
            if path.is_file() and path != index}
    need(live == set(expected), 'portable file inventory differs')
    check_files(out, expected)
    pins = data(out / 'pins.json')
    need(pins['base_package_sha256'] == Q102_PACKAGE_SHA,
         'accepted q102 evidence seal differs')
    base_index = out / 'base/q102-SHA256SUMS'
    need(digest(base_index) == Q102_PACKAGE_SHA,
         'preserved accepted q102 package seal differs')
    q102_pins = data(out / 'base/q102-pins.json')['source']
    need((q102_pins['commit'], q102_pins['tree'], q102_pins['files']) ==
         (Q102_COMMIT, Q102_TREE, Q102_FILES), 'preserved q102 source receipt differs')
    q102_entries = entries(base_index)
    need(digest(out / 'base/q102-source.sha256') == q102_entries['source/source.sha256']
         and digest(out / 'base/q102-pins.json') == q102_entries['pins.json']
         and digest(out / 'base/q102-divider-evidence.py') == q102_entries['divider-evidence.py']
         and digest(out / 'base/q102-read-divider.py') == q102_entries['read-divider.py'],
         'preserved q102 verification inputs differ from its package index')
    need(digest(out / 'read-medium-browser.py') == MEDIUM_READER_SHA,
         'independent Medium reader differs')
    source_readback(out, pins)
    return {'build': build_readback(out, pins), 'native': native_readback(out),
            'browser': browser_readback(out, pins)}


def stage(args):
    root, out = args.root.resolve(strict=True), args.out.resolve()
    base = args.base_package.resolve(strict=True)
    need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),
         'stage into a new /tmp output directory')
    source = root / 'surface'
    manifest = root / 'source-q103-r6.sha256'
    build = root / 'build-r6'
    commit, tree = git(source, 'rev-parse', 'HEAD', 'HEAD^{tree}').splitlines()
    need((commit, tree, digest(manifest)) == (Q103_COMMIT, Q103_TREE, Q103_MANIFEST_SHA),
         'reviewed q103 R6 source differs')
    need(not git(source, '--no-optional-locks', 'status', '--porcelain')
         and git(source, 'rev-parse', Q103_BRANCH) == commit
         and git(source, 'rev-parse', 'HEAD^^^') == Q102_COMMIT
         and git(source, 'rev-parse', f'{Q102_COMMIT}^{{tree}}') == Q102_TREE,
         'q103 must be clean and based on accepted q102')
    base_result = q102_receipt(base)
    source_files = entries(manifest)
    need(len(source_files) == Q103_FILES, 'q103 source file count differs')
    check_files(source, source_files)
    native_kit = Path((root / 'native-kit-path').read_text().strip()).resolve(strict=True)
    browser_kit = Path((root / 'browser-stock-path').read_text().strip()).resolve(strict=True)
    native_config = native_kit / 'config-build-r6.json'
    browser_config = browser_kit / 'config-r6.json'
    native_run = native_kit / 'run-r6'
    browser_run = (browser_kit / 'run-r6').resolve(strict=True)
    need(native_run.is_relative_to(TMP) and browser_run.is_relative_to(TMP),
         'native and Browser originals must remain under /tmp')
    check_files(build, entries(build / 'stock.sha256'))
    check_files(build / 'native', entries(build / 'native/SHA256SUMS'))
    check_files(build / 'gpu', entries(build / 'gpu.sha256'))
    need(digest(native_kit / 'TEMPLATES.sha256') == NATIVE_TEMPLATES_SHA,
         'native template manifest differs')
    native_templates = entries(native_kit / 'TEMPLATES.sha256')
    check_files(native_kit, native_templates)
    sys.path.insert(0, str(browser_kit))
    browser_checker = runpy.run_path(str(browser_kit / 'browser.py'))
    observed = browser_checker['inputs'](argparse.Namespace(config=browser_config,
                                                              config_sha256=digest(browser_config)))
    need(observed == data(browser_run / 'invocation.json')['inputs'],
         'live source/build pins differ from original Browser attempt')
    browser_helper_readback(browser_kit, observed)
    medium_reader = runpy.run_path(str(root / 'read-medium-browser.py'))
    medium = medium_reader['read_gallery'](browser_run / 'artifacts')
    expected_medium = root / 'font-weight-pixels-r6.json'
    need(expected_medium.is_file() and json_equal(medium, data(expected_medium)),
         'independent original Typography Medium readback is missing or differs')
    out.mkdir(mode=0o700)
    (out / 'source').mkdir()
    git(source, 'bundle', 'create', str(out / 'source/source.bundle'), Q103_BRANCH)
    patch = subprocess.check_output(['git', '-C', str(source), 'diff', '--binary', '--full-index',
                                     Q102_COMMIT, Q103_COMMIT])
    (out / 'source/forward.patch').write_bytes(patch)
    copy(manifest, out / 'source/source.sha256')
    copy(source / 'scripts/check.sh', out / 'build/workspace-check.sh')
    copy(base / 'pins.json', out / 'base/q102-pins.json')
    copy(base / 'source/source.sha256', out / 'base/q102-source.sha256')
    copy(base / 'SHA256SUMS', out / 'base/q102-SHA256SUMS')
    copy(base / 'divider-evidence.py', out / 'base/q102-divider-evidence.py')
    copy(base / 'read-divider.py', out / 'base/q102-read-divider.py')
    (out / 'base/q102-verified.json').write_text(json.dumps(base_result, indent=2, sort_keys=True) + '\n')
    for name in BUILD_LOGS:
        copy(build / name, out / 'build' / name)
    copy(build / 'native/SHA256SUMS', out / 'build/native.sha256')
    shutil.copytree(build / 'gpu', out / 'build/gpu')
    copy(root / 'build-q103.sh', out / 'build/build-script.sh')
    copy(native_config, out / 'native/config.json')
    for name in native_templates:
        copy(native_kit / name, out / 'native/tools' / name)
    copy(native_kit / 'TEMPLATES.sha256', out / 'native/tools/TEMPLATES.sha256')
    shutil.copytree(native_run, out / 'native/run')
    copy(native_kit / 'run-r6.log', out / 'native/original-run.log')
    copy(browser_config, out / 'browser/config.json')
    for item in browser_kit.iterdir():
        if item.is_file():
            copy(item, out / 'browser/tools' / item.name)
    tools_index = out / 'browser/tools.sha256'
    tool_files = sorted((x for x in (out / 'browser/tools').iterdir() if x.is_file()),
                        key=lambda x: x.name)
    tools_index.write_text(''.join(f'{digest(item)}  {item.name}\n' for item in tool_files))
    for name in ('invocation.json', 'inputs-after.json', 'headless-window-observation.json',
                 'runner.log', STOCK_RECEIPT):
        copy(browser_run / name, out / 'browser/run' / name)
    for name in ('guard-ledger', 'artifacts'):
        shutil.copytree(browser_run / name, out / 'browser/run' / name)
    copy(browser_kit / 'run-r6.log', out / 'browser/original-run.log')
    copy(root / 'read-medium-browser.py', out / 'read-medium-browser.py')
    copy(expected_medium, out / 'browser/medium-readback.json')
    pins = {'source': {'commit': commit, 'tree': tree, 'files': len(source_files),
                       'base_commit': Q102_COMMIT, 'base_tree': Q102_TREE},
            'base_package_sha256': Q102_PACKAGE_SHA, 'browser_run': str(browser_run)}
    (out / 'pins.json').write_text(json.dumps(pins, indent=2, sort_keys=True) + '\n')
    copy(Path(__file__), out / 'medium-evidence.py')
    index = out / 'SHA256SUMS'
    files = sorted((item for item in out.rglob('*') if item.is_file()),
                   key=lambda item: item.relative_to(out).as_posix())
    index.write_text(''.join(f'{digest(item)}  {item.relative_to(out).as_posix()}\n' for item in files))
    seal = digest(index)
    return {'package': str(out), 'seal': seal, 'q102_verification': base_result,
            'result': verify(out, seal)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    stage_parser = commands.add_parser('stage')
    for name in ('root', 'out', 'base-package'):
        stage_parser.add_argument('--' + name, type=Path, required=True)
    verify_parser = commands.add_parser('verify')
    verify_parser.add_argument('--out', type=Path, required=True)
    verify_parser.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""Stage or verify portable q104 Checkbox Error evidence. Never builds or launches."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import runpy
import shutil
import subprocess
import sys
import tempfile

TMP = Path('/tmp').resolve()
Q104 = '851f454964026717000511489b2bc451f2026937'
Q104_TREE = '1d41341c96ec60eb2cbc9f21f5f1e02dc287894b'
Q104_BRIDGE = 'f3607433f7c82dfbbf2eaeb5ae0280c08ab99e30'
Q104_BRIDGE_TREE = '264736988ab5ea1aa171e25011c45e93782c3455'
Q103 = '616b4f9b330ce436a2c687d8e4775ad443f1337a'
Q103_TREE = '1180c5c0aa50b50b2f6e127bcff49c7e9823826c'
Q103_PACKAGE = '43ce6cbc7965618f1d81100fb08eaaefcd4749bee0d6a4036737da21f7a81129'
Q104_MANIFEST = '7c619048d378c5a54459d7e79475f314c3d34d22ee8ea6698ed54712beb7091b'
Q104_FILES = 725
Q104_BRANCH = 'refs/heads/codex/md3-checkbox-error-states-v01104'
Q103_MANIFEST = '5b6bd18af142430cf36a3c8fb0471ff064f94d74d66ce47fdacb826268fd57e5'
Q103_FILES = 725
CONTROLLER = 'f4f54e163cb384a8aaba49b700ce349c7cc90389d7b2ce27788a0b4ff01830eb'
STOCK_RECEIPT = 'verified-checkbox-errors-stock.json'
GPU_LOGS = (('offscreen.log', 16, 8), ('text-selection.log', 2, 0))
FOCUSED_TESTS = (
    'checkbox_demo::tests::compact_rtl_error_has_visible_help_and_a_reachable_wrapped_label',
    'checkbox_demo::tests::checked_children_control_the_parent_without_changing_the_locked_row',
)
HEX = re.compile(r'^[0-9a-f]{64}$')


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    with Path(path).open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def data(path):
    return json.loads(Path(path).read_text())


def git(repo, *args):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS='0')
    return subprocess.check_output(['git', '-C', str(repo), *args], text=True, env=env).strip()


def manifest(path, ordered=True):
    rows = {}
    names = []
    for line in Path(path).read_text().splitlines():
        stamp, name = line.split('  ', 1)
        rel = PurePosixPath(name)
        need(HEX.fullmatch(stamp) and not rel.is_absolute() and '..' not in rel.parts
             and rel.as_posix() == name and name not in rows, f'invalid manifest row: {name}')
        rows[name] = stamp
        names.append(name)
    need(rows and (not ordered or names == sorted(names)), f'empty or unsorted manifest: {path}')
    return rows


def check_files(root, expected):
    root = Path(root).resolve(strict=True)
    for name, stamp in expected.items():
        item = root / name
        need(item.is_file() and not item.is_symlink() and item.resolve().is_relative_to(root)
             and sha(item) == stamp, f'manifest input differs: {item}')


def copy(src, dst):
    dst = Path(dst)
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)


def test_results(path):
    text = Path(path).read_text(errors='replace')
    rows = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',
                      text, re.M)
    need(rows and all(state == 'ok' and failed == '0' for state, _, failed, _ in rows),
         f'Rust test result missing or failed: {path}')
    return {'passed': sum(int(p) for _, p, _, _ in rows),
            'ignored': sum(int(i) for _, _, _, i in rows)}


def verify_q103_base(base):
    base = Path(base).resolve(strict=True)
    need(sha(base / 'SHA256SUMS') == Q103_PACKAGE, 'accepted q103 package seal differs')
    pins = data(base / 'pins.json')['source']
    need((pins['commit'], pins['tree'], pins['files']) == (Q103, Q103_TREE, Q103_FILES),
         'accepted q103 source pins differ')
    need(sha(base / 'source/source.sha256') == Q103_MANIFEST,
         'accepted q103 manifest differs')
    verifier = base / 'medium-evidence.py'
    result = subprocess.run([sys.executable, '-E', '-B', str(verifier), 'verify',
                             '--out', str(base), '--seal', Q103_PACKAGE],
                            check=True, capture_output=True, text=True)
    summary = json.loads(result.stdout)
    return {'verified': True, 'package_sha256': Q103_PACKAGE,
            'source': pins, 'summary_sha256': hashlib.sha256(
                json.dumps(summary, sort_keys=True).encode()).hexdigest()}


def source_verify(root, pins):
    folder = root / 'source'
    need(sha(folder / 'source.sha256') == Q104_MANIFEST, 'q104 source manifest seal differs')
    need((pins['source']['commit'], pins['source']['tree'], pins['source']['files'],
          pins['source']['base_commit'], pins['source']['base_tree']) ==
         (Q104, Q104_TREE, Q104_FILES, Q103, Q103_TREE), 'q104/q103 source pins differ')
    need((pins['source']['integration_commit'], pins['source']['integration_tree']) ==
         (Q104_BRIDGE, Q104_BRIDGE_TREE), 'q104 integration commit pins differ')
    rows = manifest(folder / 'source.sha256')
    need(len(rows) == Q104_FILES, 'q104 source file count differs')
    with tempfile.TemporaryDirectory(prefix='surface-md3-q104-checkbox-readback-', dir=TMP) as td:
        repo = Path(td) / 'source'
        subprocess.run(['git', 'clone', '--quiet', '--no-checkout',
                        str(folder / 'source.bundle'), str(repo)], check=True,
                       capture_output=True, text=True)
        git(repo, 'switch', '--quiet', '--detach', Q104)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q104_TREE, 'q104 source tree differs')
        need(git(repo, 'rev-parse', 'HEAD^') == Q104_BRIDGE
             and git(repo, 'rev-parse', f'{Q104_BRIDGE}^') == Q103
             and git(repo, 'rev-parse', f'{Q104_BRIDGE}^{{tree}}') == Q104_BRIDGE_TREE,
             'q104 integration ancestry differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(rows), 'q104 source inventory differs')
        check_files(repo, rows)
        git(repo, 'switch', '--quiet', '--detach', Q103)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q103_TREE, 'q103 base tree differs')
        base_rows = manifest(root / 'base/q103-source.sha256')
        need(sha(root / 'base/q103-source.sha256') == Q103_MANIFEST
             and len(base_rows) == Q103_FILES, 'q103 base source manifest differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(base_rows), 'q103 base inventory differs')
        check_files(repo, base_rows)
        git(repo, 'apply', '--index', str(folder / 'forward.patch'))
        need(git(repo, 'write-tree') == Q104_TREE, 'q104 forward patch does not recreate source tree')
    need(sha(folder / 'forward.patch') == pins['source']['patch_sha256'], 'q104 patch digest differs')
    return len(rows)


def build_verify(root, pins, physical=False):
    build = root / 'build'
    b = pins['build']
    need((build / 'BUILD-COMPLETE').read_text().splitlines() ==
         [pins['source']['tree'], pins['source']['manifest_sha256']], 'build completion marker differs')
    need((build / 'source-before.log').read_bytes() == (build / 'source-after.log').read_bytes(),
         'source changed during the build')
    stock = manifest(build / 'stock.sha256')
    native = manifest(build / 'native/SHA256SUMS')
    gpu = manifest(build / 'gpu.sha256')
    need(sha(build / 'stock.sha256') == b['stock_sha256']
         and sha(build / 'native/SHA256SUMS') == b['native_sha256']
         and sha(build / 'gpu.sha256') == b['gpu_sha256'], 'build manifest digest differs')
    if physical:
        check_files(build, stock)
        check_files(build / 'native', native)
    check_files(build / 'gpu', gpu)
    need(len(native) == 2 and set(native) == {'surface-material-gallery', 'surface-devtools'},
         'native binary manifest inventory differs')
    need(stock.get('stock/debug/surface-e2e') == b['runner_sha256'], 'stock runner hash differs')
    check = test_results(build / 'logs/check.log')
    focused = (build / 'logs/checkbox-tests.log').read_text(errors='replace')
    seen = re.findall(r'^test (checkbox_demo::tests::\S+) \.\.\. ok$', focused, re.M)
    need(tuple(seen) == FOCUSED_TESTS, 'the two focused Checkbox tests did not pass exactly')
    need(re.search(r'test result: ok\. 2 passed; 0 failed; 0 ignored;', focused),
         'focused Checkbox tests did not report two passes')
    need('provenance:' in (build / 'logs/check.log').read_text(), 'provenance check is absent')
    wasm_commands = re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',
                               (build / 'workspace-check.sh').read_text(), re.M)
    wasm_finished = re.findall(r'^\s*Finished `dev` profile',
                               (build / 'logs/check.log').read_text().rsplit('test result:', 1)[-1], re.M)
    need(len(wasm_commands) == len(wasm_finished) == 3, 'three workspace Wasm checks are absent')
    metal = []
    for name, count, filtered in GPU_LOGS:
        text = (build / 'gpu' / name).read_text(errors='replace')
        tests = re.findall(r'^test (\S+) \.\.\. ok$', text, re.M)
        need('backend: Metal' in text and len(tests) == count
             and f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out;' in text,
             f'Metal test receipt differs: {name}')
        metal.extend(tests)
    need(len(set(metal)) == 18, 'Metal passing test names are not unique')
    return {'workspace': check, 'focused_checkbox_tests': 2, 'wasm_checks': 3,
            'metal_tests': sorted(metal), 'stock_files': len(stock),
            'native_binary_count': len(native), 'gpu_files': len(gpu)}


def native_verify(root, pins):
    folder = root / 'native'
    config = data(folder / 'config.json')
    need(sha(folder / 'config.json') == pins['native']['config_sha256'],
         'native config digest differs')
    tools = folder / 'tools'
    rows = manifest(tools / 'TEMPLATES.sha256', ordered=False)
    check_files(tools, rows)
    sys.path.insert(0, str(tools))
    module = runpy.run_path(str(tools / 'checkbox_native.py'))
    result = module['verify'](folder / 'run', pins['native']['config_sha256'],
                              sha(folder / 'run/SHA256SUMS'))
    report = data(folder / 'run/report.json')
    need(report['config_sha256'] == pins['native']['config_sha256']
         and report['inputs_before'] == report['inputs_after'], 'native source/build inputs changed')
    need(result == pins['native']['result'], 'native result receipt differs')
    need((config['source_commit'], config['source_tree'], config['source_files'],
          config['source_sha256']) == (pins['source']['commit'], pins['source']['tree'],
                                       pins['source']['files'], pins['source']['manifest_sha256'])
         and config['binary_sha256'] == pins['build']['native_sha256'],
         'native source/binary config pins differ')
    need(result['profiles'] == 2 and result['independent_processes'] == 4
         and result['capture_poses'] == 8 and result['transport_originals'] == 24
         and result['zero_window_samples'] == 12, 'native capture scope differs')
    return result


def browser_verify(root, pins):
    folder = root / 'browser'
    run = folder / 'run'
    config = data(folder / 'config.json')
    need(sha(folder / 'config.json') == pins['browser']['config_sha256'], 'Browser config digest differs')
    receipt = data(run / STOCK_RECEIPT)
    inputs = data(run / 'invocation.json')['inputs']
    need(inputs == data(run / 'inputs-after.json'), 'Browser source/build inputs changed')
    for key, value in (('source_commit', pins['source']['commit']),
                       ('source_tree', pins['source']['tree']),
                       ('source_files', pins['source']['files']),
                       ('source_sha256', pins['source']['manifest_sha256']),
                       ('build_sha256', pins['build']['stock_sha256'])):
        need(inputs[key] == config[key] == value, f'Browser config differs: {key}')
    tool_rows = manifest(folder / 'tools.sha256')
    check_files(folder / 'tools', tool_rows)
    sys.path.insert(0, str(folder / 'tools'))
    checker = runpy.run_path(str(folder / 'tools/browser.py'))
    window = data(run / 'headless-window-observation.json')
    result = checker['verify_run'](run, window, inputs, Path(pins['browser']['original_run']))
    need(result == receipt and result['material_steps'] == 419 and result['checkbox_errors'],
         'original Browser run or Checkbox Error proof differs')
    return result


def verify_package(out, seal):
    out = Path(out).resolve(strict=True)
    index = out / 'SHA256SUMS'
    need(HEX.fullmatch(seal or '') and sha(index) == seal, 'package seal differs')
    rows = manifest(index)
    actual = {p.relative_to(out).as_posix() for p in out.rglob('*')
              if p.is_file() and p != index}
    need(actual == set(rows), 'package inventory has missing or extra files')
    check_files(out, rows)
    tools = manifest(out / 'TOOLS.sha256')
    check_files(out, tools)
    pins = data(out / 'pins.json')
    q103 = verify_q103_base(out / 'base/q103')
    count = source_verify(out, pins)
    build = build_verify(out, pins)
    native = native_verify(out, pins)
    browser = browser_verify(out, pins)
    controller = out / 'controller'
    need(sha(controller / 'CONTROLLER-r6.sha256') == CONTROLLER,
         'q104 controller manifest seal differs')
    controller_rows = manifest(controller / 'CONTROLLER-r6.sha256', ordered=False)
    check_files(controller, controller_rows)
    return {'files': len(rows), 'q103_accepted_base': 'verified', 'source_files': count,
            'build': build, 'native': native, 'browser': browser,
            'q103_base_scope': q103}


def stage(args):
    root = args.source_root.resolve(strict=True)
    out = args.out.resolve()
    base = args.q103_package.resolve(strict=True)
    need(root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),
         'source and new output must remain under /tmp')
    src = root / 'surface'
    manifest_path = root / 'source-q104-r6.sha256'
    source_rows = manifest(manifest_path)
    commit, tree = git(src, 'rev-parse', 'HEAD', 'HEAD^{tree}').splitlines()
    need((commit, tree, len(source_rows), sha(manifest_path)) ==
         (Q104, Q104_TREE, Q104_FILES, Q104_MANIFEST), 'reviewed q104 source differs')
    need(not git(src, '--no-optional-locks', 'status', '--porcelain')
         and git(src, 'rev-parse', Q104_BRANCH) == Q104
         and git(src, 'rev-parse', 'HEAD^') == Q104_BRIDGE
         and git(src, 'rev-parse', f'{Q104_BRIDGE}^') == Q103
         and git(src, 'rev-parse', f'{Q104_BRIDGE}^{{tree}}') == Q104_BRIDGE_TREE
         and git(src, 'rev-parse', f'{Q103}^{{tree}}') == Q103_TREE,
         'q104 must be clean and retain the pinned integration path from accepted q103')
    check_files(src, source_rows)
    base_result = verify_q103_base(base)
    build = root / 'build-r6'
    native_kit = Path((root / 'native-kit-path').read_text().strip()).resolve(strict=True)
    browser_kit = Path((root / 'browser-stock-path').read_text().strip()).resolve(strict=True)
    native_run = args.native_run.resolve(strict=True)
    browser_run = args.browser_run.resolve(strict=True)
    native_config_path = args.native_config.resolve(strict=True)
    browser_config_path = args.browser_config.resolve(strict=True)
    native_config = data(native_config_path)
    browser_config = data(browser_config_path)
    need(sha(native_config_path) == args.native_config_sha256
         and sha(browser_config_path) == args.browser_config_sha256, 'runtime config SHA differs')
    for cfg in (native_config, browser_config):
        need((cfg['source_commit'], cfg['source_tree'], cfg['source_files'], cfg['source_sha256']) ==
             (Q104, Q104_TREE, Q104_FILES, Q104_MANIFEST), 'runtime source pin differs')
    need(browser_config['build_root'] == str(build)
         and Path(browser_config['runner']).resolve() == build / 'stock/debug/surface-e2e',
         'Browser config does not use q104 build-r6')
    need(Path(native_config['binary_manifest']).resolve() == build / 'native/SHA256SUMS'
         and native_config['binary_sha256'] == sha(build / 'native/SHA256SUMS')
         and browser_config['build_sha256'] == sha(build / 'stock.sha256'),
         'runtime binary manifest pins differ from q104 build')
    controller_rows = manifest(root / 'CONTROLLER-r6.sha256', ordered=False)
    need(sha(root / 'CONTROLLER-r6.sha256') == CONTROLLER,
         'q104 controller manifest seal differs')
    check_files(root, controller_rows)
    browser_kit_rows = manifest(browser_kit / 'TEMPLATES.sha256', ordered=False)
    native_kit_rows = manifest(native_kit / 'TEMPLATES.sha256', ordered=False)
    check_files(browser_kit, browser_kit_rows)
    check_files(native_kit, native_kit_rows)
    build / 'stock.sha256'
    # Validate all runtime receipts before making the destination.
    build_temp = Path(tempfile.mkdtemp(prefix='q104-validate-', dir=TMP))
    try:
        # The build checker expects the final package layout. Use a disposable in-/tmp mirror.
        (build_temp / 'build').mkdir()
        for name in ('BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256', 'native', 'gpu', 'gpu.sha256'):
            item = build / name
            if item.is_dir():
                shutil.copytree(item, build_temp / 'build' / item.name)
            else:
                copy(item, build_temp / 'build' / item.name)
        (build_temp / 'build/logs').mkdir()
        for name in ('check.log', 'fmt.log', 'checkbox-tests.log', 'native-check.log', 'wasm-check.log', 'native.log', 'web.log'):
            copy(build / name, build_temp / 'build/logs' / name)
        copy(src / 'scripts/check.sh', build_temp / 'build/workspace-check.sh')
        # Build validation uses candidate source pins and manifest hashes from the frozen configs.
        stock_sha = sha(build / 'stock.sha256')
        native_sha = sha(build / 'native/SHA256SUMS')
        gpu_sha = sha(build / 'gpu.sha256')
        bpin = {'stock_sha256': stock_sha, 'native_sha256': native_sha, 'gpu_sha256': gpu_sha,
                'runner_sha256': browser_config['runner_sha256']}
        build_pins = {'source': {'tree': Q104_TREE, 'manifest_sha256': Q104_MANIFEST}, 'build': bpin}
        shutil.copytree(build / 'stock', build_temp / 'build/stock')
        build_result = build_verify(build_temp, build_pins, physical=True)
    finally:
        shutil.rmtree(build_temp)
    # The exact original readers must pass against the original runtime directories.
    sys.path.insert(0, str(native_kit))
    native_module = runpy.run_path(str(native_kit / 'checkbox_native.py'))
    native_result = native_module['verify'](native_run, args.native_config_sha256,
                                            sha(native_run / 'SHA256SUMS'))
    need(native_result['profiles'] == 2 and native_result['independent_processes'] == 4
         and native_result['capture_poses'] == 8 and native_result['transport_originals'] == 24
         and native_result['zero_window_samples'] == 12,
         'native replay lacks the required repeat/capture/transport evidence')
    sys.path.insert(0, str(browser_kit))
    browser_module = runpy.run_path(str(browser_kit / 'browser.py'))
    browser_inputs = browser_module['inputs'](argparse.Namespace(config=browser_config_path,
                                                                  config_sha256=args.browser_config_sha256))
    window = data(browser_run / 'headless-window-observation.json')
    browser_result = browser_module['verify_run'](browser_run, window, browser_inputs)
    need(data(browser_run / STOCK_RECEIPT) == json.loads(json.dumps(browser_result))
         and browser_result['material_steps'] == 419 and browser_result['checkbox_errors'],
         'original 419-step Browser receipt or Checkbox Error image proof differs')
    out.mkdir(mode=0o700)
    (out / 'source').mkdir()
    git(src, 'bundle', 'create', str(out / 'source/source.bundle'), Q104_BRANCH)
    patch = subprocess.check_output(['git', '-C', str(src), 'diff', '--binary', '--full-index', Q103, Q104])
    (out / 'source/forward.patch').write_bytes(patch)
    copy(manifest_path, out / 'source/source.sha256')
    (out / 'base').mkdir()
    shutil.copytree(base, out / 'base/q103')
    copy(base / 'source/source.sha256', out / 'base/q103-source.sha256')
    (out / 'build').mkdir()
    for name in ('BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256'):
        copy(build / name, out / 'build' / name)
    copy(build / 'native/SHA256SUMS', out / 'build/native/SHA256SUMS')
    copy(build / 'gpu.sha256', out / 'build/gpu.sha256')
    shutil.copytree(build / 'gpu', out / 'build/gpu')
    copy(src / 'scripts/check.sh', out / 'build/workspace-check.sh')
    for name in ('check.log', 'fmt.log', 'checkbox-tests.log', 'native-check.log', 'wasm-check.log', 'native.log', 'web.log'):
        copy(build / name, out / 'build/logs' / name)
    copy(args.native_config, out / 'native/config.json')
    copy(native_kit / 'TEMPLATES.sha256', out / 'native/tools/TEMPLATES.sha256')
    for name in native_kit_rows:
        copy(native_kit / name, out / 'native/tools' / name)
    shutil.copytree(native_run, out / 'native/run')
    copy(native_run.parent / f'{native_run.name}.log', out / 'native/original-run.log')
    copy(args.browser_config, out / 'browser/config.json')
    (out / 'browser/tools').mkdir(parents=True)
    for name in browser_kit_rows:
        copy(browser_kit / name, out / 'browser/tools' / name)
    copy(browser_kit / 'TEMPLATES.sha256', out / 'browser/tools/TEMPLATES.sha256')
    (out / 'browser/tools.sha256').write_text(''.join(
        f'{sha(p)}  {p.name}\n' for p in sorted((out / 'browser/tools').iterdir()) if p.is_file()))
    for name in ('invocation.json', 'inputs-after.json', 'verified-checkbox-errors-stock.json',
                 'headless-window-observation.json', 'runner.log'):
        copy(browser_run / name, out / 'browser/run' / name)
    for name in ('artifacts', 'guard-ledger'):
        shutil.copytree(browser_run / name, out / 'browser/run' / name)
    copy(browser_run.parent / f'{browser_run.name}.log', out / 'browser/original-run.log')
    (out / 'controller').mkdir()
    copy(root / 'CONTROLLER-r6.sha256', out / 'controller/CONTROLLER-r6.sha256')
    for name in controller_rows:
        copy(root / name, out / 'controller' / name)
    pins = {'source': {'commit': Q104, 'tree': Q104_TREE, 'files': Q104_FILES,
                       'manifest_sha256': Q104_MANIFEST, 'base_commit': Q103,
                       'base_tree': Q103_TREE, 'integration_commit': Q104_BRIDGE,
                       'integration_tree': Q104_BRIDGE_TREE,
                       'patch_sha256': sha(out / 'source/forward.patch')},
            'base_package_sha256': Q103_PACKAGE,
            'build': {'stock_sha256': sha(build / 'stock.sha256'),
                      'native_sha256': sha(build / 'native/SHA256SUMS'),
                      'gpu_sha256': sha(build / 'gpu.sha256'),
                      'runner_sha256': browser_config['runner_sha256'], 'result': build_result},
            'native': {'config_sha256': args.native_config_sha256, 'result': native_result},
            'browser': {'config_sha256': args.browser_config_sha256,
                        'original_run': str(browser_run), 'result': browser_result}}
    (out / 'pins.json').write_text(json.dumps(pins, indent=2, sort_keys=True) + '\n')
    copy(Path(__file__), out / 'checkbox_evidence.py')
    for name in ('README.md', 'requirements.txt', 'TOOLS.sha256'):
        copy(Path(__file__).with_name(name), out / name)
    index = out / 'SHA256SUMS'
    paths = sorted((p for p in out.rglob('*') if p.is_file()),
                   key=lambda p: p.relative_to(out).as_posix())
    index.write_text(''.join(f'{sha(p)}  {p.relative_to(out).as_posix()}\n' for p in paths))
    seal = sha(index)
    return {'package': str(out), 'seal': seal, 'result': verify_package(out, seal)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    s = commands.add_parser('stage')
    for name in ('source-root', 'q103-package', 'native-config', 'browser-config',
                 'native-run', 'browser-run', 'out'):
        s.add_argument('--' + name, type=Path, required=True)
    s.add_argument('--native-config-sha256', required=True)
    s.add_argument('--browser-config-sha256', required=True)
    v = commands.add_parser('verify')
    v.add_argument('--out', type=Path, required=True)
    v.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify_package(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()

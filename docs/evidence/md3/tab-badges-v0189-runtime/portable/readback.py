#!/usr/bin/env python3
"""Verify a self-contained draft-local q89 Tabs badges evidence package offline."""
import argparse
import hashlib
import json
import re
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path, PurePosixPath

BASE = '2c4836bb077a97d2374c6ec07e351d02a2c04742'
COMMIT = 'de4de63dbdce648b0e12bee05e3e3846b41ee36c'
TREE = '2c4b7b146847d7b52fd487f1ec4cb81eb0892ed8'
SOURCE_SHA = '35c6074b6f90459b21c2c25210ea2c4e2e25a63be5bb553059bf372770729e89'
NATIVE_CONFIG_SHA = '0b49454ed3e9b1355daf60cae8594dc87e2a762979a40134dfd566b9724bfcec'
NATIVE_RUN_SHA = 'd11221c8f786d4face19c0d8a078e2abd5815eb0c88a7fa84cb1d3be8cb0b611'
BROWSER_CONFIG_SHA = 'e6b950f4a52479dd03677d91e92304be789b0a8365e4ae06b1a244cc81ab9173'
BROWSER_RUN_SHA = '1df2c346b47fc919754c76bddb5d9e70c90f2f8a3074f217dd010fe63b830c51'


def need(ok, message):
    if not ok:
        raise ValueError(message)


def sha(path):
    h = hashlib.sha256()
    with Path(path).open('rb') as stream:
        for block in iter(lambda: stream.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def read(path):
    return json.loads(Path(path).read_text())


def rows(path):
    result, names = {}, []
    for line in Path(path).read_text().splitlines():
        digest, name = line.split('  ', 1)
        item = PurePosixPath(name)
        need(re.fullmatch(r'[0-9a-f]{64}', digest) and item.as_posix() == name
             and not item.is_absolute() and '..' not in item.parts and name not in result,
             f'unsafe or duplicate manifest entry: {name}')
        result[name] = digest
        names.append(name)
    need(names == sorted(names) and names, f'empty or unsorted manifest: {path}')
    return result


def files(root, manifest):
    root = Path(root).resolve()
    expected = rows(manifest)
    for name, digest in expected.items():
        path = root / name
        need(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root)
             and sha(path) == digest, f'manifest mismatch: {name}')
    return expected


def verify_outer(root, seal):
    path = root / 'SHA256SUMS'
    need(sha(path) == seal, 'outer package seal differs')
    expected = rows(path)
    actual = {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p != path}
    need(actual == set(expected), 'outer package inventory differs')
    for name, digest in expected.items():
        path = root / name
        need(not path.is_symlink() and sha(path) == digest, f'outer file digest differs: {name}')
    return expected


def replay_source(root, pins):
    source = root / 'source'
    bundle, patch = source / 'source.bundle', source / 'forward.patch'
    need(sha(bundle) == pins['source']['bundle_sha256']
         and sha(patch) == pins['source']['forward_patch_sha256'], 'source archive or patch digest differs')
    need(sha(source / 'source-q89-draft.sha256') == SOURCE_SHA, 'source inventory digest differs')
    with tempfile.TemporaryDirectory(prefix='surface-q89-readback-', dir='/tmp') as temp:
        repo = Path(temp) / 'repo'
        subprocess.run(['git', 'clone', '--quiet', '--no-checkout', str(bundle), str(repo)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        commit, tree = subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD', 'HEAD^{tree}'], text=True).splitlines()
        need((commit, tree) == (COMMIT, TREE), 'source bundle head differs')
        need(subprocess.check_output(['git', '-C', str(repo), 'merge-base', 'HEAD', BASE], text=True).strip() == BASE,
             'q88 base is not in source archive ancestry')
        subprocess.run(['git', '-C', str(repo), 'switch', '--quiet', '--detach', BASE], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'apply', '--check', '--binary', str(patch)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'apply', '--binary', str(patch)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'add', '-A'], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        need(subprocess.check_output(['git', '-C', str(repo), 'write-tree'], text=True).strip() == TREE,
             'source bundle plus patch does not reproduce the q89 tree')
        source_files = rows(source / 'source-q89-draft.sha256')
        actual = {p.relative_to(repo).as_posix() for p in repo.rglob('*')
                  if (p.is_file() or p.is_symlink()) and '.git' not in p.relative_to(repo).parts}
        need(actual == set(source_files), 'reconstructed source inventory differs')
        for name, digest in source_files.items():
            need(sha(repo / name) == digest, f'reconstructed source file differs: {name}')
    return {'commit': COMMIT, 'tree': TREE, 'files': 719, 'replayed_from': BASE}


def verify_build(root, pins):
    build = root / 'build'
    receipt_rows = files(build, build / 'receipts.sha256')
    need({p.relative_to(build).as_posix() for p in build.rglob('*') if p.is_file()
          and p != build / 'receipts.sha256'} == set(receipt_rows),
         'lean build receipt file inventory differs')
    need(sha(build / 'receipts.sha256') == pins['build']['receipt_manifest_sha256'],
         'build receipt manifest digest differs')
    stock = rows(build / 'stock.sha256')
    need(sha(build / 'stock.sha256') == pins['build']['stock_manifest_sha256']
         and len(stock) == pins['build']['stock_files'] == 5
         and pins['browser']['input_pins']['build_sha256'] == sha(build / 'stock.sha256')
         and pins['browser']['input_pins']['build_files'] == len(stock)
         and 'stock/debug/surface-e2e' in stock
         and stock['stock/debug/surface-e2e'] == pins['browser']['input_pins']['runner_sha256']
         and any(name.startswith('stock/web/release/material-gallery/') for name in stock),
         'original stock manifest or runner pin differs')
    native_manifest = build / 'native/SHA256SUMS'
    native = rows(native_manifest)
    need(sha(native_manifest) == pins['build']['native_binary_manifest_sha256']
         and len(native) == pins['build']['native_binary_files'] == 2,
         'original native binary manifest differs')
    need(pins['build']['original_binary_manifests_checked_during_staging'] is True
         and pins['build']['compiled_stock_and_native_binaries_archived'] is False
         and pins['build']['compiled_wasm_archived'] is False,
         'lean binary omission scope differs')
    need((build / 'BUILD-COMPLETE').read_text().splitlines() == [TREE, SOURCE_SHA],
         'build completion source pins differ')
    gpu = build / 'gpu'
    gpu_manifest = build / 'gpu.sha256'
    gpu_rows = files(gpu, gpu_manifest)
    need(sha(gpu_manifest) == pins['build']['gpu_manifest_sha256']
         and len(gpu_rows) == pins['build']['gpu_files']
         and set(gpu_rows) == {p.name for p in gpu.iterdir() if p.is_file()}, 'GPU receipt inventory differs')
    names = []
    results = []
    for log_name in ('offscreen.log', 'text-selection.log'):
        content = (gpu / log_name).read_text()
        names.extend(re.findall(r'^test ([A-Za-z0-9_:]+) \.\.\. ok$', content, re.M))
        results.append(re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out;', content))
        need('Apple M1 Max' in content and 'IntegratedGpu' in content and 'backend: Metal' in content,
             f'{log_name} does not identify the Metal adapter')
    need(len(names) == len(set(names)) == 18 and results == [[('16', '0', '0', '0', '8')], [('2', '0', '0', '0', '0')]],
         'the two original Metal logs do not contain 18 unique passing tests')
    need({'check.log', 'fmt.log', 'native.log', 'native-check.log', 'wasm-check.log',
          'web.log', 'tabs-and-badge-tests.log', 'source-before.log',
          'source-after.log'} <= {p.name for p in (build / 'logs').glob('*.log')},
         'expected original build and test logs are missing')
    rust_results = re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',
                              (build / 'logs/check.log').read_text())
    rust_totals = [sum(int(row[index]) for row in rust_results) for index in range(3)]
    rust = {'passed': rust_totals[0], 'failed': rust_totals[1], 'ignored': rust_totals[2],
            'result_lines': len(rust_results)}
    need(rust_results and rust_totals == [1657, 0, 20]
         and rust == pins['build']['rust_workspace_tests'], 'Rust test receipts differ')
    need(pins['build']['wasm_log_files'] == ['wasm-check.log', 'web.log'],
         'Wasm receipt file list differs')
    return {'stock_manifest_files': len(stock), 'native_binary_manifest_files': len(native),
            'compiled_binaries_archived': False, 'metal_tests': len(names),
            'rust_workspace_tests': rust, 'wasm_logs': pins['build']['wasm_log_files'],
            'metal_test_names': sorted(names), 'metal_summaries': [results[0][0], results[1][0]]}


def verify_browser(root, pins):
    browser = root / 'browser'
    tools = browser / 'tools'
    expected = files(tools, tools / 'TOOLS.sha256')
    need({p.name for p in tools.iterdir() if p.is_file()} == set(expected) | {'TOOLS.sha256'},
         'Browser tool inventory differs')
    need(sha(tools / 'TOOLS.sha256') == pins['browser']['tools_sha256'], 'Browser tools manifest differs')
    config = browser / 'config.json'
    need(sha(config) == BROWSER_CONFIG_SHA, 'Browser original config digest differs')
    run = browser / 'run'
    need(sha(run / 'verified-tab-badges-stock.json') == BROWSER_RUN_SHA,
         'Browser original success receipt digest differs')
    original_inputs = read(run / 'invocation.json')['inputs']
    need(original_inputs == read(run / 'inputs-after.json') == pins['browser']['input_pins'],
         'Browser invocation or after-run pins differ')
    artifacts = run / 'artifacts'
    png_names = set(pins['browser']['reader_pngs'])
    need('material-switch-thumb-drag-compact-dark-rtl-200.png' in png_names,
         'inherited Switch drag reader image is missing')
    report_names = set(pins['browser']['report_jsons'])
    need({p.name for p in artifacts.glob('*.png')} == png_names
         and {p.name for p in artifacts.glob('*.json')} == report_names,
         'Browser direct-reader PNG or typed-report inventory differs')
    for name in png_names | report_names:
        need((artifacts / name).is_file(), f'missing original Browser artifact: {name}')
    for module_name in ('evidence_common', 'verify_radio_contrast', 'verify_radio_journey',
                        'verify_snackbar_motion', 'verify_checkbox_contrast',
                        'verify_checkbox_errors', 'verify_switch_contrast',
                        'verify_switch_drag', 'verify_tooltip_motion', 'verify_tab_badges'):
        sys.modules.pop(module_name, None)
    sys.path.insert(0, str(tools))
    try:
        module = runpy.run_path(str(tools / 'browser.py'))
        window = read(run / 'headless-window-observation.json')
        original_run = Path(pins['browser']['original_run_root'])
        result = module['verify_run'](run, window, original_inputs, original_run)
    finally:
        sys.path.remove(str(tools))
    saved = read(run / 'verified-tab-badges-stock.json')
    need(result == saved == pins['browser']['result'] and result['material_steps'] == 401
         and result['checks'] == 33996, 'Browser result differs from the original typed receipt')
    return {'material_steps': result['material_steps'], 'checks': result['checks'],
            'chrome_samples': result['chrome_samples'], 'direct_reader_pngs': len(png_names),
            'typed_json_reports': len(report_names), 'headless': result['headless_and_window_checks']}


def verify_native(root, pins):
    native = root / 'native'
    tools, run = native / 'tools', native / 'run'
    tool_rows = files(tools, tools / 'TEMPLATES.sha256')
    need({p.name for p in tools.iterdir() if p.is_file()} == set(tool_rows) | {'TEMPLATES.sha256'},
         'native tool inventory differs')
    need(sha(native / 'config.json') == NATIVE_CONFIG_SHA
         and sha(run / 'SHA256SUMS') == NATIVE_RUN_SHA, 'native original config or run seal differs')
    native_config = read(native / 'config.json')
    need((native_config['source_commit'], native_config['source_tree'], native_config['source_files'],
          native_config['binary_sha256']) == (COMMIT, TREE, 719,
          pins['build']['native_binary_manifest_sha256']), 'native config source or binary pin differs')
    for module_name in ('gallery_transport', 'native_runtime', 'render_helpers'):
        sys.modules.pop(module_name, None)
    sys.path.insert(0, str(tools))
    try:
        module = runpy.run_path(str(tools / 'tabs_native.py'))
        result = module['verify'](run, native / 'config.json', NATIVE_CONFIG_SHA, NATIVE_RUN_SHA)
    finally:
        sys.path.remove(str(tools))
    saved = read(native / 'verified-draft.json')
    need(result == saved == pins['native']['result'] and result['runs'] == 4
         and result['profiles'] == 2 and result['screenshots'] == 12
         and result['visible_windows'] == 0 and result['transports'] == ['Page.screenshot', 'CLI', 'MCP'],
         'native result differs from original typed receipt')
    return result


def verify(root, seal):
    root = Path(root).resolve(strict=True)
    verify_outer(root, seal)
    pins = read(root / 'pins.json')
    need(pins['scope'] == 'draft-local evidence only; not published, merged, or release acceptance',
         'draft scope label differs')
    need(pins['behavior_limit'] == 'At 320 dp and 200% text, the existing fixed long-label wrapping behavior was checked; no responsive-fitting claim.',
         'large-text behavior limit differs')
    source = replay_source(root, pins)
    build = verify_build(root, pins)
    browser = verify_browser(root, pins)
    native = verify_native(root, pins)
    return {'status': 'PASS', 'scope': pins['scope'], 'source': source,
            'build': build, 'browser': browser,
            'native': {'runs': native['runs'], 'profiles': native['profiles'],
                       'screenshots': native['screenshots'], 'visible_windows': native['visible_windows'],
                       'window_samples': native['window_samples'], 'transports': native['transports']},
            'package_seal': seal}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True)
    parser.add_argument('--seal', required=True)
    args = parser.parse_args()
    print(json.dumps(verify(args.root, args.seal), indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()

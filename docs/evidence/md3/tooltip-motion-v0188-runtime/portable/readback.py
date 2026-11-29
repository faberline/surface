#!/usr/bin/env python3
"""Verify the self-contained v0.1.88 candidate runtime package offline."""
import argparse
import hashlib
import json
import re
import runpy
import subprocess
import sys
import tempfile
from pathlib import Path, PurePosixPath

BASE = '87d3d45f5628acffb97d92fa5620c83c1e8c38ac'
COMMIT = '1fe803066feeebcdb8fd720b5dd0db5e6063015f'
TREE = 'a018a7f7334d7bf08def1f888a78c1ca1eed4c2c'
SOURCE_SHA = '8f29ef65011959d0b80594fc401459b084e6fe947f1fe8b09f337f9a330ab6a7'
NATIVE_CONFIG_SHA = 'cdaaca39e2e0d241762f39463b99931afd6fabc85c9fd45614b867d737855143'
NATIVE_RUN_SHA = 'bc0d001bcd8294707c6eb65c66020395e3420b0528893ddd38522fa3341f1ee0'
BROWSER_CONFIG_SHA = 'e3676293cbb1352479f22bc59e2e08495f65e4310158d45d67723f8e1bc4cc0f'
BROWSER_RUN_SHA = '09d74be35ea3df9f536679edb92f82725fda582c57a33d0df4189c258eafcd0c'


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
    need(sha(source / 'source-q88-r1.sha256') == SOURCE_SHA, 'source inventory digest differs')
    with tempfile.TemporaryDirectory(prefix='surface-q88-readback-', dir='/tmp') as temp:
        repo = Path(temp) / 'repo'
        subprocess.run(['git', 'clone', '--quiet', '--no-checkout', str(bundle), str(repo)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        ref = 'refs/heads/codex/md3-tooltip-v0188'
        advertised = subprocess.check_output(['git', 'bundle', 'list-heads', str(bundle), ref],
                                             text=True).strip()
        need(advertised == f'{COMMIT} {ref}', 'Tooltip source bundle branch differs')
        subprocess.run(['git', '-C', str(repo), 'switch', '--quiet', '--detach', COMMIT],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        commit, tree = subprocess.check_output(['git', '-C', str(repo), 'rev-parse', 'HEAD', 'HEAD^{tree}'], text=True).splitlines()
        need((commit, tree) == (COMMIT, TREE), 'source bundle head differs')
        need(subprocess.check_output(['git', '-C', str(repo), 'merge-base', 'HEAD', BASE], text=True).strip() == BASE,
             'q87 base is not in source archive ancestry')
        subprocess.run(['git', '-C', str(repo), 'switch', '--quiet', '--detach', BASE], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'apply', '--check', '--binary', str(patch)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'apply', '--binary', str(patch)], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        subprocess.run(['git', '-C', str(repo), 'add', '-A'], check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        need(subprocess.check_output(['git', '-C', str(repo), 'write-tree'], text=True).strip() == TREE,
             'source bundle plus patch does not reproduce the q88 tree')
        source_files = rows(source / 'source-q88-r1.sha256')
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
          'web.log', 'tooltip-tests.log', 'frame-paint-tests.log', 'source-before.log',
          'source-after.log'} <= {p.name for p in (build / 'logs').glob('*.log')},
         'expected original build and test logs are missing')
    return {'stock_manifest_files': len(stock), 'native_binary_manifest_files': len(native),
            'compiled_binaries_archived': False, 'metal_tests': len(names),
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
    need(sha(run / 'verified-tooltip-motion-stock.json') == BROWSER_RUN_SHA,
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
                        'verify_switch_drag', 'verify_tooltip_motion'):
        sys.modules.pop(module_name, None)
    sys.path.insert(0, str(tools))
    try:
        module = runpy.run_path(str(tools / 'browser.py'))
        window = read(run / 'headless-window-observation.json')
        original_run = Path(pins['browser']['original_run_root'])
        result = module['verify_run'](run, window, original_inputs, original_run)
    finally:
        sys.path.remove(str(tools))
    saved = read(run / 'verified-tooltip-motion-stock.json')
    need(result == saved == pins['browser']['result'] and result['material_steps'] == 399
         and result['checks'] == 33911, 'Browser result differs from the original typed receipt')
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
        module = runpy.run_path(str(tools / 'tooltip_native.py'))
        result = module['verify'](run, NATIVE_CONFIG_SHA, NATIVE_RUN_SHA)
    finally:
        sys.path.remove(str(tools))
    saved = read(native / 'verified-r1.json')
    need(result == saved == pins['native']['result'] and result['screenshots'] == 30
         and result['visible_windows'] == 0 and result['transports'] == ['Page.screenshot', 'CLI', 'MCP'],
         'native result differs from original typed receipt')
    return result


def verify(root, seal):
    root = Path(root).resolve(strict=True)
    verify_outer(root, seal)
    pins = read(root / 'pins.json')
    need(pins['scope'] == 'exact v0.1.88 candidate local runtime verification',
         'draft scope label differs')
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

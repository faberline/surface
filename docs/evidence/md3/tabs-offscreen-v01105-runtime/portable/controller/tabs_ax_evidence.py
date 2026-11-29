#!/usr/bin/env python3
"""Stage and independently verify portable q105 Tabs accessibility evidence."""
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
ROOT = Path(__file__).resolve().parent
Q105 = '2937b0030d191330b88fbbf44952d74244e53193'
Q105_TREE = '4bc1dc327af4b8e3a6e7d124f519ec08586c0b23'
Q105_MANIFEST = '1d4f52a28e1f08dcc373f84d6892af9622beb3ae449eef6b8e9886d978271dfc'
Q105_FILES = 726
Q104 = '851f454964026717000511489b2bc451f2026937'
Q104_TREE = '1d41341c96ec60eb2cbc9f21f5f1e02dc287894b'
Q104_MANIFEST = '7c619048d378c5a54459d7e79475f314c3d34d22ee8ea6698ed54712beb7091b'
Q104_FILES = 725
Q104_PACKAGE_SHA = 'ebf03994ae0cda9d0ceee662b02b38aef245da566d1fb9db08531090c3028560'
Q104_COVERAGE_URL = ('https://github.com/faberline/surface/tree/'
                     'cb139ac7f0d0298a4b3046770354b71778bb495f/'
                     'docs/evidence/md3/checkbox-errors-v01104-coverage')
STOCK_RECEIPT = 'verified-tabs-ax-stock.json'
HEX = re.compile(r'^[0-9a-f]{64}$')
MATERIAL_STEPS = [str(i) for i in range(1, 421) if i != 23]
AX_REPORT = 'browser-material-tab-label-fitting.json'
AX_IMAGES = {
    'wide_picture': 'material-tabs-fitting-wide-light-200.png',
    'compact_picture': 'material-tabs-fitting-compact-dark-rtl-200.png',
}
FOCUSED_TESTS = {
    'clipped_disabled_tab_has_semantics_without_actions_and_other_roles_stay_hidden',
    'opted_in_clipped_tab_focus_and_press_reveal_and_reject_stale_tokens',
    'a_named_list_through_wrappers_resolves_mounted_and_lazy_panels',
    'a_mounted_role_conflict_or_unscoped_link_is_rejected',
    'a_lazy_id_must_be_unique_and_cannot_shadow_any_mounted_node',
    'clipped_tab_retains_the_panel_identity_and_its_explicit_reveal_action',
}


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


def rows(path, require_sorted=True):
    result, names = {}, []
    for line in Path(path).read_text().splitlines():
        stamp, name = line.split('  ', 1)
        rel = PurePosixPath(name)
        need(HEX.fullmatch(stamp) and not rel.is_absolute() and '..' not in rel.parts
             and rel.as_posix() == name and name not in result, f'invalid manifest row: {name}')
        result[name] = stamp
        names.append(name)
    need(result and (not require_sorted or names == sorted(names)), f'empty or unsorted manifest: {path}')
    return result


def check_files(root, expected):
    root = Path(root).resolve(strict=True)
    for name, stamp in expected.items():
        item = root / name
        need(item.is_file() and not item.is_symlink() and item.resolve().is_relative_to(root)
             and sha(item) == stamp, f'file differs: {item}')


def copy(source, target):
    target = Path(target)
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(source, target)


def source_verify(package):
    folder = package / 'source'
    need(sha(folder / 'source.sha256') == Q105_MANIFEST, 'q105 source manifest seal differs')
    need(sha(package / 'base/q104-source.sha256') == Q104_MANIFEST,
         'q104 accepted source manifest seal differs')
    new, base = rows(folder / 'source.sha256'), rows(package / 'base/q104-source.sha256')
    need(len(new) == Q105_FILES and len(base) == Q104_FILES, 'q105 or q104 source count differs')
    with tempfile.TemporaryDirectory(prefix='surface-md3-q105-tabs-readback-', dir=TMP) as temp:
        repo = Path(temp) / 'source'
        subprocess.run(['git', 'clone', '--quiet', '--no-checkout',
                        str(folder / 'source.bundle'), str(repo)], check=True,
                       capture_output=True, text=True)
        need(git(repo, 'rev-parse', Q105) == Q105, 'bundle omits q105 source commit')
        git(repo, 'switch', '--quiet', '--detach', Q105)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q105_TREE, 'q105 source tree differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(new), 'q105 source inventory differs')
        check_files(repo, new)
        git(repo, 'switch', '--quiet', '--detach', Q104)
        need(git(repo, 'rev-parse', 'HEAD^{tree}') == Q104_TREE, 'q104 base tree differs')
        need(set(git(repo, 'ls-files').splitlines()) == set(base), 'q104 base inventory differs')
        check_files(repo, base)
        git(repo, 'apply', '--index', str(folder / 'forward.patch'))
        need(git(repo, 'write-tree') == Q105_TREE, 'q105 forward patch does not recreate tested tree')
        replay_paths = git(repo, 'diff', '--cached', '--name-status', Q104).splitlines()
        exact_paths = git(repo, 'diff', '--name-status', Q104, Q105).splitlines()
        need(replay_paths == exact_paths, 'strict replay path inventory differs')
    need(sha(folder / 'forward.patch') == data(package / 'pins.json')['source']['patch_sha256'],
         'q105 forward patch digest differs')
    return {'q105_files': len(new), 'q104_files': len(base), 'strict_replay': 'passed'}


def q104_reference_verify(package, reference):
    need(reference['source_commit'] == Q104 and reference['source_tree'] == Q104_TREE
         and reference['source_manifest_sha256'] == Q104_MANIFEST
         and reference['source_files'] == Q104_FILES, 'q104 base reference pins differ')
    need(reference['package_sha256'] == Q104_PACKAGE_SHA,
         'q104 package is not the accepted r7 evidence package')
    need(re.fullmatch(r'https://github\.com/faberline/surface/tree/[0-9a-f]{40}/docs/evidence/.+',
                      reference['evidence_url']) is not None,
         'q104 evidence pointer is not an immutable Surface GitHub tree URL')
    need(reference['coverage_url'] == Q104_COVERAGE_URL,
         'q104 coverage evidence pointer differs')
    index = package / 'base/q104-SHA256SUMS'
    need(sha(index) == reference['package_sha256'], 'q104 package index seal differs')
    need(rows(index).get('source/source.sha256') == Q104_MANIFEST,
         'q104 index does not seal the accepted source manifest')
    need(reference['recursive_readback_sha256'] == hashlib.sha256(
        json.dumps(reference['recursive_readback'], sort_keys=True).encode()).hexdigest(),
         'q104 recursive readback digest differs')
    return reference


def build_verify(folder, pins):
    build = folder / 'build'
    source = pins['source']
    need((build / 'BUILD-COMPLETE').read_text().splitlines() ==
         [source['tree'], source['manifest_sha256']], 'build completion marker differs')
    need((build / 'source-before.log').read_bytes() == (build / 'source-after.log').read_bytes(),
         'source changed during build')
    need(sha(build / 'stock.sha256') == pins['build']['stock_sha256']
         and sha(build / 'native/SHA256SUMS') == pins['build']['native_sha256']
         and sha(build / 'gpu.sha256') == pins['build']['gpu_sha256'], 'build manifest digest differs')
    need(sha(build / 'stock.sha256') == data(folder / 'browser/config.json')['build_sha256'],
         'Browser stock manifest pin differs')
    need(sha(build / 'native/SHA256SUMS') == data(folder / 'native/config.json')['binary_sha256'],
         'native Gallery manifest pin differs')
    gpu_rows = rows(build / 'gpu.sha256')
    stock_rows = rows(build / 'stock.sha256')
    native_rows = rows(build / 'native/SHA256SUMS')
    browser_config = data(folder / 'browser/config.json')
    need(stock_rows.get('stock/debug/surface-e2e') == browser_config['runner_sha256'],
         'stock runner hash is missing from its manifest')
    need(set(native_rows) == {'surface-devtools', 'surface-material-gallery'},
         'native build manifest inventory differs')
    check_files(build / 'gpu', gpu_rows)
    check_log = (build / 'check.log').read_text(errors='replace')
    results = re.findall(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',
                         check_log, re.M)
    need(results and all(state == 'ok' and failed == '0' for state, _, failed, _ in results),
         'workspace tests are missing or failed')
    wasm_commands = re.findall(r'^cap cargo check --locked --target wasm32-unknown-unknown ',
                               (build / 'workspace-check.sh').read_text(), re.M)
    wasm_finished = re.findall(r'^\s*Finished `dev` profile',
                               check_log.rsplit('test result:', 1)[-1], re.M)
    need(len(wasm_commands) == len(wasm_finished) == 3, 'three workspace Wasm checks are absent')
    focused = (build / 'tabs-accessibility-tests.log').read_text(errors='replace')
    seen = set(re.findall(r'^test ([\w:]+) \.\.\. ok$', focused, re.M))
    need(seen == FOCUSED_TESTS, 'the exact focused Tabs accessibility tests did not pass')
    for name, count, filtered in (('offscreen.log', 16, 8), ('text-selection.log', 2, 0)):
        log = (build / 'gpu' / name).read_text(errors='replace')
        found = re.findall(r'^test (\S+) \.\.\. ok$', log, re.M)
        need('backend: Metal' in log and len(found) == count
             and f'test result: ok. {count} passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out;' in log,
             f'Metal test receipt differs: {name}')
    return {'workspace_test_binaries': len(results), 'wasm_checks': 3,
            'focused_tests': sorted(seen), 'metal_tests': 18,
            'compiled_binaries_in_portable_archive': False}


def browser_verify(folder, pins, original_run):
    run = folder / 'run'
    tools = folder / 'tools'
    check_files(tools, rows(tools / 'TEMPLATES.sha256', require_sorted=False))
    sys.path.insert(0, str(tools))
    checker = runpy.run_path(str(tools / 'browser.py'))
    need(sha(folder / 'config.json') == pins['browser']['config_sha256'],
         'Browser config seal differs')
    invocation = data(run / 'invocation.json')
    inputs = invocation['inputs']
    need(inputs == data(run / 'inputs-after.json'), 'Browser source/build changed during run')
    need(inputs['config_sha256'] == pins['browser']['config_sha256'], 'Browser report config pin differs')
    need((inputs['source_commit'], inputs['source_tree'], inputs['source_sha256'], inputs['source_files']) ==
         (pins['source']['commit'], pins['source']['tree'], pins['source']['manifest_sha256'], Q105_FILES),
         'Browser source pin differs')
    window = data(run / 'headless-window-observation.json')
    result = checker['verify_run'](run, window, inputs, Path(original_run))
    need(json.loads(json.dumps(result)) == data(run / STOCK_RECEIPT)
         and result['material_steps'] == len(MATERIAL_STEPS) and result['tabs_ax'],
         'original q105 stock Browser receipt or Tabs AX readback differs')
    ax_report = data(run / 'artifacts' / AX_REPORT)
    need(ax_report['steps'] == ['M415', 'M416'] and ax_report['errors'] == [],
         'M415/M416 original report differs')
    for key, name in AX_IMAGES.items():
        expected = ax_report[key]
        image = run / 'artifacts' / expected['file']
        need(image.name == name and image.is_file(), f'original Tabs AX image is missing: {name}')
    return result


def native_verify(folder, pins):
    tools = folder / 'tools'
    check_files(tools, rows(tools / 'TEMPLATES.sha256', require_sorted=False))
    sys.path.insert(0, str(tools))
    module = runpy.run_path(str(tools / 'tab_label_fitting_native.py'))
    config = folder / 'config.json'
    need(sha(config) == pins['native']['config_sha256'], 'native config seal differs')
    result = module['verify'](folder / 'run', config, sha(config),
                              sha(folder / 'run/SHA256SUMS'), archive=True)
    need(result['repeats'] == 2 and result['profiles'] == 2 and result['screenshots'] == 24
         and result['visible_windows'] == 0, 'native repeated captures or window proof differ')
    report = data(folder / 'run/report.json')
    native_config = data(config)
    need((native_config['source_commit'], native_config['source_tree'], native_config['source_files']) ==
         (pins['source']['commit'], pins['source']['tree'], Q105_FILES)
         and native_config['binary_sha256'] == pins['build']['native_sha256'],
         'native config source or binary pin differs')
    need((report['source_commit'], report['source_tree'], report['source_files']) ==
         (pins['source']['commit'], pins['source']['tree'], Q105_FILES),
         'native source receipt differs')
    return result


def verify_package(out, seal):
    out = Path(out).resolve(strict=True)
    index = out / 'SHA256SUMS'
    need(HEX.fullmatch(seal or '') and sha(index) == seal, 'package seal differs')
    expected = rows(index)
    actual = {p.relative_to(out).as_posix() for p in out.rglob('*')
              if p.is_file() and p != index}
    need(actual == set(expected), 'portable package has missing or extra files')
    check_files(out, expected)
    pins = data(out / 'pins.json')
    controller = out / 'controller'
    check_files(controller, rows(controller / 'TEMPLATES.sha256'))
    q104_reference_verify(out, pins['base'])
    source = source_verify(out)
    build = build_verify(out, pins)
    browser = browser_verify(out / 'browser', pins, pins['browser']['original_run'])
    native = native_verify(out / 'native', pins)
    return {'files': len(expected), 'q104_base_reference': pins['base'],
            'source_replay': source, 'build': build, 'browser_steps': browser['material_steps'],
            'browser_checks': browser['checks'], 'tabs_ax': browser['tabs_ax'], 'native': native}


def stage(args):
    task_root = args.task_root.resolve(strict=True)
    out = args.out.resolve()
    need(task_root.is_relative_to(TMP) and out.is_relative_to(TMP) and not out.exists(),
         'task inputs and fresh package output must remain under /tmp')
    src = task_root / 'surface'
    manifest_path = task_root / f'source-q105-{args.revision}.sha256'
    need(sha(manifest_path) == Q105_MANIFEST, 'q105 source manifest differs')
    source_rows = rows(manifest_path)
    commit, tree = git(src, 'rev-parse', 'HEAD', 'HEAD^{tree}').splitlines()
    need((commit, tree, len(source_rows)) == (Q105, Q105_TREE, Q105_FILES), 'q105 source pins differ')
    need(not git(src, '--no-optional-locks', 'status', '--porcelain')
         and git(src, 'rev-parse', f'{Q104}^{{tree}}') == Q104_TREE,
         'q105 source must be clean and contain the exact q104 parent')
    check_files(src, source_rows)
    q104_package = args.q104_package.resolve(strict=True)
    q104_seal = args.q104_package_sha256
    need(q104_seal == Q104_PACKAGE_SHA, 'accepted q104 r7 package seal is required')
    need(sha(q104_package / 'SHA256SUMS') == q104_seal, 'supplied q104 package seal differs')
    q104_pins = data(q104_package / 'pins.json')['source']
    need((q104_pins['commit'], q104_pins['tree'], q104_pins['files']) ==
         (Q104, Q104_TREE, Q104_FILES), 'supplied q104 package pins differ')
    q104_verifier = q104_package / 'checkbox_evidence.py'
    q104_readback = subprocess.run([sys.executable, '-E', '-B', str(q104_verifier), 'verify',
                                    '--out', str(q104_package), '--seal', q104_seal],
                                   check=True, capture_output=True, text=True)
    q104_result = json.loads(q104_readback.stdout)
    need(q104_result, 'q104 recursive evidence readback returned no result')
    q104_manifest = q104_package / 'source/source.sha256'
    need(sha(q104_manifest) == Q104_MANIFEST, 'q104 verified source manifest differs')

    browser_kit = Path((task_root / 'browser-stock-path').read_text().strip()).resolve(strict=True)
    native_kit = Path((task_root / 'native-kit-path').read_text().strip()).resolve(strict=True)
    browser_config = args.browser_config.resolve(strict=True)
    native_config = args.native_config.resolve(strict=True)
    browser_run = args.browser_run.resolve(strict=True)
    native_run = args.native_run.resolve(strict=True)
    sys.path.insert(0, str(browser_kit))
    browser_module = runpy.run_path(str(browser_kit / 'browser.py'))
    browser_inputs = browser_module['inputs'](argparse.Namespace(config=browser_config,
                                                                  config_sha256=args.browser_config_sha256))
    need(browser_inputs['source_commit'] == Q105 and browser_inputs['source_tree'] == Q105_TREE
         and browser_inputs['source_sha256'] == Q105_MANIFEST and browser_inputs['source_files'] == Q105_FILES,
         'Browser config does not bind exact q105 source')
    browser_result = browser_module['verify_run'](
        browser_run, data(browser_run / 'headless-window-observation.json'), browser_inputs)
    need(data(browser_run / STOCK_RECEIPT) == json.loads(json.dumps(browser_result))
         and browser_result['material_steps'] == len(MATERIAL_STEPS) and browser_result['tabs_ax'],
         'full stock Browser report has not passed q105 AX readback')
    sys.path.insert(0, str(native_kit))
    native_module = runpy.run_path(str(native_kit / 'tab_label_fitting_native.py'))
    native_result = native_module['verify'](native_run, native_config, args.native_config_sha256,
                                            sha(native_run / 'SHA256SUMS'))
    need(native_result['repeats'] == 2 and native_result['profiles'] == 2
         and native_result['screenshots'] == 24 and native_result['visible_windows'] == 0,
         'native proof has not passed its two-profile repeated readback')

    build = task_root / f'build-{args.revision}'
    need(sha(native_config) == args.native_config_sha256, 'native config SHA differs')
    need(native_result and native_run.exists(), 'native runtime proof is missing')
    browser_kit_rows = rows(browser_kit / 'TEMPLATES.sha256', require_sorted=False)
    native_kit_rows = rows(native_kit / 'TEMPLATES.sha256', require_sorted=False)
    check_files(browser_kit, browser_kit_rows)
    check_files(native_kit, native_kit_rows)
    build_temp = Path(tempfile.mkdtemp(prefix='surface-md3-q105-build-check-', dir=TMP))
    try:
        (build_temp / 'build').mkdir()
        for name in ('BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256', 'gpu', 'gpu.sha256'):
            item = build / name
            if item.is_dir(): shutil.copytree(item, build_temp / 'build' / item.name)
            else: copy(item, build_temp / 'build' / item.name)
        (build_temp / 'build/native').mkdir()
        copy(build / 'native/SHA256SUMS', build_temp / 'build/native/SHA256SUMS')
        copy(browser_config, build_temp / 'browser/config.json')
        copy(native_config, build_temp / 'native/config.json')
        for name in ('check.log', 'tabs-accessibility-tests.log', 'native-check.log', 'wasm-check.log', 'native.log', 'web.log'):
            copy(build / name, build_temp / 'build' / name)
        copy(src / 'scripts/check.sh', build_temp / 'build/workspace-check.sh')
        stock_cfg = data(browser_config)
        native_cfg = data(native_config)
        build_pins = {
            'source': {'tree': Q105_TREE, 'manifest_sha256': Q105_MANIFEST},
            'build': {'stock_sha256': sha(build / 'stock.sha256'),
                      'native_sha256': sha(build / 'native/SHA256SUMS'),
                      'gpu_sha256': sha(build / 'gpu.sha256')},
        }
        build_result = build_verify(build_temp, build_pins)
    finally:
        shutil.rmtree(build_temp)

    with tempfile.TemporaryDirectory(prefix='surface-md3-q105-package-', dir=TMP) as td:
        stage_root = Path(td) / 'package'
        (stage_root / 'source').mkdir(parents=True)
        git(src, 'bundle', 'create', str(stage_root / 'source/source.bundle'), 'HEAD')
        patch = subprocess.check_output(['git', '-C', str(src), 'diff', '--binary', '--full-index', Q104, Q105])
        (stage_root / 'source/forward.patch').write_bytes(patch)
        copy(manifest_path, stage_root / 'source/source.sha256')
        (stage_root / 'base').mkdir()
        copy(q104_manifest, stage_root / 'base/q104-source.sha256')
        copy(q104_package / 'SHA256SUMS', stage_root / 'base/q104-SHA256SUMS')
        base_ref = {'source_commit': Q104, 'source_tree': Q104_TREE, 'source_files': Q104_FILES,
                    'source_manifest_sha256': Q104_MANIFEST, 'package_sha256': q104_seal,
                    'evidence_url': args.q104_evidence_url,
                    'coverage_url': Q104_COVERAGE_URL,
                    'recursive_verifier_sha256': sha(q104_verifier),
                    'recursive_readback': q104_result,
                    'recursive_readback_sha256': hashlib.sha256(
                        json.dumps(q104_result, sort_keys=True).encode()).hexdigest()}
        (stage_root / 'base/q104-reference.json').write_text(json.dumps(base_ref, indent=2, sort_keys=True) + '\n')
        (stage_root / 'build').mkdir()
        for name in ('BUILD-COMPLETE', 'source-before.log', 'source-after.log', 'stock.sha256'):
            copy(build / name, stage_root / 'build' / name)
        copy(build / 'native/SHA256SUMS', stage_root / 'build/native/SHA256SUMS')
        copy(build / 'gpu.sha256', stage_root / 'build/gpu.sha256')
        shutil.copytree(build / 'gpu', stage_root / 'build/gpu')
        copy(src / 'scripts/check.sh', stage_root / 'build/workspace-check.sh')
        for name in ('check.log', 'tabs-accessibility-tests.log', 'native-check.log', 'wasm-check.log', 'native.log', 'web.log'):
            source_log = build / name
            if source_log.is_file(): copy(source_log, stage_root / 'build' / name)
        (stage_root / 'browser').mkdir()
        copy(browser_config, stage_root / 'browser/config.json')
        (stage_root / 'browser/tools').mkdir(parents=True)
        for name in browser_kit_rows: copy(browser_kit / name, stage_root / 'browser/tools' / name)
        copy(browser_kit / 'TEMPLATES.sha256', stage_root / 'browser/tools/TEMPLATES.sha256')
        (stage_root / 'browser/run').mkdir()
        for name in ('invocation.json', 'inputs-after.json', 'headless-window-observation.json',
                     'runner.log', STOCK_RECEIPT):
            copy(browser_run / name, stage_root / 'browser/run' / name)
        for name in ('artifacts', 'guard-ledger'):
            shutil.copytree(browser_run / name, stage_root / 'browser/run' / name)
        (stage_root / 'native').mkdir()
        copy(native_config, stage_root / 'native/config.json')
        (stage_root / 'native/tools').mkdir(parents=True)
        for name in native_kit_rows: copy(native_kit / name, stage_root / 'native/tools' / name)
        copy(native_kit / 'TEMPLATES.sha256', stage_root / 'native/tools/TEMPLATES.sha256')
        shutil.copytree(native_run, stage_root / 'native/run')
        copy(native_run.parent / f'{native_run.name}.log', stage_root / 'native/original-run.log')
        (stage_root / 'pins.json').write_text(json.dumps({
            'source': {'commit': Q105, 'tree': Q105_TREE, 'files': Q105_FILES,
                       'manifest_sha256': Q105_MANIFEST, 'base_commit': Q104, 'base_tree': Q104_TREE,
                       'base_manifest_sha256': Q104_MANIFEST,
                       'patch_sha256': sha(stage_root / 'source/forward.patch')},
            'base': base_ref,
            'build': {'stock_sha256': sha(build / 'stock.sha256'),
                      'native_sha256': sha(build / 'native/SHA256SUMS'),
                      'gpu_sha256': sha(build / 'gpu.sha256'), 'result': build_result},
            'browser': {'config_sha256': args.browser_config_sha256,
                        'original_run': str(browser_run), 'result': browser_result},
            'native': {'config_sha256': args.native_config_sha256, 'result': native_result},
        }, indent=2, sort_keys=True) + '\n')
        copy(Path(__file__), stage_root / 'tabs_ax_evidence.py')
        (stage_root / 'README.md').write_text((ROOT / 'README.md').read_text())
        (stage_root / 'controller').mkdir()
        copy(ROOT / 'TEMPLATES.sha256', stage_root / 'controller/TEMPLATES.sha256')
        copy(ROOT / 'tabs_ax_evidence.py', stage_root / 'controller/tabs_ax_evidence.py')
        copy(ROOT / 'README.md', stage_root / 'controller/README.md')
        files = sorted((p for p in stage_root.rglob('*') if p.is_file()),
                       key=lambda p: p.relative_to(stage_root).as_posix())
        (stage_root / 'SHA256SUMS').write_text(''.join(
            f'{sha(p)}  {p.relative_to(stage_root).as_posix()}\n' for p in files))
        seal = sha(stage_root / 'SHA256SUMS')
        verify_package(stage_root, seal)
        os.replace(stage_root, out)
    return {'package': str(out), 'seal': seal, 'browser_steps': browser_result['material_steps'],
            'browser_checks': browser_result['checks'], 'tabs_ax': browser_result['tabs_ax'],
            'native': native_result, 'build': build_result}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    s = commands.add_parser('stage')
    for name in ('task-root', 'revision', 'q104-package', 'q104-package-sha256', 'q104-evidence-url',
                 'browser-config', 'browser-config-sha256', 'browser-run', 'native-config',
                 'native-config-sha256', 'native-run', 'out'):
        s.add_argument('--' + name, required=True, type=Path if name not in
                       ('revision', 'q104-package-sha256', 'q104-evidence-url',
                        'browser-config-sha256', 'native-config-sha256') else str)
    v = commands.add_parser('verify')
    v.add_argument('--out', type=Path, required=True)
    v.add_argument('--seal', required=True)
    args = parser.parse_args()
    result = stage(args) if args.command == 'stage' else verify_package(args.out, args.seal)
    print(json.dumps(result, indent=2, ensure_ascii=False))


if __name__ == '__main__':
    main()

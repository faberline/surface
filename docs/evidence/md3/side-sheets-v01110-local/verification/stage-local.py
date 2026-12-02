#!/usr/bin/env python3
"""Verify and stage exact Side Sheets local evidence without launching apps."""
import argparse
import importlib.util
import json
from pathlib import Path, PurePosixPath
import re
import runpy
import sys

ROOT = Path(__file__).resolve().parents[1]
KIT = ROOT / 'side-sheet-audit'
RECEIPTS = ROOT / 'receipts'
shared = runpy.run_path(str(ROOT / 'snackbar-audit/stage-local.py'))
need, sha, read, git = (shared[x] for x in ('need', 'sha', 'read', 'git'))
copy, copy_tree = shared['copy'], shared['copy_tree_files']
write_sums, verify_sums = shared['write_sums'], shared['verify_sums']
verify_named, replay, registry = (shared[x] for x in ('verify_named_manifest', 'replay', 'registry'))
PROFILES = {'wide-light-coplanar-docked-end', 'wide-light-overlay-docked-start',
            'wide-light-overlay-docked-end', 'compact-dark-rtl-detached-modal-200'}
STEPS = 455


def source_rows(source, manifest, pin):
    need(sha(manifest) == pin['manifest_sha256'], 'source manifest digest differs')
    rows = {}
    for line in manifest.read_text().splitlines():
        match = re.fullmatch(r'([0-9a-f]{64})  (.+)', line)
        need(match is not None, 'malformed source manifest')
        digest, name = match.groups()
        relative = PurePosixPath(name)
        path = source.joinpath(*relative.parts)
        need(relative.as_posix() == name and not relative.is_absolute() and '..' not in relative.parts
             and '\\' not in name and name not in rows and path.is_file() and not path.is_symlink()
             and path.resolve().is_relative_to(source) and sha(path) == digest, 'source differs: ' + name)
        rows[name] = digest
    tracked = sorted(filter(None, git(source, 'ls-files', '-z').split('\0')))
    need(len(rows) == 801 and sorted(rows) == tracked, 'source inventory differs')
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ('source', 'pin', 'manifest', 'build', 'browser', 'browser-runner', 'native',
                'direct', 'direct-build', 'gpu', 'out'):
        parser.add_argument('--' + key, type=Path, required=True)
    args = parser.parse_args()
    for key in ('source', 'pin', 'manifest', 'build', 'browser', 'browser_runner', 'native',
                'direct', 'direct_build', 'gpu'):
        setattr(args, key, getattr(args, key).resolve(strict=True))
    out = args.out.resolve()
    need(out.parent == RECEIPTS and out.name.startswith('side-sheets-') and not out.exists(),
         'output must be a fresh side-sheets child of receipts')
    need(args.source.parent == ROOT and args.pin.parent == args.manifest.parent == RECEIPTS,
         'source and preparation must be in durable workspace')
    pin = read(args.pin)
    ident = tuple(pin[k] for k in ('candidate', 'tree', 'parent', 'manifest_sha256'))
    need(all(re.fullmatch('[0-9a-f]{40}', x) for x in ident[:3])
         and re.fullmatch('[0-9a-f]{64}', ident[3]) and pin.get('source_files') == 801
         and pin.get('material_steps') == STEPS and pin.get('runtime') == 'NOT_RUN'
         and re.fullmatch(r'0\.1\.[0-9]+', pin.get('version', '')),
         'invalid candidate preparation')
    slug = pin['version'].replace('.', '')
    need(args.source == ROOT / f'side-sheets-v{slug}-actual'
         and pin.get('branch') == f'codex/side-sheets-v{slug}'
         and git(args.source, 'branch', '--show-current') == pin['branch']
         and git(args.source, 'rev-parse', 'HEAD', 'HEAD^{tree}', 'HEAD^').splitlines() == list(ident[:3])
         and not git(args.source, 'status', '--porcelain', '--untracked-files=all'), 'candidate checkout differs')
    build_module = runpy.run_path(str(KIT / 'build-exact.py'))
    need(set(pin.get('changed_paths', [])) == build_module['CHANGED_PATHS']
         and set(git(args.source, 'diff', '--name-only', ident[2], ident[0]).splitlines()) == build_module['CHANGED_PATHS'],
         'candidate changed paths differ')
    source_rows(args.source, args.manifest, pin)
    steps = registry((args.source / 'e2e/src/material.rs').read_text())
    inherited = registry(git(args.source, 'show', ident[2] + ':e2e/src/material.rs'))
    need(len(steps) == len(set(steps)) == STEPS and steps == inherited and steps[-2:] == ['M460', 'M461'],
         'inherited Material suite differs')

    prep = runpy.run_path(str(KIT / 'prepare-actual.py'))
    need(pin.get('private_design') == 'verified' and sha(prep['STITCH_RECEIPT']) == pin.get('private_design_receipt_sha256'), 'private design pin differs')
    prep['validate_stitch'](prep['STITCH_RECEIPT'], prep['STITCH_HTML'], prep['STITCH_SCREENSHOT'])
    private = shared['private_values'](read(prep['STITCH_RECEIPT']))
    private.update((sha(args.pin).encode(), pin['private_design_receipt_sha256'].encode()))
    private.update(v.encode() for v in prep['STITCH'].values() if isinstance(v, str) and len(v) >= 8)

    for folder, mode in ((args.build, 'stock'), (args.direct_build, 'motion')):
        build = read(folder / 'build.json')
        need(build.get('status') == 'PASS' and build.get('mode') == mode
             and tuple(build.get(k) for k in ('candidate', 'tree', 'parent', 'manifest_sha256')) == ident
             and all(build.get(k) == pin[k] for k in ('version', 'branch', 'source_files', 'material_steps')),
             mode + ' build identity differs')
        verify_named(folder, 'build-receipt.sha256')
        need((folder / 'source-before.sha256').read_bytes() == args.manifest.read_bytes()
             == (folder / 'source-after.sha256').read_bytes(), mode + ' build source differs')
    need((args.build / 'build-pins/BUILD-COMPLETE').read_text().splitlines() == [ident[1], ident[3]], 'stock build seal differs')
    log = (args.build / 'check.log').read_text(errors='replace')
    tests = re.findall(r'test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored', log)
    need(tests and 'provenance:' in log and all(s == 'ok' and f == '0' for s, _, f, _ in tests), 'stock checks differ')

    generator = runpy.run_path(str(KIT / 'prepare-exact-browser.py'))
    template = generator['verify_template']()
    runtime, driver = generator['generate'](pin, template)
    runner = read(args.browser_runner / 'pins.json')
    need(runner.get('mode') == 'side-sheets-exact'
         and tuple(runner.get(k) for k in ('candidate', 'tree', 'parent', 'source_manifest_sha256')) == ident
         and runner.get('source_files') == 801 and runner.get('material_steps') == steps
         and runner.get('template_pins_sha256') == generator['TEMPLATE_PIN_SHA256']
         and set(runner.get('files', {})) == generator['TEMPLATE_FILES']
         and all(sha(args.browser_runner / name) == value for name, value in runner['files'].items())
         and (args.browser_runner / 'runtime_common.py').read_text() == runtime
         and (args.browser_runner / 'run_browser.py').read_text() == driver
         and sha(args.browser_runner / 'observer.py') == sha(generator['TEMPLATE'] / 'observer.py')
         and sha(args.browser_runner / 'source.sha256') == ident[3], 'Browser runner differs')
    observation = read(args.browser / 'headless-window-observation.json')
    bi = observation.get('inputs', {})
    need(tuple(bi.get(k) for k in ('source_commit', 'source_tree', 'source_parent', 'source_manifest_sha256')) == ident
         and bi.get('source_files') == 801 and read(args.browser / 'inputs-after.json') == bi
         and all(bi.get(key) == sha(args.build / 'build-pins' / name) for key, name in (
             ('build_complete_sha256', 'BUILD-COMPLETE'), ('native_manifest_sha256', 'native.sha256'),
             ('stock_manifest_sha256', 'stock.sha256'))), 'Browser source/build identity differs')
    need(observation.get('status') == 'PASS' and observation.get('case_pass') is True
         and observation.get('actual_steps') == steps and observation.get('actual_step_count') == STEPS
         and observation.get('checks', 0) > 0 and observation.get('window_samples', 0) > 0
         and observation.get('chrome_primary_samples', 0) > 0 and not observation.get('problems')
         and not observation.get('visible_owned_windows') and not observation.get('remaining_observed_processes')
         and len(observation.get('guard_events', [])) == 1 and observation['guard_events'][0].get('allowed'),
         'Browser suite or window guard differs')
    browser_reader = replay(KIT / 'verify-touch-browser.py', args.browser / 'artifacts')
    need(set(browser_reader['files']) == set(generator['SIDE_ARTIFACTS']), 'touch reader artifact set differs')

    native = read(args.native / 'report.json')
    verify_sums(args.native)
    np = native.get('pins', {})
    need(tuple(np.get(k) for k in ('commit', 'tree', 'parent', 'source_manifest_sha256')) == ident
         and np.get('source_files') == 801, 'Native source differs')
    binary_pins = dict(line.split() for line in (args.build / 'build-pins/native.sha256').read_text().splitlines())
    need(binary_pins.get(np.get('gallery_sha256')) == 'surface-material-gallery'
         and binary_pins.get(np.get('cli_sha256')) == 'surface-devtools', 'Native stock binary differs')
    cases = native.get('cases', [])
    need(len(cases) == 4 and {c.get('profile') for c in cases} == PROFILES, 'Native profiles differ')
    parity = 0
    for case in cases:
        need(case.get('process_exited') is True and case.get('window_samples')
             and all(type(x) in (int, float) and x == 0 for x in case['window_samples'])
             and not case.get('window_errors'), 'Native process or window differs')
        compact = case['profile'] == 'compact-dark-rtl-detached-modal-200'
        if compact:
            need(case.get('escape_focus') == 'sheet-demo-open'
                 and set(case.get('captures', {})) == {'open_clipped', 'last_focused', 'escape_closed'}
                 and case['captures']['last_focused'].get('focus') == 'sheet-demo-last'
                 and case['captures']['escape_closed'].get('focus') == 'sheet-demo-open', 'Native compact focus differs')
            captures = list(case['captures'].values())
        else:
            captures = [case['capture']]
            need(case['capture'].get('focus') == 'sheet-demo-open', 'Native wide focus differs')
        for capture in captures:
            shot = capture['screenshot']
            transports = shot.get('transport_pngs', {})
            need(set(transports) == {'Page.screenshot', 'CLI', 'MCP'}
                 and all(item.get('sha256') == shot['sha256']
                         and sha(args.native / case['profile'] / item['name']) == item['sha256']
                         for item in transports.values()), 'Native screenshot parity differs')
            parity += 1
    need(parity == 6, 'Native screenshot set count differs')

    motion = read(args.direct_build / 'build.json')
    need(sha(args.direct_build / 'src/main.rs') == motion['motion_fixture_sha256'] == sha(KIT / 'direct-motion.rs')
         and (args.direct_build / 'seed.Cargo.lock').read_bytes() == (args.source / 'Cargo.lock').read_bytes(),
         'motion fixture/source lock differs')
    binary = Path(motion['motion_binary']).resolve(strict=True)
    binary_sha = motion['motion_binary_sha256']
    need(binary.is_relative_to(Path('/tmp/cargo-target').resolve()) and sha(binary) == binary_sha
         and (args.direct_build / 'binary.sha256').read_text().split()[0] == binary_sha, 'motion binary differs')
    guard_path = args.direct.with_name(args.direct.name + '-guard.json')
    guard = read(guard_path)
    need(guard.get('binary_sha256') == guard.get('binary_sha256_after') == binary_sha
         and guard.get('status') == 0 and guard.get('owned_samples', 0) > 0
         and guard.get('samples')
         and all(type(sample) is list and not sample for sample in guard['samples'])
         and guard.get('observer_sha256') == runner['files']['observer.py']
         and not guard.get('errors') and not guard.get('visible_owned_windows')
         and not guard.get('remaining_observed_processes'), 'motion guard differs')
    direct_reader = replay(KIT / 'verify-direct-motion.py', '--out', args.direct,
                           '--guard', guard_path, '--binary-sha256', binary_sha)
    motion_report = read(args.direct / 'report.json')
    need(len(motion_report.get('frames', [])) == 20 and 'backend: Metal' in motion_report.get('adapter', ''), 'motion frames/adapter differ')
    gpu_spec = importlib.util.spec_from_file_location('gpu_stage', ROOT / 'bottom-sheet-audit/stage-local.py')
    gpu_helper = importlib.util.module_from_spec(gpu_spec)
    gpu_spec.loader.exec_module(gpu_helper)
    gpu = gpu_helper.verify_gpu(args.gpu, pin, args.pin, ident, args.source)

    out.mkdir(mode=0o700)
    browser_names = {p.name for p in (args.browser / 'artifacts').iterdir()
                     if p.is_file() and not p.is_symlink()
                     and (p.name == 'browser-material-side-sheet.json'
                          or (p.name.startswith('material-side-sheet-') and p.suffix == '.png'))}
    need(set(generator['SIDE_ARTIFACTS']).issubset(browser_names)
         and len(browser_names) == 19, 'full Side Sheets browser artifact inventory differs')
    for name in sorted(browser_names):
        copy(args.browser / 'artifacts' / name, out / 'browser/artifacts' / name)
    for name in ('runner.log', 'headless-window-observation.json', 'inputs-after.json'):
        copy(args.browser / name, out / 'browser' / name)
    (out / 'browser/independent.json').write_text(json.dumps(browser_reader, indent=2) + '\n')
    for name in ('observer.py', 'run_browser.py', 'runtime_common.py', 'source.sha256'):
        copy(args.browser_runner / name, out / 'verification/browser-runner' / name)
    public_runner = {k: runner[k] for k in ('mode', 'candidate', 'tree', 'parent', 'source_manifest_sha256', 'source_files', 'material_steps', 'files')}
    (out / 'verification/browser-runner/pins-public.json').write_text(json.dumps(public_runner, indent=2) + '\n')
    copy_tree(args.native, out / 'native', exclude={'SHA256SUMS'})
    copy(args.native / 'SHA256SUMS', out / 'native/original-SHA256SUMS')
    copy_tree(args.direct, out / 'direct-motion', exclude={'SHA256SUMS'})
    if (args.direct / 'SHA256SUMS').is_file():
        copy(args.direct / 'SHA256SUMS', out / 'direct-motion/original-SHA256SUMS')
    copy(guard_path, out / 'direct-motion/guard.json')
    copy(args.direct.with_name(args.direct.name + '-guard.log'), out / 'direct-motion/guard.log')
    (out / 'direct-motion/independent.json').write_text(json.dumps(direct_reader, indent=2) + '\n')
    copy_tree(args.direct_build, out / 'direct-motion/build')
    copy_tree(args.build, out / 'build')
    copy(args.manifest, out / 'build/source.sha256')
    copy_tree(args.gpu, out / 'gpu', exclude={'source-pin.json', 'SHA256SUMS'})
    copy(args.gpu / 'SHA256SUMS', out / 'gpu/original-SHA256SUMS')
    gpu_obs = read(args.gpu / 'observation.json')
    (out / 'gpu/source-pin-public.json').write_text(json.dumps({k: gpu_obs[k] for k in ('source_commit', 'source_tree', 'source_parent', 'source_manifest_sha256', 'source_files', 'executed_passed', 'window_samples', 'adapters')}, indent=2) + '\n')
    for name in ('build-exact-stock.py', 'build-exact.py', 'run-native.py', 'verify-touch-browser.py', 'guard-direct.py', 'verify-direct-motion.py', 'direct-motion.rs', 'stage-local.py'):
        copy(KIT / name, out / 'verification' / name)
    copy(ROOT / 'trace-tools/run-surface-gpu.py', out / 'verification/gpu/run-surface-gpu.py')
    public = {k: pin[k] for k in ('candidate', 'tree', 'parent', 'manifest_sha256', 'source_files', 'material_steps', 'version')}
    (out / 'build/preparation.json').write_text(json.dumps(public, indent=2) + '\n')
    receipt = {'scope': 'side-sheets', 'status': 'PASS', 'source': public,
               'rust': {'passed': sum(int(p) for _, p, _, _ in tests), 'ignored': sum(int(i) for _, _, _, i in tests)},
               'browser': {'material_steps': STEPS, 'checks': observation['checks'], 'touch_reader': 'PASS'},
               'native': {'profiles': sorted(PROFILES), 'screenshot_sets': parity, 'transport_pngs': parity * 3, 'transport_parity': True},
               'direct_metal': {'frames': 20, 'adapter': motion_report['adapter'], 'reader': 'PASS'}, 'gpu': gpu,
               'limits': ['Chrome touch is emulated; physical touch hardware did not run.', 'Headless runs do not establish spoken screen-reader behavior.']}
    (out / 'receipts.json').write_text(json.dumps(receipt, indent=2, ensure_ascii=False) + '\n')
    for folder in ('browser', 'native', 'direct-motion', 'gpu', 'build', 'verification/browser-runner', 'verification/gpu'):
        write_sums(out / folder)
    for item in (p for p in out.rglob('*') if p.is_file() and not p.is_symlink()):
        need(not any(value in item.relative_to(out).as_posix().encode() or value in item.read_bytes() for value in private),
             'private data found in archive: ' + item.relative_to(out).as_posix())
    write_sums(out)
    seal = verify_sums(out)
    print(json.dumps({'status': 'PASS', 'scope': 'side-sheets', 'archive_sha256': seal, 'out': str(out)}))


if __name__ == '__main__':
    main()

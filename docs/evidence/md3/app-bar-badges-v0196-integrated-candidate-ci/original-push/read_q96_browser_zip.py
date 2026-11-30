#!/usr/bin/env python3
"""Read a saved q96 hosted Browser log and original GitHub artifact ZIP offline."""
import argparse
import hashlib
import json
import re
import stat
import tempfile
from pathlib import Path, PurePosixPath
from zipfile import ZipFile, BadZipFile

from evidence_common import data, digest, require
from verify_badge_label import REPORT, PHASES, verify_badge_label
from verify_tab_system_colors import verify_tab_system_colors
from verify_hero_carousel import verify_hero_carousel, REPORT as HERO_REPORT
from verify_icon_only_tabs import verify_icon_only_tabs, REPORT as ICON_REPORT, PNG_FILES as ICON_PNG_FILES
from verify_app_bar_badges import verify_app_bar_badges, REPORT as APP_BAR_REPORT

SUITES = ('smoke', 'ime', 'material', 'bridge-native', 'bridge-native-compact',
          'bridge-web', 'devtools-native', 'devtools-headless')
MATERIAL = [str(i) for i in range(1, 417) if i != 23]
IME = list(range(1, 21))
BASE_REPORT = 'browser-material.json'
PINS_FIELDS = {
    'pr_number', 'branch', 'event', 'run_id', 'run_attempt', 'build_job_id', 'browser_job_id',
    'head', 'base', 'push_parent', 'original_head', 'checkout', 'checkout_tree', 'source_tree',
    'source_files', 'source_manifest_sha256',
}
REQUIRED_MEMBERS = {BASE_REPORT, REPORT} | {
    f'material-badge-short-label-{suffix}.png' for suffix, _, _ in PHASES.values()
}
REQUIRED_MEMBERS |= {'browser-material-tab-system-colors.json', 'material-tabs-system-colors-wide-light.png', 'material-tabs-system-colors-scrollable-light.png', 'material-tabs-system-colors-compact-dark-rtl-200.png'}
REQUIRED_MEMBERS |= {HERO_REPORT} | {f'material-carousel-hero-{label}-{state}.png' for label in ('light-ltr', 'compact-dark-rtl') for state in ('unfocused', 'focused')}
REQUIRED_MEMBERS |= {ICON_REPORT, *ICON_PNG_FILES}
REQUIRED_MEMBERS |= {APP_BAR_REPORT, *(f'material-app-bar-badges-{profile}-{state}.png' for profile in ('light', 'dark-rtl-200') for state in ('pending', 'dot', 'cleared'))}
MAX_SELECTED_MEMBER = 8 * 1024 * 1024


def check_pins(path):
    pins = data(path)
    require(set(pins) == PINS_FIELDS, 'q96 CI pin config fields differ from the hosted shape')
    require(type(pins['pr_number']) is int and pins['pr_number'] > 0
            and re.fullmatch(r'[A-Za-z0-9._/-]+', pins['branch'] or '')
            and pins['event'] in ('push', 'pull_request') and type(pins['run_attempt']) is int
            and pins['run_attempt'] == 1, 'invalid PR, branch, event, or attempt pin')
    for key in ('head', 'base', 'push_parent', 'checkout', 'checkout_tree', 'source_tree'):
        require(re.fullmatch(r'[0-9a-f]{40}', pins[key] or '') is not None, f'invalid {key} SHA')
    require(pins['base'] == pins['push_parent'] == '596c1c4a691442bcf68aa878a2ed8cf8b4bd460f' and pins['original_head'] == '0ce054cce43a25372fe8e074d03cd6263ae9c289' and pins['source_tree'] == pins['checkout_tree'] == 'f76553f5235ea3a4c035844d5752e1060ee95f52',
            'integrated q96 base or checkout tree differs')
    candidate = 'd2227a786c471c9e20680fa98f543eac796e3d71'
    require((pins['branch'] == 'codex/md3-app-bar-badges-v0196' and pins['head'] == candidate)
            or (pins['branch'] == 'main' and pins['event'] == 'push' and pins['head'] == pins['checkout']),
            'q96 exact candidate or main checkout differs')
    require(type(pins['source_files']) is int and pins['source_files'] > 0
            and re.fullmatch(r'[0-9a-f]{64}', pins['source_manifest_sha256'] or '') is not None,
            'invalid q96 source inventory pin')
    require(all(type(pins[name]) is int and pins[name] > 0
                for name in ('run_id', 'build_job_id', 'browser_job_id')),
            'invalid q96 hosted run or job ID')
    if pins['event'] == 'push':
        require(pins['checkout'] == pins['head'], 'push checkout differs from candidate head')
    return pins


def read_browser_log(path, pins):
    log = Path(path).read_text(encoding='utf-8', errors='replace')
    checkouts = re.findall(r'git log -1 --format=%H\r?\n\S+ ([0-9a-f]{40})', log)
    require(checkouts == [pins['checkout']], 'Browser log checkout does not match the bound CI config')

    starts = re.findall(r'^.*?Z case ([\w-]+) \.\.\.\s*$', log, re.M)
    passed = re.findall(r'^.*?Z case ([\w-]+) \.\.\. ok \((\d+) steps, (\d+) checks,', log, re.M)
    require(starts == [row[0] for row in passed] == list(SUITES), 'hosted E2E suite order or pass set differs')
    cases = {name: (int(steps), int(checks)) for name, steps, checks in passed}
    require(cases['material'][0] == 415, 'expected 415 Material steps')
    steps = [int(value) for value in re.findall(r'\[M(\d+)\]', log)]
    require(steps == [int(value) for value in MATERIAL], 'Material M steps are missing, repeated, or out of order')
    ime = [int(value) for value in re.findall(r'\[I(\d+)\]', log)]
    require(ime == IME, 'IME case sequence differs')
    total = sum(checks for _, checks in cases.values())
    results = re.findall(r'e2e result: (\d+) passed; (\d+) failed; (\d+) checks', log)
    require(results == [('8', '0', str(total))], 'hosted E2E summary differs from suite totals')
    require('xvfb-run -a' in log and '--use-webgpu-adapter=swiftshader' in log,
            'hosted browser adapter or display invocation differs')
    browsers = set(re.findall(r'\bbrowser: (Chrome/[0-9]+(?:\.[0-9]+){3})\b', log))
    require(len(browsers) == 1, 'Chrome identity is missing or inconsistent')
    return {'checkout': checkouts[0], 'suites': cases, 'material_steps': len(MATERIAL),
            'ime_cases': len(IME), 'checks': total, 'browser': next(iter(browsers))}


def selected_members(bundle):
    selected = {}
    for info in bundle.infolist():
        rel = PurePosixPath(info.filename)
        mode = (info.external_attr >> 16) & 0o170000
        require(not rel.is_absolute() and '..' not in rel.parts and '\\' not in info.filename,
                'ZIP contains an unsafe path')
        require(mode != stat.S_IFLNK, 'ZIP contains a symbolic link')
        if info.is_dir() or rel.name not in REQUIRED_MEMBERS:
            continue
        require(rel.name not in selected, f'duplicate selected artifact member: {rel.name}')
        require(info.file_size <= MAX_SELECTED_MEMBER, f'selected member too large: {rel.name}')
        selected[rel.name] = info
    require(set(selected) == REQUIRED_MEMBERS, 'original q95/q96 report or PNG is missing from the ZIP')
    return selected


def read_artifact(zip_path, browser_log, config_path, artifact_digest, artifact_size):
    archive = Path(zip_path).resolve(strict=True)
    pins = check_pins(config_path)
    require(re.fullmatch(r'sha256:[0-9a-f]{64}', artifact_digest or '') is not None,
            'artifact digest must use GitHub sha256:<hex> format')
    require(type(artifact_size) is int and artifact_size > 0, 'artifact size must be positive')
    actual_digest = digest(archive)
    require(actual_digest == artifact_digest.removeprefix('sha256:')
            and archive.stat().st_size == artifact_size,
            'downloaded ZIP digest or size differs from the original GitHub artifact metadata')
    log = read_browser_log(browser_log, pins)
    try:
        with ZipFile(archive) as bundle:
            members = selected_members(bundle)
            with tempfile.TemporaryDirectory(prefix='surface-q96-browser-originals-', dir='/tmp') as temp:
                root = Path(temp)
                for name, member in members.items():
                    target = root / name
                    target.write_bytes(bundle.read(member))
                base = data(root / BASE_REPORT)
                require(base.get('errors') == [] and re.fullmatch(r'Chrome/[0-9]+(?:\.[0-9]+){3}', base.get('browser', '')),
                        'base Material report has browser errors or invalid identity')
                require(base['browser'] == log['browser'], 'artifact Browser differs from the hosted E2E log')
                badge = verify_badge_label(root, base['browser'])
                forced = data(root / 'browser-material-tab-system-colors.json')
                require(forced.get('compact_errors') == [], 'compact Browser error receipt missing or nonempty')
                tabs = verify_tab_system_colors(root, base['browser'])
                hero = verify_hero_carousel(root, base['browser'])
                icons = verify_icon_only_tabs(root, base['browser'])
                app_bar = verify_app_bar_badges(root, base['browser'])
                return {
                    'scope': 'Offline original ZIP digest/size, hosted log ordering, inherited q95 feature reports, q96 App bar report, and original PNG probes.',
                    'source_pins': pins,
                    'artifact': {'sha256': actual_digest, 'size_in_bytes': artifact_size,
                                 'selected_members': sorted(REQUIRED_MEMBERS)},
                    'log': log,
                    'browser_material': {'browser': base['browser'], 'errors': base['errors']},
                    'badge_short_label': badge,
                    'tab_system_colors': tabs,
                    'hero_carousel': hero,
                    'icon_only_tabs': icons,
                    'app_bar_badges': app_bar,
                }
    except BadZipFile as error:
        raise ValueError('original artifact is not a valid ZIP') from error


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--artifact-zip', type=Path, required=True)
    parser.add_argument('--artifact-sha256', required=True,
                        help='GitHub artifact metadata digest, sha256:<64 lowercase hex>')
    parser.add_argument('--artifact-size', type=int, required=True,
                        help='GitHub artifact metadata size in bytes')
    parser.add_argument('--browser-log', type=Path, required=True)
    parser.add_argument('--config', type=Path, required=True,
                        help='first-attempt config using the q96 hosted pin field names')
    args = parser.parse_args()
    print(json.dumps(read_artifact(args.artifact_zip, args.browser_log, args.config,
                                   args.artifact_sha256, args.artifact_size),
                     indent=2, ensure_ascii=False))

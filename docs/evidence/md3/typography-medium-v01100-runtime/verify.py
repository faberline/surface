#!/usr/bin/env python3
"""Check the q100 packet seal, exact source identity and saved raster receipts."""
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

COMMIT = '7376bcf2ba3ca8b95f2697d1e156de41191dadc8'
TREE = '05cf479c301c2943817bfb1125cdd1f21af7d478'
PARENT = '39149874144ba4a739e14a611232ce99156addde'
SOURCE_SHA = '0b6ce1ecc8058709e5104c176797406266c5cb9e63d299010ff6c7d03b6a92d6'
STOCK_SHA = 'ec983629022e85071039dee2899690f8d0281a99a651e1de1aa2c110ce2cee73'
BROWSER_CONFIG_SHA = '594ec09aeb115d9a0cb7e5ced09e382e23243d80813b2002e473f4f1332e4643'
NATIVE_CONFIG_SHA = '10c00556a79b4cca2f418a0f37dfb4757f58718bf79283ae6cdb73e21c142926'

def need(ok, msg):
    if not ok:
        raise ValueError(msg)

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def load(path):
    return json.loads(Path(path).read_text())

def inventory(root):
    rows = []
    for path in sorted(root.rglob('*')):
        need(not path.is_symlink(), 'symlink forbidden')
        if path.is_file() and path != root / 'SHA256SUMS':
            rows.append(f'{digest(path)}  {path.relative_to(root).as_posix()}')
    return rows

def verify(root, seal):
    root = Path(root).resolve(strict=True)
    need(re.fullmatch('[0-9a-f]{64}', seal or '') and digest(root / 'SHA256SUMS') == seal,
         'packet seal differs')
    need((root / 'SHA256SUMS').read_text().splitlines() == inventory(root),
         'packet inventory differs')
    pins = load(root / 'pins.json')
    need(pins['commit'] == COMMIT and pins['tree'] == TREE and pins['parent'] == PARENT
         and pins['source_files'] == 737 and pins['source_sha256'] == SOURCE_SHA
         and pins['stock_sha256'] == STOCK_SHA
         and pins['browser_config_sha256'] == BROWSER_CONFIG_SHA
         and pins['native_config_sha256'] == NATIVE_CONFIG_SHA,
         'source, stock, or config pins differ')
    raw = (root / 'source.commit').read_bytes()
    need(hashlib.sha1(b'commit ' + str(len(raw)).encode() + b'\0' + raw).hexdigest() == COMMIT,
         'Git commit object differs')
    header = raw.split(b'\n\n', 1)[0].splitlines()
    need([x for x in header if x.startswith(b'tree ')] == [b'tree ' + TREE.encode()]
         and [x for x in header if x.startswith(b'parent ')] == [b'parent ' + PARENT.encode()],
         'commit tree or parent differs')
    need(digest(root / 'source.sha256') == SOURCE_SHA
         and len((root / 'source.sha256').read_text().splitlines()) == 737,
         'source manifest differs')
    need(digest(root / 'build/stock.sha256') == STOCK_SHA,
         'stock manifest differs')
    need((root / 'build/BUILD-COMPLETE').read_text().splitlines() == [TREE, SOURCE_SHA]
         and digest(root / 'build/BUILD-COMPLETE') == pins['build_complete_sha256'],
         'stock completion marker differs')
    need(digest(root / 'build/native-SHA256SUMS') == pins['native_manifest_sha256'],
         'native build manifest differs')
    need(digest(root / 'receipts/browser-verified-original.json') == pins['browser_receipt_sha256'],
         'original Browser receipt differs')
    receipt = load(root / 'receipts/browser-verified-original.json')
    need(receipt['material_steps'] == 420 and receipt['checks'] >= 420
         and receipt['headless_and_window_checks'] == 'passed'
         and receipt['pins']['source_commit'] == COMMIT
         and receipt['pins']['source_tree'] == TREE,
         'Browser receipt differs')
    need(digest(root / 'logs/browser-runner.log') == pins['browser_runner_sha256'],
         'original Browser runner log differs')
    summary = load(root / 'receipts/browser-summary.json')
    need(summary == {'status': 'PASS', 'material_steps': 420,
                     'checks': receipt['checks'], 'browser': receipt['browser'],
                     'headless_and_window_checks': 'passed',
                     'chrome_samples': receipt['chrome_samples'],
                     'source_commit': COMMIT, 'source_tree': TREE},
         'Browser summary differs')
    need(digest(root / 'native/evidence/report.json') == pins['native_report_sha256'],
         'original Native report differs')
    sys.path.insert(0, str(root / 'reader'))
    from verify_typography import verify_typography
    from verify_tab_divider import verify_tab_divider
    identity = receipt['browser']
    need(verify_typography(root / 'browser', identity)
         == load(root / 'receipts/browser-typography-pixel-readback.json'),
         'Browser three-weight pixel readback differs')
    need(verify_tab_divider(root / 'browser', identity)
         == load(root / 'receipts/browser-divider-pixel-readback.json'),
         'Browser M421 pixel readback differs')
    native_dir = root / 'native/evidence'
    native_manifest = native_dir / 'SHA256SUMS'
    native_seal = pins['native_evidence_sha256']
    need(digest(native_manifest) == native_seal, 'original Native evidence seal differs')
    config = native_dir / 'config.json'
    runner = root / 'reproduction/native-reader/replay-native.sh'
    result = subprocess.run(['sh', str(runner), 'verify-archive', str(config),
                             str(native_dir), native_seal], capture_output=True, text=True)
    need(result.returncode == 0, 'offline Native archive verification failed: ' + result.stderr[-2000:])
    nr = load(native_dir / 'report.json')
    need(nr['source_commit'] == COMMIT and nr['source_tree'] == TREE
         and nr['source_files'] == 737 and set(nr['runs']) == {'1', '2'},
         'Native report source/repeat pins differ')
    return {'status': 'PASS', 'sha256sums_sha256': seal,
            'browser_steps': receipt['material_steps'], 'native_repeats': 2,
            'native_profiles_per_repeat': 2}

if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('usage: verify.py PACKET SHA256SUMS_DIGEST')
    print(json.dumps(verify(Path(sys.argv[1]), sys.argv[2]), sort_keys=True))

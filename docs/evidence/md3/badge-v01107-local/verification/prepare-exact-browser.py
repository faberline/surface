#!/usr/bin/env python3
"""Generate a guarded full-suite Browser runner for a pinned Badge candidate."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
TEMPLATE = ROOT / 'bottom-sheet-audit/browser/runner-desktop-actual-01'
TEMPLATE_PIN_SHA = 'ffbacbd66ef64140144927a0c121c5f3cf7f61c84cc8a810632c110454c578e5'
FILES = {'observer.py', 'run_browser.py', 'runtime_common.py', 'source.sha256'}

def need(ok, msg):
    if not ok:
        raise ValueError(msg)

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def git(source, *args):
    return subprocess.check_output(['git', '--no-optional-locks', '-C', str(source), *args], text=True, stderr=subprocess.PIPE).strip()

def registry(text):
    block = text.split('pub const STEPS: &[&str] = &[', 1)[1].split('];', 1)[0]
    return re.findall(r'"(M[0-9]+)"', block)

def once(text, old, new, label):
    need(text.count(old) == 1, 'template mismatch: '+label)
    return text.replace(old, new, 1)

def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ('receipt', 'source', 'manifest', 'out'):
        p.add_argument('--'+name, type=Path, required=True)
    p.add_argument('--receipt-sha256', required=True)
    a = p.parse_args()
    receipt = a.receipt.resolve(strict=True); source = a.source.resolve(strict=True)
    manifest = a.manifest.resolve(strict=True); out = a.out.resolve()
    need(receipt.is_relative_to(ROOT/'receipts') and manifest.is_relative_to(ROOT/'receipts'), 'private receipt and manifest must be in durable receipts')
    need(source.parent == ROOT and re.fullmatch(r'badge-v[0-9]+-actual', source.name), 'not an isolated Badge actual source')
    need(out.parent == HERE and out.name.startswith('runner-exact-') and not out.exists(), 'output must be a fresh runner-exact-* child')
    need(re.fullmatch('[0-9a-f]{64}', a.receipt_sha256) and sha(receipt) == a.receipt_sha256, 'receipt hash differs')
    pin = json.loads(receipt.read_text())
    for key in ('candidate', 'tree', 'parent'):
        need(re.fullmatch('[0-9a-f]{40}', pin.get(key, '')), 'bad source pin: '+key)
    need(pin.get('runtime') == 'NOT_RUN' and pin.get('predecessor_commit') == pin['parent']
         and pin.get('changed_paths') == ['Cargo.lock', 'Cargo.toml'], 'not a version-only Badge receipt')
    need(type(pin.get('source_files')) is int and pin['source_files'] > 0 and type(pin.get('material_steps')) is int and pin['material_steps'] > 0, 'invalid receipt counts')
    need(re.fullmatch('[0-9a-f]{64}', pin.get('manifest_sha256', '')) and sha(manifest) == pin['manifest_sha256'], 'manifest hash differs')
    need(git(source, 'rev-parse', 'HEAD', 'HEAD^{tree}', 'HEAD^').splitlines() == [pin['candidate'], pin['tree'], pin['parent']], 'checkout identity differs')
    need(git(source, 'branch', '--show-current') == pin['branch'] and not git(source, 'status', '--porcelain', '--untracked-files=all'), 'branch or cleanliness differs')
    need(git(source, 'diff', '--name-only', pin['parent'], pin['candidate']).splitlines() == ['Cargo.lock','Cargo.toml'], 'candidate diff is not version-only')
    rows = {}
    for line in manifest.read_text().splitlines():
        parts = line.split('  ', 1); need(len(parts) == 2, 'bad manifest row')
        checksum, name = parts; path = PurePosixPath(name)
        need(re.fullmatch('[0-9a-f]{64}', checksum) and path.as_posix() == name and not path.is_absolute()
             and '..' not in path.parts and '\\' not in name and name not in rows, 'unsafe manifest row')
        f = source.joinpath(*path.parts)
        need(f.is_file() and not f.is_symlink() and f.resolve().is_relative_to(source) and sha(f) == checksum, 'source mismatch: '+name)
        rows[name] = checksum
    tracked = sorted(x for x in git(source,'ls-files','-z').split('\0') if x)
    need(len(rows) == pin['source_files'] and sorted(rows) == tracked, 'source inventory differs')
    template_pin = TEMPLATE/'pins.json'
    need(template_pin.is_file() and sha(template_pin) == TEMPLATE_PIN_SHA, 'template seal differs')
    template = json.loads(template_pin.read_text())
    need(template['mode'] == 'bottom-sheets-desktop-r2-actual' and template['candidate'] == '1d9611914e5316f65ec0e66b19532b784dcaa38d'
         and template['tree'] == '0bb17d43568a3974438fdee6d0e24624962ab17a' and template['source_files'] == 798
         and len(template['material_steps']) == 453
         and template['material_steps'][-6:] == ['M447','M448','M456','M457','M462','M463']
         and set(template['files']) == FILES, 'template inventory differs')
    for name, digest in template['files'].items():
        f = TEMPLATE/name
        need(f.is_file() and not f.is_symlink() and sha(f) == digest, 'template file differs: '+name)
    need(pin.get('bottom_candidate') == template['candidate']
         and git(source, 'rev-parse', pin['parent']+'^') == template['parent'], 'predecessor lineage differs')
    changed = set(git(source, 'diff', '--name-only', template['candidate'], pin['parent']).splitlines())
    need(changed <= {'docs/material-coverage.json','docs/material.md'}, 'predecessor changed tested source')
    steps = registry((source/'e2e/src/material.rs').read_text())
    inherited = registry(git(source, 'show', pin['parent']+':e2e/src/material.rs'))
    need(steps == inherited == template['material_steps'] and len(steps) == len(set(steps)) == pin['material_steps'], 'ordered full registry differs from exact predecessor and template')
    need({'M403','M404','M407','M408'}.issubset(steps), 'Badge motion or label steps missing')
    runtime = (TEMPLATE/'runtime_common.py').read_text()
    for constant, old_key, new_key in [('EXPECTED_COMMIT','candidate','candidate'),('EXPECTED_TREE','tree','tree'),('EXPECTED_PARENT','parent','parent'),('EXPECTED_MANIFEST_SHA256','source_manifest_sha256','manifest_sha256')]:
        runtime = once(runtime, f'{constant} = "{template[old_key]}"', f'{constant} = "{pin[new_key]}"', constant)
    old = 'require(len(inherited) == len(set(inherited)) == 447 and steps == inherited + ["M447", "M448", "M456", "M457", "M462", "M463"], "Bottom Sheets registry differs from exact parent plus six ordered steps")'
    new = 'require(len(inherited) == len(set(inherited)) == EXPECTED_STEPS and steps == inherited and inherited[-6:] == ["M447", "M448", "M456", "M457", "M462", "M463"], "Badge registry differs from the exact Bottom Sheets parent")'
    runtime = once(runtime, old, new, 'registry ancestry')
    # The sealed runner's count is already the exact inherited count. Do not
    # change Chrome, accessibility, summary, artifact, or window guards.
    need(f'EXPECTED_STEPS = {len(steps)}' in runtime, 'sealed runner count differs')
    driver = (TEMPLATE/'run_browser.py').read_text()
    need(driver.count(str(len(steps))) == 6, 'sealed summary checks differ')
    out.mkdir(mode=0o700)
    (out/'runtime_common.py').write_text(runtime)
    shutil.copy2(TEMPLATE/'run_browser.py', out/'run_browser.py')
    shutil.copy2(TEMPLATE/'observer.py', out/'observer.py')
    shutil.copy2(manifest, out/'source.sha256')
    generated = {x.name:sha(x) for x in sorted(out.iterdir()) if x.is_file()}
    public = {'mode':'badge-exact', 'candidate':pin['candidate'], 'tree':pin['tree'], 'parent':pin['parent'],
              'source_manifest_sha256':pin['manifest_sha256'], 'source_files':len(rows),
              'material_steps':steps, 'files':generated, 'template_pins_sha256':TEMPLATE_PIN_SHA}
    (out/'pins.json').write_text(json.dumps(public, indent=2)+'\n')
    print(json.dumps({'status':'PINNED','candidate':pin['candidate'],'steps':len(steps),'out':str(out)}))

if __name__ == '__main__':
    main()

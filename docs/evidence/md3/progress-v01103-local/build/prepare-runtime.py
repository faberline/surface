from hashlib import sha256
import json
from pathlib import Path
import re
import subprocess
import sys

kit = Path(__file__).resolve().parent
source = kit.parent / 'progress-v01103-after-fab'
build = kit / 'build'
expected_commit = '5bb98fb15a6b3ea7a540da5eb2f35d97949a8aa8'
expected_tree = 'fdb24a7103bcf169ac85380bd3ac69ae8b3d271d'
manifest = kit / 'source.sha256'
native = kit / 'native-reader'
browser = kit / 'browser-reader'

def seal(path):
    return sha256(path.read_bytes()).hexdigest()

head, tree = subprocess.check_output(
    ['git','-C',str(source),'rev-parse','HEAD','HEAD^{tree}'], text=True,
).splitlines()
assert (head,tree) == (expected_commit,expected_tree)
assert (build/'BUILD-COMPLETE').read_text().splitlines() == [tree,seal(manifest)]
native_cfg = native/'config.json'
browser_cfg = browser/'full-config.json'
assert not native_cfg.exists() and not browser_cfg.exists()
subprocess.run([
    sys.executable,'-E','-B',native/'create-config.py','--bind-build',
    '--build',build,'--out',native_cfg,
],check=True)
registry=(source/'e2e/src/material.rs').read_text().split('pub const STEPS: &[&str] = &[',1)[1].split('];',1)[0]
steps=re.findall(r'"(M[0-9]+)"',registry)
assert len(steps)==len(set(steps))==435
assert steps[-8:]==['M424','M451','M425','M426','M427','M428','M429','M430']
runner=build/'stock/debug/surface-e2e'
raw={
    'source':str(source),'source_commit':head,'source_tree':tree,'runner':str(runner),
    'runner_sha256':seal(runner),'reader_sha256':seal(browser/'verify_pixels.py'),
    'source_manifest_sha256':seal(manifest),'stock_manifest_sha256':seal(build/'stock.sha256'),
    'steps':steps,
}
browser_cfg.write_text(json.dumps(raw,indent=2)+'\n')
print(json.dumps({'browser_config_sha':seal(browser_cfg),'native_config_sha':seal(native_cfg),'steps':len(steps)}))

#!/usr/bin/env python3
"""Create a sealed-input configuration from explicit reviewed pins."""
import argparse
import json
import re
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument('--source', required=True)
p.add_argument('--source-commit', required=True)
p.add_argument('--source-tree', required=True)
p.add_argument('--source-files', required=True, type=int)
p.add_argument('--binary-manifest', required=True)
p.add_argument('--binary-sha256', required=True)
p.add_argument('--out', required=True)
a = p.parse_args()
for name in ('source_commit', 'source_tree'):
    if not re.fullmatch('[0-9a-f]{40}', getattr(a, name)):
        p.error(f'{name} must be a full lowercase Git SHA')
if not re.fullmatch('[0-9a-f]{64}', a.binary_sha256):
    p.error('binary-sha256 must be a lowercase SHA-256')
if a.source_files < 1:
    p.error('source-files must be positive')
if not Path(a.source).is_absolute() or not Path(a.binary_manifest).is_absolute():
    p.error('source and binary-manifest must be absolute paths')
config = {key: getattr(a, key) for key in ('source', 'source_commit', 'source_tree', 'source_files', 'binary_manifest', 'binary_sha256')}
with Path(a.out).open('x') as f:
    json.dump(config, f, indent=2)
    f.write('\n')

#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
import json,pathlib,subprocess
kit=pathlib.Path(__file__).resolve().parent
p=json.loads((kit/'pins.json').read_text())
src=kit/'diagnostic-source'
def git(*args): return subprocess.check_output(['git',*args],cwd=src,text=True).strip()
assert p['scope']=='focused-only diagnostic; not full acceptance'
assert git('rev-parse','HEAD')==p['source_commit']
assert git('rev-parse','HEAD^{tree}')==p['source_tree']
assert git('diff','--name-only').splitlines()==['e2e/src/main.rs','e2e/src/material.rs']
assert not git('diff','--cached','--name-only')
assert not git('ls-files','--others','--exclude-standard')
assert p['diagnostic_paths']==['e2e/src/main.rs','e2e/src/material.rs']
import hashlib
for name,digest in p['diagnostic_file_sha256'].items():
    assert hashlib.sha256((src/name).read_bytes()).hexdigest()==digest
print('Focused-only source guard passed. Build is permitted by the caller.')

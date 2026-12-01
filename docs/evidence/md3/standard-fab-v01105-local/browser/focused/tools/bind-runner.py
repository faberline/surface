#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
import hashlib,json,pathlib
kit=pathlib.Path(__file__).resolve().parent
p=json.loads((kit/'pins.json').read_text())
bin=pathlib.Path('/tmp/cargo-target/standard-fab-v01105-focused/debug/surface-e2e')
assert bin.is_file(), 'focused surface-e2e binary missing'
p['runner_binary']=str(bin)
p['runner_sha256']=hashlib.sha256(bin.read_bytes()).hexdigest()
(kit/'pins.json').write_text(json.dumps(p,indent=2)+'\n')
print('Bound focused runner SHA256:',p['runner_sha256'])

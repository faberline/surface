#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
import hashlib,json,pathlib
KIT=pathlib.Path(__file__).resolve().parent
pins=json.loads((KIT/'runtime-tool-pins.json').read_text())
for group, files in pins.items():
    root=KIT if group=='controller' else KIT/(group+'-reader')
    for name, expected in files.items():
        actual=hashlib.sha256((root/name).read_bytes()).hexdigest()
        if actual!=expected: raise SystemExit(f'{group} runtime tool changed: {name}')
print('Runtime tool hashes match the bound pins.')

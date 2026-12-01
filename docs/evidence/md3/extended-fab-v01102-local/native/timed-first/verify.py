import hashlib, json, sys
from pathlib import Path
from PIL import Image
root = Path(__file__).resolve().parent
raw = root / 'run-01'
result = root / 'verified.json'
if result.exists(): raise RuntimeError('verification output already exists')
def seal():
    return {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(raw.iterdir()) if p.is_file()}
before = seal()
report = json.loads((raw / 'report.json').read_text())
checks = []
def dist(a,b): return sum(abs(x-y) for x,y in zip(a[:3],b[:3]))
for profile in report['profiles']:
    name = profile['profile']
    x,y,w,h = profile['face']
    images = {phase: Image.open(raw / f'{name}-{phase}.png').convert('RGBA') for phase in ['baseline','start','early','held','release','fade','settled']}
    def pixel(phase, key):
        x,y = profile[key]
        return images[phase].getpixel((int(x),int(y)))
    d = {phase: {key: dist(pixel('baseline',key), pixel(phase,key)) for key in ['near','far','corner']} for phase in images if phase != 'baseline'}
    assert all(d[p]['corner'] <= 4 for p in ['start','early','held']), d
    if name == 'wide-light':
        assert d['start']['near'] <= 4 and d['start']['far'] <= 4, d
        assert d['early']['near'] >= 5 and d['early']['far'] <= 4, d
        assert d['held']['far'] >= 5 and d['held']['corner'] <= 4, d
        assert dist(pixel('held','near'),pixel('fade','near')) >= 2, d
    else:
        assert d['early']['near'] >= 5 and d['early']['far'] >= 5, d
        assert dist(pixel('early','near'),pixel('held','near')) <= 4, d
        assert dist(pixel('early','far'),pixel('held','far')) <= 4, d
    checks.append({'profile':name,'pixel_distances':d})
assert seal() == before, 'raw files changed during readback'
result.write_text(json.dumps({'raw_sha256':before,'checks':checks},indent=2)+'\n')
print('PASS')

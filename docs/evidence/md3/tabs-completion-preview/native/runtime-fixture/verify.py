#!/usr/bin/env python3
"""Read the sealed original evidence without launching an app or GPU."""
import hashlib, json
from pathlib import Path
from gallery_transport import read_png
root=Path(__file__).resolve().parent
rows=(root/'SHA256SUMS').read_text().splitlines()
seen=set()
for row in rows:
    checksum,name=row.split('  ',1); path=Path(name)
    assert not path.is_absolute() and '..' not in path.parts and name not in seen
    target=root/path; assert target.is_file() and not target.is_symlink()
    assert hashlib.sha256(target.read_bytes()).hexdigest()==checksum
    seen.add(name)
assert seen=={p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and p.name!='SHA256SUMS'}
report=json.loads((root/'run-02/report.json').read_text()); guard=json.loads((root/'guard-02-result.json').read_text())
assert report['contrast']=='increased' and len(report['profiles'])==2
assert guard['status']==0 and guard['samples'] and not guard['errors'] and all(x==0 for x in guard['samples'])
def lum(rgb):
    def channel(v):
        t=v/255
        return t/12.92 if t<=.04045 else ((t+.055)/1.055)**2.4
    return sum(a*channel(v) for a,v in zip((.2126,.7152,.0722),rgb))
proof=[]
for name,box,fg,bg in [('wide-light',(110,145,160,178),(49,34,89),(253,247,255)),('compact-dark-rtl',(220,265,290,310),(245,237,255),(20,18,24))]:
    p=next(p for p in report['profiles'] if p['profile']==name)
    assert p['selected']=='tabs-demo-activity' and p['focus']=='tabs-demo-overview' and p['panel']=='tabs-demo-activity-panel'
    w,h,rows=read_png((root/'run-02'/f'{name}-initial.png').read_bytes()); assert [w,h]==p['viewport']
    left,top,right,bottom=box; counts={fg:0,bg:0}
    for y in range(top,bottom):
        for x in range(left,right):
            pixel=tuple(rows[y][4*x:4*x+3])
            if pixel in counts: counts[pixel]+=1
    low,high=sorted((lum(fg),lum(bg))); ratio=(high+.05)/(low+.05)
    assert counts[fg]>=10 and counts[bg]>=100 and ratio>=7
    for phase in ('selected','keyboard'):
        pw,ph,_=read_png((root/'run-02'/f'{name}-{phase}.png').read_bytes()); assert [pw,ph]==p['viewport']
    proof.append({'profile':name,'text_rgb':fg,'background_rgb':bg,'text_pixels':counts[fg],'background_pixels':counts[bg],'contrast_ratio':round(ratio,3)})
print(json.dumps({'status':'PASS','samples':len(guard['samples']),'pixel_contrast':proof,'manifest_sha256':hashlib.sha256((root/'SHA256SUMS').read_bytes()).hexdigest()},indent=2))

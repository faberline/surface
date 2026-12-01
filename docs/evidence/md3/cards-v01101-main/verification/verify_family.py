#!/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
"""Run offline Card, Tabs and typography readers on original Browser artifacts."""
import argparse
import hashlib
import json
from pathlib import Path

from verify_card_artwork import verify as verify_artwork
from verify_card_ripple import verify as verify_ripple
from verify_pixels import verify as verify_tabs
from verify_typography_spacing import verify as verify_typography

HERE = Path(__file__).resolve().parent

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
    p=argparse.ArgumentParser()
    p.add_argument('--config',type=Path,required=True)
    p.add_argument('--config-sha256',required=True)
    p.add_argument('--artifacts',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    a=p.parse_args()
    config_path=a.config.resolve(strict=True)
    if sha(config_path)!=a.config_sha256: raise SystemExit('Browser config digest differs')
    config=json.loads(config_path.read_text())
    for name,expected in config['independent_reader_sha256'].items():
        if sha(HERE/name)!=expected: raise SystemExit(f'independent reader changed: {name}')
    artifacts=a.artifacts.resolve(strict=True)
    results={
        'tabs_increased_contrast_M422': verify_tabs(artifacts),
        'card_artwork_M439_M440': verify_artwork(artifacts),
        'card_ripple_M423_M453': verify_ripple(artifacts),
        'typography_spacing_M441_M442': verify_typography(artifacts),
    }
    browsers={item.get('browser') for item in results.values()}
    if len(browsers)!=1 or None in browsers: raise SystemExit('reader Browser identities differ')
    if any(item.get('status')!='PASS' for item in results.values()): raise SystemExit('offline reader failed')
    output={'status':'PASS','scope':config['scope'],'browser':browsers.pop(),'readers':results}
    a.output.write_text(json.dumps(output,indent=2,ensure_ascii=False)+'\n')
    print(json.dumps(output,indent=2,ensure_ascii=False))
if __name__=='__main__': main()

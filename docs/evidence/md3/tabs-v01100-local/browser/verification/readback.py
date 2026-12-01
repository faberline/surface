#!/usr/bin/env python3
"""Read original Tabs and typography captures; optional baseline enables tracking comparison."""
import argparse, importlib.util, json, sys
from pathlib import Path
HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE/'tools'))
from verify_clipped_tabs import verify as clipped
from verify_pixels import verify as contrast
from verify_typography_spacing import verify as spacing
from verify_typography import verify_typography
spec=importlib.util.spec_from_file_location('tracked',HERE/'tools'/'verify-tracked-labels.py')
tracked=importlib.util.module_from_spec(spec); spec.loader.exec_module(tracked)
p=argparse.ArgumentParser(); p.add_argument('artifacts',type=Path); p.add_argument('--baseline',type=Path)
a=p.parse_args(); root=a.artifacts.resolve(strict=True)
r={'clipped_tabs':clipped(root),'increased_contrast':contrast(root),'letter_spacing':spacing(root),'three_weights':verify_typography(root)}
r['tabs_tracking_comparison']=tracked.compare(a.baseline.resolve(strict=True),root) if a.baseline else {'status':'NOT_RUN','reason':'baseline captures not supplied'}
print(json.dumps(r,sort_keys=True))

#!/bin/sh
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
out=${1:?fresh output directory}
surface_python=${SURFACE_EVIDENCE_PYTHON:-python3}
mkdir "$out"
artifacts="$root/browser/artifacts"
extended="$root/verification/extended"
cards="$root/verification/cards"
text="$root/verification/text"

"$surface_python" -B "$extended/verify_pixels.py" "$artifacts" > "$out/tabs-contrast.json"
"$surface_python" -B "$extended/verify_extended_fab_motion.py" "$artifacts" > "$out/extended-fab-motion.json"
"$surface_python" -B "$extended/verify_extended_fab_ripple.py" "$artifacts" > "$out/extended-fab-ripple.json"
"$surface_python" -B "$cards/verify_card_artwork_cli.py" "$artifacts" > "$out/cards-artwork.json"
"$surface_python" -B "$cards/verify_card_ripple.py" "$artifacts" > "$out/cards-ripple.json"
"$surface_python" -B - "$text" "$artifacts" > "$out/typography-spacing.json" <<'PY'
import json
from pathlib import Path
import sys

sys.path.insert(0, sys.argv[1])
from verify_typography_spacing import verify

print(json.dumps(verify(Path(sys.argv[2]))))
PY
"$surface_python" -B "$extended/verify_extended_fab_forced.py" "$artifacts" "$out/extended-fab-forced.json"

"$surface_python" -B - "$out" "$root/browser/independent" <<'PY'
import json
from pathlib import Path
import sys

current, recorded = map(Path, sys.argv[1:])
for path in sorted(recorded.glob("*.json")):
    result = json.loads((current / path.name).read_text())
    assert result["status"] == "PASS"
    assert result == json.loads(path.read_text()), path.name
    print(path.name, "PASS")
PY

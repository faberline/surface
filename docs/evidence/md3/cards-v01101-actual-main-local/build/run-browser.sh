#!/bin/sh
set -eu
KIT=/tmp/surface-md3-recovery/cards-v01101-actual-main-prebuild
PYTHON=${PYTHON:-python3}
"$PYTHON" "$KIT/verify-tools.py"
CONFIG="$KIT/browser-reader/full-config.json"
CONFIG_SHA=$($PYTHON -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$CONFIG")
OUT=/tmp/surface-md3-recovery/cards-v01101-actual-main-browser-run-01
"$PYTHON" "$KIT/browser-reader/run.py" --config "$CONFIG" --config-sha256 "$CONFIG_SHA" --out "$OUT"
"$PYTHON" "$KIT/browser-reader/verify_family.py" --config "$CONFIG" --config-sha256 "$CONFIG_SHA" --artifacts "$OUT/artifacts" --output "$OUT/independent-card-readback.json"

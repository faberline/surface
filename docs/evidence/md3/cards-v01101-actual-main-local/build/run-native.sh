#!/bin/sh
set -eu
KIT=/tmp/surface-md3-recovery/cards-v01101-actual-main-prebuild
PYTHON=${PYTHON:-python3}
"$PYTHON" "$KIT/verify-tools.py"
CONFIG="$KIT/native-reader/config.json"
CONFIG_SHA=$($PYTHON -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$CONFIG")
OUT=/tmp/surface-md3-recovery/cards-v01101-actual-main-native-run-01
"$PYTHON" "$KIT/native-reader/card_native_q111.py" "$CONFIG" "$CONFIG_SHA" "$OUT"
"$PYTHON" "$KIT/native-reader/verify_q111_capture.py" "$CONFIG" "$OUT"

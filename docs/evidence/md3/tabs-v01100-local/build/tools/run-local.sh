#!/bin/sh
set -eu
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
root=/tmp/surface-md3-recovery
kit="$root/tabs-v01100-prebuild"
native="$kit/native-reader"
browser="$kit/browser-reader"
nsha=f2bc14623c46726b2fad17f8f75da4420213790f36343f856cc540fd4db6e289
bsha=01541a744532832d02a63574f211d008e766f340c1360f05e4d001b02fe86c27
"$py" -E -B "$native/tabs_native.py" run --config "$native/config.json" --config-sha256 "$nsha" --out "$native/run-01"
"$py" -E -B "$native/tabs_native.py" verify --config "$native/config.json" --config-sha256 "$nsha" --out "$native/run-01"
"$py" -E -B "$kit/verify-native-label.py" "$root/q101-native-witness/run-01" "$native/run-01" > "$kit/verified-native-labels.json"
"$py" -E -B "$browser/run.py" --config "$browser/full-config.json" --config-sha256 "$bsha" --out "$root/tabs-v01100-preview-browser-run-01" --timeout 1200

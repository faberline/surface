#!/bin/sh
set -eu
kit=/tmp/surface-md3-recovery/progress-v01103-prebuild
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
native="$kit/native-reader"
browser="$kit/browser-reader"
hash() { shasum -a 256 "$1" | awk '{print $1}'; }
test "$(hash "$native/config.json")" = "$1"
test "$(hash "$browser/full-config.json")" = "$2"
"$py" -E -B "$native/progress_thickness_native.py" --run --config "$native/config.json" --config-sha256 "$1" --out "$native/run-01"
"$py" -E -B "$native/verify_archive.py" --out "$native/run-01" --evidence-sha256 "$(hash "$native/run-01/SHA256SUMS")"
"$py" -E -B "$browser/run.py" --config "$browser/full-config.json" --config-sha256 "$2" --out "$browser/run-01" --timeout 1200
"$py" -E -B "$browser/readback.py" "$browser/run-01/artifacts" > "$browser/run-01/independent-progress.json"

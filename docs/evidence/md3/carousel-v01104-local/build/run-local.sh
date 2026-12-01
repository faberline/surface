#!/bin/sh
set -eu
kit=/tmp/surface-md3-recovery/carousel-v01104-r2-prebuild
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
art="$kit/native-artwork"
pages="$kit/native-pagination"
browser="$kit/browser-reader"
hash() { shasum -a 256 "$1" | awk '{print $1}'; }
test "$(hash "$art/config.json")" = "$1"
test "$(hash "$pages/config.json")" = "$2"
test "$(hash "$browser/full-config.json")" = "$3"
"$py" -E -B "$art/carousel_artwork_native.py" "$art/config.json" "$1" "$art/run-01"
"$py" -E -B "$art/verify_q110_capture.py"
"$py" -E -B "$pages/carousel_pagination_native.py" "$pages/config.json" "$2" "$pages/run-01"
"$py" -E -B "$pages/carousel_pagination_native.py" "$pages/config.json" "$2" "$pages/run-01" --verify "$(hash "$pages/run-01/SHA256SUMS")"
"$py" -E -B "$browser/run.py" --config "$browser/full-config.json" --config-sha256 "$3" --out "$browser/run-01" --timeout 1200
"$py" -E -B "$browser/readback.py" "$browser/run-01/artifacts" > "$browser/run-01/independent-carousel.json"

#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
record=${2:-$revision}
native=$(cat "$root/native-kit-path")
browser=$(cat "$root/browser-stock-path")
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
native_config=$native/config-build-$revision.json
browser_config=$browser/config-$revision.json
test -f "$root/build-$revision/BUILD-COMPLETE"
(cd "$native" && shasum -a 256 -c TEMPLATES.sha256)
if [ ! -e "$native_config" ] && [ ! -e "$browser_config" ]; then
  "$py" -E -B "$root/pin-q88.py" "$revision" --output "$browser_config" \
    --native-output "$native_config" > "$root/pins-$revision.txt"
fi
native_sha=$(shasum -a 256 "$native_config" | awk '{print $1}')
browser_sha=$(shasum -a 256 "$browser_config" | awk '{print $1}')
"$py" -E -B "$native/tooltip_native.py" --check-inputs \
  --config "$native_config" --config-sha256 "$native_sha"
"$py" -E -B "$browser/browser.py" --check-inputs \
  --config "$browser_config" --config-sha256 "$browser_sha"
replay=$native/run-$record
"$py" -E -B "$native/tooltip_native.py" --run --config "$native_config" --config-sha256 "$native_sha" \
  --out "$replay" > "$native/run-$record.log" 2>&1
seal=$(shasum -a 256 "$replay/SHA256SUMS" | awk '{print $1}')
"$py" -E -B "$native/tooltip_native.py" --verify --out "$replay" --config "$native_config" \
  --config-sha256 "$native_sha" --evidence-sha256 "$seal" > "$native/verified-$record.json"
printf '%s  %s\n' "$seal" "$replay"
cat "$native/verified-$record.json"

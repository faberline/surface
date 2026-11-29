#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
record=${2:-$revision}
native=$root/native
browser=$root/browser
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
config=$native/config-$revision.json
browser_config=$browser/config-$revision.json
test -f "$root/build-$revision/BUILD-COMPLETE"
if [ ! -e "$config" ] && [ ! -e "$browser_config" ]; then
  "$py" -E -B "$root/pin-q84.py" "$revision" --output "$browser_config" \
    --native-output "$config" > "$root/pins-$revision.txt"
fi
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
browser_sha=$(shasum -a 256 "$browser_config" | awk '{print $1}')
"$py" -E -B "$native/snackbar_native.py" --check-inputs \
  --config "$config" --config-sha256 "$config_sha"
"$py" -E -B "$browser/browser.py" --check-inputs \
  --config "$browser_config" --config-sha256 "$browser_sha"
for number in 1 2; do
  replay=$native/run-$record-$number
  "$py" -E -B "$native/snackbar_native.py" --run --config "$config" \
    --config-sha256 "$config_sha" --out "$replay" > "$native/run-$record-$number.log" 2>&1
  evidence_sha=$(shasum -a 256 "$replay/SHA256SUMS" | awk '{print $1}')
  "$py" -E -B "$native/snackbar_native.py" --verify "$replay" \
    --config "$replay/config.json" --config-sha256 "$config_sha" \
    --evidence-sha256 "$evidence_sha" > "$native/verified-$record-$number.json"
  (cd "$replay/captures" && shasum -a 256 *.png) > "$native/captures-$record-$number.sha256"
  printf '%s  %s\n' "$evidence_sha" "$replay"
done
cmp "$native/captures-$record-1.sha256" "$native/captures-$record-2.sha256"
cat "$native/verified-$record-1.json" "$native/verified-$record-2.json"

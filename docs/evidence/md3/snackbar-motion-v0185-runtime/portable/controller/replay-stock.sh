#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
browser=$root/browser
config=$browser/config-$revision.json
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
out=$browser/run-$revision

"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --run \
  --chrome "$chrome" --out "$out"
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --verify --out "$out"

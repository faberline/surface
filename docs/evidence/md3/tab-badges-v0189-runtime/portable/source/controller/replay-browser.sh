#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
browser=$(cat "$root/browser-stock-path")
config=$browser/config-$revision.json
out=$browser/run-$revision
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
test "$(shasum -a 256 "$browser/TOOLS.sha256" | awk '{print $1}')" = 3b9959d25b1f2db26b687fe3d7b62f748fb370d6ad0414c8902dc50d12808703
(cd "$browser" && shasum -a 256 -c TOOLS.sha256)
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --run --chrome "$chrome" --out "$out"
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --verify --out "$out"

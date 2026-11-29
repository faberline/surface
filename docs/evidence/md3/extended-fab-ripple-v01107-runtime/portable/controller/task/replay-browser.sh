#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
browser=$(cat "$root/browser-stock-path")
config=$browser/config-$revision.json
out=$browser/run-$revision
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
test "$(shasum -a 256 "$browser/TEMPLATES.sha256" | awk '{print $1}')" = e7b012a925433ef1f6f407353cc5b6ca0c9979215b06974dd941a4d96155d0c5
(cd "$browser" && shasum -a 256 -c TEMPLATES.sha256)
"$py" -E -B "$root/pin-q107.py" "$revision" --output "$config"
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --run --chrome "$chrome" --out "$out"
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --verify --out "$out"

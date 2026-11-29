#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
browser=$(cat "$root/browser-stock-path")
config=$browser/config-$revision.json
out=$browser/run-$revision
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
test "$(shasum -a 256 "$browser/TOOLS.sha256" | awk '{print $1}')" = f2fb3ccd8f7e317d0de374cf87a439b0491775cddfb4adba4cb4335f025e01e3
(cd "$browser" && shasum -a 256 -c TOOLS.sha256)
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --run --chrome "$chrome" --out "$out"
"$py" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --verify --out "$out"

#!/bin/sh
set -eu
test "$#" = 3
config=$1
config_sha=$2
out=$3
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
"$python" -E -B "$root/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
"$python" -E -B "$root/browser.py" --config "$config" --config-sha256 "$config_sha" \
  --run --chrome "$chrome" --out "$out"

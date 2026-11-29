#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
browser="$root/browser"
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
chrome='/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'
config="$browser/config-foreground.json"
test -x "$python" && test -f "$config"
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
case "${1:-}" in
  check-inputs)
    "$python" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" --check-inputs
    ;;
  run)
    test -x "$chrome"
    out="$browser/run-foreground"
    test ! -e "$out"
    "$python" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" \
      --run --chrome "$chrome" --out "$out" > "$browser/run-foreground.log" 2>&1
    "$python" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" \
      --verify --out "$out"
    ;;
  verify)
    out="$browser/run-foreground"
    test -d "$out"
    "$python" -E -B "$browser/browser.py" --config "$config" --config-sha256 "$config_sha" \
      --verify --out "$out"
    ;;
  *)
    echo "usage: $0 {check-inputs|run|verify}" >&2
    exit 2
    ;;
esac

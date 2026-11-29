#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
native="$root/native"
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
config="$native/config-build-r3.json"
test -x "$python" && test -f "$config"
config_sha=$(shasum -a 256 "$config" | awk '{print $1}')
case "${1:-}" in
  check-inputs)
    "$python" -E -B "$native/tab_page_swipe_native.py" --check-inputs \
      --config "$config" --config-sha256 "$config_sha"
    ;;
  run)
    out="$native/run-r3"
    test ! -e "$out"
    "$python" -E -B "$native/tab_page_swipe_native.py" --run \
      --config "$config" --config-sha256 "$config_sha" --out "$out" > "$native/run-r3.log" 2>&1
    seal=$(shasum -a 256 "$out/SHA256SUMS" | awk '{print $1}')
    "$python" -E -B "$native/tab_page_swipe_native.py" --verify \
      --config "$config" --config-sha256 "$config_sha" --out "$out" \
      --evidence-sha256 "$seal" > "$native/verified-r3.json"
    printf '%s  %s\n' "$seal" "$out"
    cat "$native/verified-r3.json"
    ;;
  verify)
    out="$native/run-r3"
    test -d "$out"
    seal=$(shasum -a 256 "$out/SHA256SUMS" | awk '{print $1}')
    "$python" -E -B "$native/tab_page_swipe_native.py" --verify \
      --config "$config" --config-sha256 "$config_sha" --out "$out" \
      --evidence-sha256 "$seal"
    ;;
  *)
    echo "usage: $0 {check-inputs|run|verify}" >&2
    exit 2
    ;;
esac

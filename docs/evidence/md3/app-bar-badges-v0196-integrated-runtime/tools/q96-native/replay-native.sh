#!/bin/sh
set -eu
test "$#" -ge 2
action=$1
config=$2
shift 2
root=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
PYTHON=$(printenv PYTHON || printf '%s' python3)
sha=$(shasum -a 256 "$config" | awk '{print $1}')
case "$action" in
  check-source)
    test "$#" = 0
    "$PYTHON" -B "$root/app_bar_badge_native.py" --check-source --config "$config" --config-sha256 "$sha"
    ;;
  check-inputs)
    test "$#" = 0
    "$PYTHON" -B "$root/app_bar_badge_native.py" --check-inputs --config "$config" --config-sha256 "$sha"
    ;;
  run)
    test "$#" = 1
    "$PYTHON" -B "$root/app_bar_badge_native.py" --run --config "$config" --config-sha256 "$sha" --out "$1"
    ;;
  verify)
    test "$#" = 2
    "$PYTHON" -B "$root/app_bar_badge_native.py" --verify --config "$config" --config-sha256 "$sha" --out "$1" --evidence-sha256 "$2"
    ;;
  verify-archive)
    test "$#" = 2
    "$PYTHON" -B "$root/app_bar_badge_native.py" --verify-archive --config "$config" --config-sha256 "$sha" --out "$1" --evidence-sha256 "$2"
    ;;
  *)
    echo "usage: replay-native.sh check-source|check-inputs CONFIG | run CONFIG OUTPUT | verify|verify-archive CONFIG OUTPUT EVIDENCE_SHA" >&2
    exit 2
    ;;
esac

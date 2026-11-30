#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
python_exec=${PYTHON:-python3}
(cd "$root" && shasum -a 256 -c TEMPLATES.sha256 >/dev/null)
test "$#" -ge 2
action=$1
config=$2
shift 2
sha=$(shasum -a 256 "$config" | awk '{print $1}')
case "$action" in
  check-inputs)
    test "$#" = 0
    "$python_exec" -E -B "$root/font_weight_native.py" --check-inputs \
      --config "$config" --config-sha256 "$sha"
    ;;
  run)
    test "$#" = 1
    "$python_exec" -E -B "$root/font_weight_native.py" --run \
      --config "$config" --config-sha256 "$sha" --out "$1"
    ;;
  verify|verify-archive)
    test "$#" = 2
    mode=--verify
    test "$action" != verify-archive || mode=--verify-archive
    "$python_exec" -E -B "$root/font_weight_native.py" "$mode" \
      --config "$config" --config-sha256 "$sha" --out "$1" \
      --evidence-sha256 "$2"
    ;;
  *)
    echo 'usage: replay-native.sh check-inputs CONFIG | run CONFIG OUTPUT | verify|verify-archive CONFIG OUTPUT EVIDENCE_SHA' >&2
    exit 2
    ;;
esac

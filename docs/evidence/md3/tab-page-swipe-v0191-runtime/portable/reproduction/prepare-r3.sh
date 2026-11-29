#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd -P)
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
test -x "$python"
"$python" -E -B "$root/pin-r3.py" --build "$root/build-r3"

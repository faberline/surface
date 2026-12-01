#!/bin/sh
set -eu
PYTHON=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
KIT=/tmp/surface-md3-recovery/cards-v01101-prebuild
exec "$PYTHON" -E -B "$KIT/prepare-runtime.py" "$@"

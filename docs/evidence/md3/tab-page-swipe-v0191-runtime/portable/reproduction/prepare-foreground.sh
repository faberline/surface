#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
test -x "$python"
source=/tmp/surface-q91-tabs-order-scratch
manifest="$root/source.sha256"
test "$(git -C "$source" rev-parse HEAD)" = a9531468ab65e0d95e2b8a8fbf75a91c32af7cf9
test "$(git -C "$source" rev-parse 'HEAD^{tree}')" = dea43b705fb118653a7341e104104cfc5536095f
test "$(git -C "$source" rev-parse 'HEAD^')" = 499dd3979b2bf0a715bc04a290c626f85a9634c0
test "$(shasum -a 256 "$manifest" | awk '{print $1}')" = 6cc39307bd15269e1465cbdd09b4cd71dceb145478a278d0b26ca6c47886f258
test -z "$(git -C "$source" --no-optional-locks status --porcelain --untracked-files=all)"
"$python" -E -B "$root/pin-foreground.py"

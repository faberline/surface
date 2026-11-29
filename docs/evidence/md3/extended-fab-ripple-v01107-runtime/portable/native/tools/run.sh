#!/bin/sh
set -eu
kit=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
root=$(CDPATH='' cd -- "$1" && pwd -P)
revision=$2
out=$3
case "$out" in /tmp/*|/private/tmp/*) ;; *) exit 2 ;; esac
source=$root/surface
build=$root/build-$revision
manifest=$root/source-q107-$revision.sha256
source_sha=$(shasum -a 256 "$manifest" | awk '{print $1}')
test -z "$(git -C "$source" --no-optional-locks status --porcelain)"
test "$(git -C "$source" rev-parse 'HEAD^{tree}')" = "$(sed -n '1p' "$build/BUILD-COMPLETE")"
test "$source_sha" = "$(sed -n '2p' "$build/BUILD-COMPLETE")"
test ! -e "$out"
mkdir -m 700 "$out"
(cd "$kit" && shasum -a 256 -c TEMPLATES.sha256) > "$out/tools.log"
(cd "$source" && shasum -a 256 -c "$manifest") > "$out/source.log"
(cd "$build/native" && shasum -a 256 -c SHA256SUMS) > "$out/native-binaries.log"
cp "$manifest" "$out/source.sha256"
cp "$build/native/SHA256SUMS" "$out/native-binaries.sha256"
git -C "$source" rev-parse HEAD 'HEAD^{tree}' > "$out/source-pins.txt"
for repeat in first second; do
  /Users/chrischeng/.pyenv/versions/3.12.11/bin/python3 -E -B "$kit/verify-extended-fab-native.py" \
    --source "$source_sha" --gallery "$build/native/surface-material-gallery" \
    --cli "$build/native/surface-devtools" --out "$out/$repeat" > "$out/$repeat.log" 2>&1
done
diff -qr "$out/first" "$out/second" > "$out/compare.log"
(cd "$out" && rg --files --hidden -g "!SHA256SUMS" | LC_ALL=C sort | xargs shasum -a 256) > "$out/SHA256SUMS"
(cd "$out" && shasum -a 256 -c SHA256SUMS) > /dev/null
shasum -a 256 "$out/SHA256SUMS"

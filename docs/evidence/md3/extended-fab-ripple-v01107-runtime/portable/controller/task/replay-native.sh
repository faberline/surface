#!/bin/sh
set -eu
root=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
revision=$1
native=$(cat "$root/native-kit-path")
sh "$native/run.sh" "$root" "$revision" "$native/run-$revision"

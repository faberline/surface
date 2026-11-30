#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
phase=${1:?Use push, pr, or main.}
case "$phase" in push|pr|main) ;; *) exit 2 ;; esac
binding="$root/binding-$phase"
config="$binding/config.json"
run=$(jq -er '.run_id' "$config")
case "$run" in *[!0-9]*|'') exit 2 ;; esac
out="$root/original-$phase"
mkdir "$out"
gh=/opt/homebrew/bin/gh
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
while :; do
    "$gh" api "repos/faberline/surface/actions/runs/$run/attempts/1" > "$out/latest.json"
    status=$(jq -er --argjson run "$run" 'select(.id==$run and .run_attempt==1) | .status' "$out/latest.json")
    printf '%s %s\n' "$(date -u +%FT%TZ)" "$status" >> "$out/watch.log"
    if [ "$status" = completed ]; then
        break
    fi
    sleep 30
done
"$py" -E -B "$root/acquire.py" collect --config "$config" --source-manifest "$root/source.sha256" \
    --out "$out/package" > "$out/recorded.json"
seal=$(shasum -a 256 "$out/package/SHA256SUMS" | awk '{print $1}')
"$py" -E -B "$out/package/acquire.py" verify "$out/package" --seal "$seal" > "$out/verified.json"
cmp "$out/recorded.json" "$out/verified.json"
printf '%s\n' "$seal" > "$out/package.sha"
jq '{acceptance,outcome,run,rust_tests,artifact_id,material:.browser.log.suites.material}' "$out/verified.json"
jq -e '.acceptance and .outcome=="success" and .browser.log.material_steps==413 and .browser.icon_only_tabs and .browser.log.ime_cases==20' \
    "$out/verified.json" >/dev/null

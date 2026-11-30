#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
repo="$root/archive"
material=docs/evidence/md3
phase=${1:?Use candidate or main.}
branch=codex/evidence-md3-carousel-hero-controls-v0194
py=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
initial=add7796b2af2a22724fc1b6b8d62d4b27ca52430
head=$(git -C "$repo" rev-parse HEAD)
test "$(git -C "$repo" branch --show-current)" = "$branch"
test -z "$(git -C "$repo" --no-optional-locks status --porcelain --untracked-files=all)"
case "$phase" in
    candidate)
        test "$head" = "$initial"
        phases='push pr'
        parent="$initial"
        ;;
    main)
        test "$(git -C "$repo" rev-parse HEAD^)" = "$initial"
        phases=main
        parent=$head
        ;;
    *) exit 2 ;;
esac
relative="$material/carousel-hero-controls-v0194-$phase-ci"
dest="$repo/$relative"
test ! -e "$dest"
for selected in $phases; do
    input="$root/original-$selected"
    test -s "$input/package.sha"
    jq -e '.acceptance and .outcome=="success" and .browser.log.material_steps==411
        and .browser.log.ime_cases==20 and (.browser.log.suites|length)==8
        and .browser.badge_short_label and .browser.tab_system_colors and .browser.hero_carousel' \
        "$input/verified.json" > /dev/null
    test "$(wc -c < "$input/package/original-artifact.zip" | tr -d ' ')" -lt 104857600
done
git -C "$repo" sparse-checkout add "$relative"
mkdir -p "$dest/tools"
cp "$root/bind.py" "$root/watch.sh" "$root/stage.sh" "$root/publish.sh" "$dest/tools/"
notes="$dest/README.md"
cat > "$notes" <<'DOC'
# Surface v0.1.94 Hero carousel hosted CI

These are the original first runs. The Browser log covers 411 ordered Material steps and 20 IME cases across eight suites. The reader checks the original Hero PNGs for focus and disabled-endpoint paint. It also checks inherited Badge and Tab reports and pixels.

The workflow inventory binds each earliest exact run. Each packet retains its original ZIP, build and Browser job logs, metadata, and offline proof. Run `python3 -B original-NAME/acquire.py verify original-NAME --seal SHA256` with the packet name and seal below. Python requires Pillow.

DOC
for selected in $phases; do
    input="$root/original-$selected"
    package="$dest/original-$selected"
    seal=$(cat "$input/package.sha")
    cp -R "$input/package" "$package"
    cp "$root/binding-$selected/original-run-inventory.json" "$dest/$selected-original-run-inventory.json"
    "$py" -E -B "$package/acquire.py" verify "$package" --seal "$seal" > "$root/staged-$selected-verify.json"
    cmp "$input/verified.json" "$root/staged-$selected-verify.json"
    run=$(jq -er .run "$input/verified.json")
    checkout=$(jq -er .browser.source_pins.checkout "$input/verified.json")
    checks=$(jq -er '.browser.log.suites.material[1]' "$input/verified.json")
    printf -- '- `%s` ran on `%s` with %s Material checks. [Run %s](https://github.com/faberline/surface/actions/runs/%s). Packet seal `%s`.\n' \
        "$selected" "$checkout" "$checks" "$run" "$run" "$seal" >> "$notes"
done
git -C "$repo" add -- "$relative"
test -z "$(git -C "$repo" diff --cached --name-only | awk -v p="$relative/" 'index($0,p)!=1')"
git -C "$repo" -c commit.gpgSign=false commit --quiet -m "docs(material): archive original Hero carousel $phase CI [skip ci]"
test "$(git -C "$repo" rev-parse HEAD^)" = "$parent"
test -z "$(git -C "$repo" --no-optional-locks status --porcelain --untracked-files=all)"
git -C "$repo" rev-parse HEAD

#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
phase=${1:?Use merge or release.}
gh=/opt/homebrew/bin/gh
repo=faberline/surface
pr=279
prior=226323bf4423a2995cd18c113b8d6a9d0200c082
candidate=54ba3014c7d43030665f4b5f11ccc0e9a225bf96
tree=0e147d08a8524d49f88f89df0582ad1bb283a46b
runtime=efc3f79572c730f42bc2609bb0d89a70e0afb2fd
archive_ref=codex/evidence-md3-tab-icon-only-v0195
archive=$(git -C "$root/../q95-archive" rev-parse HEAD)
test "$("$gh" api "repos/$repo/git/ref/heads/$archive_ref" --jq .object.sha)" = "$archive"
test -z "$(git -C "$root/../q95-archive" --no-optional-locks status --porcelain --untracked-files=all)"
actual_main=$("$gh" api "repos/$repo/git/ref/heads/main" --jq .object.sha)
"$gh" api "repos/$repo/releases/latest" | jq -e --arg prior "$prior" '
  .tag_name=="v0.1.94" and .target_commitish==$prior and .draft==false and .prerelease==false
' > /dev/null
"$gh" api "repos/$repo/git/ref/tags/v0.1.94" | jq -e --arg prior "$prior" '
  .object.type=="commit" and .object.sha==$prior
' > /dev/null

verify_squash() {
    "$gh" api "repos/$repo/pulls/$pr" | jq -e --arg main "$1" --arg head "$candidate" --arg prior "$prior" '
      .state=="closed" and .merged and .merge_commit_sha==$main and .head.sha==$head
      and .base.sha==$prior and .base.ref=="main" and (.body|split("\n"))[0]=="Refs #44"
    ' > /dev/null
    "$gh" api "repos/$repo/git/commits/$1" | jq -e --arg tree "$tree" --arg prior "$prior" '
      .tree.sha==$tree and [.parents[].sha]==[$prior]
    ' > /dev/null
}

case "$phase" in
    merge)
        test "$actual_main" = "$prior"
        test "$(git -C "$root/../q95-archive" rev-parse HEAD^)" = "$runtime"
        for selected in push pr; do
            verify="$root/original-$selected/verified.json"
            cmp "$verify" "$root/staged-$selected-verify.json"
            jq -e --arg prior "$prior" --arg tree "$tree" '
              .acceptance and .outcome=="success" and .browser.log.material_steps==413
              and .browser.source_pins.base==$prior and .browser.source_pins.checkout_tree==$tree
            ' "$verify" > /dev/null
        done
        "$gh" api "repos/$repo/pulls/$pr" | jq -e --arg head "$candidate" --arg prior "$prior" '
          .state=="open" and .draft==false and .mergeable==true and .head.sha==$head
          and .base.sha==$prior and .base.ref=="main" and (.body|split("\n"))[0]=="Refs #44"
        ' > /dev/null
        "$gh" api "repos/$repo/actions/runs/46380736155/attempts/1" | jq -e --arg prior "$prior" '
          .run_attempt==1 and .head_sha==$prior and .head_branch=="main" and .event=="push"
          and .status=="completed" and .conclusion=="success"
        ' > /dev/null
        "$gh" pr merge "$pr" --repo "$repo" --squash --match-head-commit "$candidate"
        main=$("$gh" api "repos/$repo/git/ref/heads/main" --jq .object.sha)
        verify_squash "$main"
        printf '%s\n' "$main" > "$root/main-sha"
        ;;
    release)
        test "$actual_main" = "$(cat "$root/main-sha")"
        verify_squash "$actual_main"
        test "$(git -C "$root/../q95-archive" rev-parse HEAD^^)" = "$runtime"
        candidate_archive=$(git -C "$root/../q95-archive" rev-parse HEAD^)
        verify="$root/original-main/verified.json"
        cmp "$verify" "$root/staged-main-verify.json"
        run=$(jq -er .run "$verify")
        jq -e --arg main "$actual_main" '.acceptance and .outcome=="success"
           and .browser.source_pins.checkout==$main and .browser.source_pins.branch=="main"
           and .browser.log.material_steps==413 and .browser.log.ime_cases==20
           and .browser.hero_carousel and .browser.tab_system_colors and .browser.icon_only_tabs' "$verify" > /dev/null
        "$gh" api "repos/$repo/actions/runs/$run/attempts/1" | jq -e --arg main "$actual_main" '
          .run_attempt==1 and .head_sha==$main and .head_branch=="main" and .event=="push"
          and .status=="completed" and .conclusion=="success"
        ' > /dev/null
        remote=$(git ls-remote "https://github.com/$repo.git" refs/tags/v0.1.95)
        test -z "$remote"
        notes="$root/release-notes.md"
        cat > "$notes" <<DOC
## Icon-only Tabs

Material Tabs can display named icon-only items. Fixed and scrollable bars keep controlled selection, keyboard focus, and the linked panels.

Native replay and Chrome WebGPU cover the wide light and compact dark right-to-left layouts. The screenshots record selected artwork, focus, and the active indicator.

- [Pull request #279](https://github.com/$repo/pull/$pr)
- [Source and runtime evidence](https://github.com/$repo/tree/$runtime/docs/evidence/md3/tab-icon-only-v0195-runtime)
- [Original candidate CI](https://github.com/$repo/tree/$candidate_archive/docs/evidence/md3/tab-icon-only-v0195-candidate-ci)
- [Original main CI](https://github.com/$repo/tree/$archive/docs/evidence/md3/tab-icon-only-v0195-main-ci)
DOC
        "$gh" release create v0.1.95 --repo "$repo" --target "$actual_main" --title 'Surface v0.1.95' --notes-file "$notes" --latest
        "$gh" api "repos/$repo/releases/latest" | jq -e --arg main "$actual_main" '
          select(.tag_name=="v0.1.95" and .target_commitish==$main and .draft==false and .prerelease==false)
          | {tag_name,target_commitish,html_url}
        '
        "$gh" api "repos/$repo/git/ref/tags/v0.1.95" | jq -e --arg main "$actual_main" '
          .object.type=="commit" and .object.sha==$main
        ' > /dev/null
        ;;
    *) exit 2 ;;
esac

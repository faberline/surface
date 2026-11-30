#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd -P)
phase=${1:?Use merge or release.}
gh=/opt/homebrew/bin/gh
repo=faberline/surface
pr=277
prior=fca0e96622d75d56705136e96a96775e043584eb
candidate=d8a1466cb2f06cef326a08dc2ba7a82aa71093dd
tree=4f6a626fc1aea35505bc7988defcc88e39835fbd
runtime=add7796b2af2a22724fc1b6b8d62d4b27ca52430
archive_ref=codex/evidence-md3-carousel-hero-controls-v0194
archive=$(git -C "$root/archive" rev-parse HEAD)
test "$("$gh" api "repos/$repo/git/ref/heads/$archive_ref" --jq .object.sha)" = "$archive"
test -z "$(git -C "$root/archive" --no-optional-locks status --porcelain --untracked-files=all)"
actual_main=$("$gh" api "repos/$repo/git/ref/heads/main" --jq .object.sha)
"$gh" api "repos/$repo/releases/latest" | jq -e --arg prior "$prior" '
  .tag_name=="v0.1.93" and .target_commitish==$prior and .draft==false and .prerelease==false
' > /dev/null
"$gh" api "repos/$repo/git/ref/tags/v0.1.93" | jq -e --arg prior "$prior" '
  .object.type=="commit" and .object.sha==$prior
' > /dev/null

verify_squash() {
    "$gh" api "repos/$repo/pulls/$pr" | jq -e --arg main "$1" --arg head "$candidate" --arg prior "$prior" '
      .state=="closed" and .merged and .merge_commit_sha==$main and .head.sha==$head
      and .base.sha==$prior and .base.ref=="main" and (.body|split("\n"))[0]=="Refs #32"
    ' > /dev/null
    "$gh" api "repos/$repo/git/commits/$1" | jq -e --arg tree "$tree" --arg prior "$prior" '
      .tree.sha==$tree and [.parents[].sha]==[$prior]
    ' > /dev/null
}

case "$phase" in
    merge)
        test "$actual_main" = "$prior"
        test "$(git -C "$root/archive" rev-parse HEAD^)" = "$runtime"
        for selected in push pr; do
            verify="$root/original-$selected/verified.json"
            cmp "$verify" "$root/staged-$selected-verify.json"
            jq -e --arg prior "$prior" --arg tree "$tree" '
              .acceptance and .outcome=="success" and .browser.log.material_steps==411
              and .browser.source_pins.base==$prior and .browser.source_pins.checkout_tree==$tree
            ' "$verify" > /dev/null
        done
        "$gh" api "repos/$repo/pulls/$pr" | jq -e --arg head "$candidate" --arg prior "$prior" '
          .state=="open" and .draft==false and .mergeable==true and .head.sha==$head
          and .base.sha==$prior and .base.ref=="main" and (.body|split("\n"))[0]=="Refs #32"
        ' > /dev/null
        "$gh" api "repos/$repo/actions/runs/46366707872/attempts/1" | jq -e --arg prior "$prior" '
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
        test "$(git -C "$root/archive" rev-parse HEAD^^)" = "$runtime"
        candidate_archive=$(git -C "$root/archive" rev-parse HEAD^)
        verify="$root/original-main/verified.json"
        cmp "$verify" "$root/staged-main-verify.json"
        run=$(jq -er .run "$verify")
        jq -e --arg main "$actual_main" '.acceptance and .outcome=="success"
           and .browser.source_pins.checkout==$main and .browser.source_pins.branch=="main"
           and .browser.log.material_steps==411 and .browser.log.ime_cases==20
           and .browser.hero_carousel and .browser.tab_system_colors' "$verify" > /dev/null
        "$gh" api "repos/$repo/actions/runs/$run/attempts/1" | jq -e --arg main "$actual_main" '
          .run_attempt==1 and .head_sha==$main and .head_branch=="main" and .event=="push"
          and .status=="completed" and .conclusion=="success"
        ' > /dev/null
        remote=$(git -C "$root/archive" ls-remote origin refs/tags/v0.1.94)
        test -z "$remote"
        notes="$root/release-notes.md"
        cat > "$notes" <<DOC
## Hero carousel controls

Hero carousels can show named Previous and Next actions. Each action moves through the cards. It is disabled at its corresponding endpoint.

Native replay and Chrome WebGPU cover keyboard focus and paging in wide light and compact dark right-to-left layouts. The screenshots retain the focus outline and disabled endpoint.

- [Pull request #277](https://github.com/$repo/pull/$pr)
- [Source and runtime evidence](https://github.com/$repo/tree/$runtime/docs/evidence/md3/carousel-hero-controls-v0194-runtime)
- [Original candidate CI](https://github.com/$repo/tree/$candidate_archive/docs/evidence/md3/carousel-hero-controls-v0194-candidate-ci)
- [Original main CI](https://github.com/$repo/tree/$archive/docs/evidence/md3/carousel-hero-controls-v0194-main-ci)
DOC
        "$gh" release create v0.1.94 --repo "$repo" --target "$actual_main" --title 'Surface v0.1.94' --notes-file "$notes" --latest
        "$gh" api "repos/$repo/releases/latest" | jq -e --arg main "$actual_main" '
          select(.tag_name=="v0.1.94" and .target_commitish==$main and .draft==false and .prerelease==false)
          | {tag_name,target_commitish,html_url}
        '
        "$gh" api "repos/$repo/git/ref/tags/v0.1.94" | jq -e --arg main "$actual_main" '
          .object.type=="commit" and .object.sha==$main
        ' > /dev/null
        ;;
    *) exit 2 ;;
esac

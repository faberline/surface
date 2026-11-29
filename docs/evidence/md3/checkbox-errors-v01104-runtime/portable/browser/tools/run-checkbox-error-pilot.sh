#!/bin/sh
set -eu
lane=$(CDPATH='' cd -- "$(dirname "$0")" && pwd -P)
python=/Users/chrischeng/.pyenv/versions/3.12.11/bin/python3
if [ "$#" -ne 10 ]; then
  echo "usage: $0 <source> <manifest> <manifest-sha256> <commit> <tree> <stock-web-root> <stock-sha256> <cargo-target> <Chrome> <headless-guard-kit>" >&2
  exit 2
fi
repo=$(CDPATH='' cd -- "$1" && pwd -P)
manifest=$(CDPATH='' cd -- "$(dirname "$2")" && pwd -P)/$(basename "$2")
source_sha=$3; commit=$4; tree=$5
web=$(CDPATH='' cd -- "$6" && pwd -P)
stock_sha=$7
target=$(CDPATH='' cd -- "$8" && pwd -P)
chrome=$(CDPATH='' cd -- "$(dirname "$9")" && pwd -P)/$(basename "$9")
kit=$(CDPATH='' cd -- "${10}" && pwd -P)
build=$(CDPATH='' cd -- "$web/../../.." && pwd -P)
case "$repo" in /tmp/*|/private/tmp/*) ;; *) echo "source must be under /tmp" >&2; exit 2 ;; esac
case "$manifest" in /tmp/*|/private/tmp/*) ;; *) echo "manifest must be under /tmp" >&2; exit 2 ;; esac
case "$build" in /tmp/*|/private/tmp/*) ;; *) echo "stock build must be under /tmp" >&2; exit 2 ;; esac
case "$target" in /tmp/cargo-target/surface-*|/private/tmp/cargo-target/surface-*) ;; *) echo "use matching target under /tmp/cargo-target" >&2; exit 2 ;; esac
case "$kit" in /tmp/*|/private/tmp/*) ;; *) echo "verifier kit must be under /tmp" >&2; exit 2 ;; esac
for pin in "$source_sha" "$stock_sha"; do
  case "$pin" in *[!0-9a-f]*|"") echo "bad SHA-256 pin" >&2; exit 2 ;; esac
  test "$(printf %s "$pin" | wc -c | tr -d ' ')" -eq 64
done
for pin in "$commit" "$tree"; do
  case "$pin" in *[!0-9a-f]*|"") echo "bad Git pin" >&2; exit 2 ;; esac
  test "$(printf %s "$pin" | wc -c | tr -d ' ')" -eq 40
done
test -x "$python" && test -x "$chrome" && test -d "$repo" && test -f "$manifest"
test -d "$target" && test -x "$target/debug/surface-e2e" && test -d "$web/material-gallery"
test -f "$build/BUILD-COMPLETE" && test -f "$build/stock.sha256"
for file in evidence_common.py observe-focused-original.py; do
  test -f "$kit/$file" || { echo "missing verifier helper: $file" >&2; exit 2; }
done
test "$(shasum -a 256 "$manifest" | cut -d ' ' -f 1)" = "$source_sha"
test "$(git -C "$repo" rev-parse HEAD)" = "$commit"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
test -z "$(git -C "$repo" --no-optional-locks status --porcelain)"
test "$(shasum -a 256 "$build/stock.sha256" | cut -d ' ' -f 1)" = "$stock_sha"
test "$(sed -n '1p' "$build/BUILD-COMPLETE")" = "$tree"
test "$(sed -n '2p' "$build/BUILD-COMPLETE")" = "$source_sha"
(
  cd "$repo"
  shasum -a 256 -c "$manifest" > "$lane/source-inputs.log"
)
(
  cd "$build"
  shasum -a 256 -c stock.sha256 > "$lane/stock-inputs.log"
)
pilot=$(mktemp -d "$lane/run.XXXXXXXX")
printf '%s\n' "$pilot" > "$lane/latest-run"
mkdir -m 700 "$pilot/artifacts" "$pilot/guard-ledger" "$pilot/tmp" "$pilot/guards"
cp -p "$manifest" "$pilot/source.sha256"
cp -p "$build/stock.sha256" "$pilot/stock.sha256"
cp -p "$lane/pilot_runner.py" "$lane/run-checkbox-error-pilot.sh" "$lane/verify_checkbox_errors.py" "$lane/verify_checkbox_contrast.py" "$lane/README.md" "$pilot/"
cp -p "$kit/evidence_common.py" "$kit/observe-focused-original.py" "$pilot/"
source_repo=$repo
git clone --quiet --no-hardlinks "$source_repo" "$pilot/source"
git -C "$pilot/source" checkout --quiet --detach "$commit"
repo="$pilot/source"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
cp -p "$repo/e2e/src/material.rs" "$pilot/material.stock.rs"
cp -p "$repo/e2e/src/main.rs" "$pilot/main.stock.rs"
restore_source() {
  cp -p "$pilot/material.stock.rs" "$repo/e2e/src/material.rs"
  cp -p "$pilot/main.stock.rs" "$repo/e2e/src/main.rs"
}
trap restore_source EXIT HUP INT TERM
"$python" -E -B - "$repo" <<'PY'
from pathlib import Path
import sys
root=Path(sys.argv[1])
patches={
"e2e/src/material.rs":('    let (_server, url) = env.serve("material-gallery")?;\n',
'    let (_server, url) = env.serve("material-gallery")?;\n'
'    if std::env::var_os("SURFACE_CHECKBOX_ERRORS_PILOT").is_some() {\n'
'        return material_checkbox::run_error_variants(env, chrome, &url).await;\n'
'    }\n'),
"e2e/src/main.rs":('        "material" => material::STEPS,\n',
'        "material" if std::env::var_os("SURFACE_CHECKBOX_ERRORS_PILOT").is_some() => {\n'
'            &["M419", "M420"]\n'
'        }\n'
'        "material" => material::STEPS,\n')}
for name,(old,new) in patches.items():
 p=root/name
 text=p.read_text()
 if text.count(old)!=1: raise SystemExit(f"wrong insertion point: {name}")
 p.write_text(text.replace(old,new))
PY
(
  cd "$repo"
  git diff --binary --full-index -- e2e/src/main.rs e2e/src/material.rs > "$pilot/pilot-runner.diff"
)
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:$PATH"
export CARGO_TARGET_DIR="$target" CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
build_dir=$(printenv CARGO_BUILD_BUILD_DIR || true)
if [ -n "$build_dir" ]; then
  mkdir -p "$build_dir"
  build_dir=$(CDPATH='' cd -- "$build_dir" && pwd -P)
  case "$build_dir" in "$target"/*) ;; *) echo "CARGO_BUILD_BUILD_DIR must stay inside CARGO_TARGET_DIR" >&2; exit 2 ;; esac
else
  build_dir="$target/build"
  mkdir -p "$build_dir"
fi
export CARGO_BUILD_BUILD_DIR="$build_dir"
if ! (cd "$repo" && cap cargo build --locked -p surface-e2e --bin surface-e2e) > "$pilot/pilot-build.log" 2>&1; then
  cat "$pilot/pilot-build.log" >&2
  exit 1
fi
install -m 0755 "$target/debug/surface-e2e" "$pilot/surface-e2e"
restore_source
trap - EXIT HUP INT TERM
test -z "$(git -C "$repo" --no-optional-locks status --porcelain)"
(
  cd "$repo"
  shasum -a 256 -c "$pilot/source.sha256" > "$pilot/source-after-build.log"
)
test "$(git -C "$repo" rev-parse HEAD)" = "$commit"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
verifier_pins=$("$python" -E -B - "$pilot" <<'PY'
import hashlib,json
from pathlib import Path
root=Path(__import__('sys').argv[1])
files=('verify_checkbox_errors.py','verify_checkbox_contrast.py','evidence_common.py','observe-focused-original.py')
print(json.dumps({name:hashlib.sha256((root/name).read_bytes()).hexdigest() for name in files},sort_keys=True))
PY
)
cat > "$pilot/pins.json" <<EOF
{"source_commit":"$commit","source_tree":"$tree","source_sha256":"$source_sha","stock_manifest_sha256":"$stock_sha","web_root":"$web","verifier_kit":"$kit","verifier_files":$verifier_pins,"runner_sha256":"$(shasum -a 256 "$pilot/surface-e2e" | cut -d ' ' -f 1)"}
EOF
export TMPDIR="$pilot/tmp" SURFACE_PILOT_ROOT="$pilot" SURFACE_PILOT_WEB_ROOT="$web"
export SURFACE_PILOT_SOURCE_SHA="$source_sha" SURFACE_PILOT_STOCK_SHA="$stock_sha"
export SURFACE_PILOT_CHROME="$chrome"
if ! "$python" -E -B "$lane/pilot_runner.py" > "$pilot/pilot-verification.log" 2>&1; then
  cat "$pilot/pilot-verification.log" >&2
  exit 1
fi
cat "$pilot/pilot-verification.log"
(
  cd "$repo"
  test -z "$(git --no-optional-locks status --porcelain)"
  shasum -a 256 -c "$pilot/source.sha256" > "$pilot/source-after-browser.log"
)
test "$(git -C "$repo" rev-parse HEAD)" = "$commit"
test "$(git -C "$repo" rev-parse 'HEAD^{tree}')" = "$tree"
(
  cd "$build"
  test "$(shasum -a 256 stock.sha256 | cut -d ' ' -f 1)" = "$stock_sha"
  shasum -a 256 -c stock.sha256 > "$pilot/stock-after.log"
)
(
  cd "$pilot"
  find . -type f ! -name SHA256SUMS -print | LC_ALL=C sort | \
    while IFS= read -r file; do shasum -a 256 "$file"; done > SHA256SUMS
)
printf '%s\n' "$pilot"

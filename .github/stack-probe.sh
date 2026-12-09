#!/bin/sh
# Check only. Prints the least test thread stack, in KiB, that the Material
# gallery tests need. The default test thread stack is 2048 KiB.
set -u
bin=$(grep 'unittests src/lib.rs' build.log | grep -o 'target/debug/deps/surface_material_gallery-[0-9a-f]*' | head -1)
test -x "$bin" || { echo "no gallery test binary"; exit 1; }
probe() {
  lo=64
  hi=16384
  while [ $((hi - lo)) -gt 4 ]; do
    mid=$(((lo + hi) / 2))
    if RUST_MIN_STACK=$((mid * 1024)) "$bin" "$@" >/dev/null 2>&1; then hi=$mid; else lo=$mid; fi
  done
  echo "$hi"
}
one=$(probe multiline_text_field_demo::tests::multiline_route_retains_two_editors_and_usable_nested_scroll_space --exact)
all=$(probe)
line="RESULT ref=$PROBE_REF one_test=${one}KiB whole_suite=${all}KiB default=2048KiB"
echo "$line"
echo "$line" >> "$GITHUB_STEP_SUMMARY"

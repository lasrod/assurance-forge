#!/bin/sh
# Makes ready to fuzz: the workspace's Cargo.lock copied here, so the
# versions fuzzed are those that ship (Cargo adds libfuzzer-sys's own), and
# corpus/<target> filled for each target with the seeds made here
# (`cargo run --example seeds`), the case samples and af-review's report
# fixtures. libFuzzer adds what it finds to the same folders.
set -eu
cd "$(dirname "$0")"
cp ../Cargo.lock Cargo.lock
for target in xmi_open review_report recovery_copy mcp_arguments link_lines; do
  mkdir -p "corpus/$target"
  cp seeds/"$target"/* "corpus/$target/"
done
cp ../testdata/sacm/*.xmi corpus/xmi_open/
cp ../crates/af-review/tests/fixtures/report-v*.json corpus/review_report/

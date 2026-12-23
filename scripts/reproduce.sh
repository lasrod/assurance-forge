#!/bin/sh
# Builds af-mcp and the web application as a release does, and writes them with
# their SHA256SUMS to <out>: two runs of one commit, wherever they are made,
# are to give the same files (docs/engineering/reproducing.md).
#
#   sh scripts/reproduce.sh <out>
set -eu
out=${1:?usage: sh scripts/reproduce.sh <out>}
if [ -e "$out" ] && [ -n "$(ls -A "$out")" ]; then
  echo "$out is not empty: name a folder that is, or is not there yet" >&2
  exit 1
fi
mkdir -p "$out"
out=$(cd "$out" && pwd -P)
cd "$(dirname "$0")/.."
# What no build given out holds: the folders it was made in.
RUSTFLAGS=$(sh scripts/rustflags.sh)
export RUSTFLAGS

cargo build --release --locked -p af-mcp
pnpm --dir ui install --frozen-lockfile
pnpm --dir ui wasm
pnpm --dir ui build

cp target/release/af-mcp "$out/"
cp -R ui/dist "$out/web"
cd "$out"
find . -type f ! -name SHA256SUMS | LC_ALL=C sort | while read -r file; do sha256sum "$file"; done > SHA256SUMS
echo "$(wc -l < SHA256SUMS) files in $out"

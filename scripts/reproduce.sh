#!/bin/sh
# Builds af-mcp and the web application as a release does, and writes them with
# their SHA256SUMS to <out>: two runs of one commit, wherever they are made,
# are to give the same files (docs/engineering/reproducing.md).
#
#   sh scripts/reproduce.sh <out>
set -eu
out=${1:?usage: sh scripts/reproduce.sh <out>}
cd "$(dirname "$0")/.."
root=$(pwd -P)
cargo_home=${CARGO_HOME:-$HOME/.cargo}

# The names of the folders a build is made in reach the binary, in the
# messages of a panic: these give them one name everywhere.
RUSTFLAGS="--remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$root=/assurance-forge"
export RUSTFLAGS

cargo build --release --locked -p af-mcp
pnpm --dir ui install --frozen-lockfile
pnpm --dir ui wasm
pnpm --dir ui build

rm -rf "$out"
mkdir -p "$out"
cp target/release/af-mcp "$out/"
cp -R ui/dist "$out/web"
cd "$out"
find . -type f ! -name SHA256SUMS | LC_ALL=C sort | while read -r file; do sha256sum "$file"; done > SHA256SUMS
echo "$(wc -l < SHA256SUMS) files in $out"

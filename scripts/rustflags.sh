#!/bin/sh
# Prints the RUSTFLAGS a build given out is made with: the folders it is made
# in, which reach a binary in the messages of a panic, get one name everywhere
# (docs/engineering/reproducing.md). In bash on Windows too.
#
#   RUSTFLAGS=$(sh scripts/rustflags.sh)
set -eu
cd "$(dirname "$0")/.."
root=$(pwd -P)
cargo_home=${CARGO_HOME:-$HOME/.cargo}
if command -v cygpath > /dev/null; then
  root=$(cygpath -w "$root")
  cargo_home=$(cygpath -w "$cargo_home")
fi
case "$root$cargo_home" in
  *" "*) echo "cargo reads a space in RUSTFLAGS as the next flag: $root, $cargo_home" >&2; exit 1 ;;
esac
echo "--remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$root=/assurance-forge"

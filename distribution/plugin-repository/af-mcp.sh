#!/bin/sh
# Starts the af-mcp of this system. Windows starts af-mcp.exe, beside it.
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd) || exit 1
system="$(uname -s)-$(uname -m)"
# A client run by Rosetta sees Intel on Apple silicon.
if [ "$system" = Darwin-x86_64 ] && [ "$(sysctl -n hw.optional.arm64 2> /dev/null)" = 1 ]; then
  system=Darwin-arm64
fi
case "$system" in
  Linux-x86_64) at=linux-x86_64 ;;
  Darwin-arm64) at=macos-aarch64 ;;
  *)
    echo "Assurance Forge has no af-mcp for $system." >&2
    exit 1
    ;;
esac
exec "$here/$at/af-mcp" "$@"
